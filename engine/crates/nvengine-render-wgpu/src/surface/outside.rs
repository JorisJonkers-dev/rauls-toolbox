// SPDX-License-Identifier: GPL-3.0-only

//! Parts whose light comes from the place where their thing stands: a window by day, a beam of the sun, the glow around a lamp.
//!
//! The colour is that of a lamp or of the sun, and the scene has it in `Place::glows`. Each part gets it as the number that Bevy
//! keeps for each mesh, so things that differ in it alone still share their material and are drawn at once. A beam of light is a stack of
//! some dozen sheets, and a hall has hundreds of them, so [`order`] keeps those together too.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::camera::visibility::Visibility;
use bevy::ecs::change_detection::{DetectChanges, DetectChangesMut};
use bevy::ecs::component::Component;
use bevy::ecs::system::{Query, Res};
use bevy::ecs::world::Ref;
use bevy::math::Vec3;
use bevy::mesh::MeshTag;
use nvengine_assets::Part;
use nvengine_assets::material::Factor;
use nvengine_wgpu_seam::Beams;

use super::mixing::Mixing;

/// From here on sheets of light in the air stand in the order in which Bevy draws what is mixed. The others stand there by their
/// distance in metres, and nothing is as far away as this.
const LAST: f32 = 1.0e6;

/// How much later a part is drawn than its distance says.
///
/// Sheets of light in the air come after everything else that is mixed, all that are drawn in the same way one after the other, so
/// they are one draw call together. Light that is added is the same in each order. Only smoke or glass before a sheet takes nothing
/// from it like that, which is a choice of this engine.
pub fn order(part: &Part) -> f32 {
    let mixing = Mixing::of(part);
    if !(part.material.glow.from_outside && mixing.shines()) {
        return 0.0;
    }
    let ways = [
        part.material.vertices.is_some(),
        part.colour.is_some(),
        part.material.fade.is_some(),
        part.material.cut.is_some(),
        part.material
            .mixture
            .is_some_and(|mixture| mixture.own == Factor::Alpha),
    ];
    let way = ways
        .into_iter()
        .fold(1_u8, |way, is| way << 1 | u8::from(is));
    LAST * f32::from(way)
}

/// A part whose light comes from the place.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(MeshTag, Visibility)]
// state: presentation
pub struct FromOutside {
    light: Vec3,
    /// The light that it has when nothing says one.
    own: Vec3,
    /// It is light in the air, which is only added to what is behind it. The others are things, such as a window by day.
    is_a_beam: bool,
}

impl FromOutside {
    /// What a part asks for, when it does.
    ///
    /// The editor of the games shows an effect without a source in white `[documented]`: GECK Wiki, Bethsoft Tutorial Lighting. A
    /// part with light on it glows in the colour of its file then, a `[hypothesis]`.
    pub fn of(part: &Part) -> Option<Self> {
        let glow = part.material.glow;
        let own = if part.look.unlit {
            Vec3::ONE
        } else {
            Vec3::from_array(glow.colour)
        };
        glow.from_outside.then_some(Self {
            light: own,
            own,
            is_a_beam: Mixing::of(part).shines(),
        })
    }

    /// The same part in the light that its place says now, if it says one.
    pub fn in_light(self, light: Option<Vec3>) -> Self {
        let light = light.unwrap_or(self.own);
        Self { light, ..self }
    }
}

/// Gives each such part the number of its mesh. A beam without light adds nothing to the picture, so it is not drawn.
pub fn show(
    beams: Res<'_, Beams>,
    mut parts: Query<'_, '_, (Ref<'_, FromOutside>, &mut MeshTag, &mut Visibility)>,
) {
    for (part, mut tag, mut visibility) in &mut parts {
        let is_other = part.is_changed() || (part.is_a_beam && beams.is_changed());
        if !is_other {
            continue;
        }
        let light = if part.is_a_beam {
            beams.seen(part.light)
        } else {
            part.light
        };
        let number = packed(light);
        let is_seen = if part.is_a_beam && number == 0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        tag.set_if_neq(MeshTag::new(number));
        visibility.set_if_neq(is_seen);
    }
}

/// A light in 32 bits: nine for each colour, and five for the power of two that all of them share. `rgb9e5.wesl` of Bevy takes it
/// apart.
fn packed(light: Vec3) -> u32 {
    const BITS: i32 = 9;
    const BIAS: i32 = 15;
    const MOST: f32 = 65_408.0;
    let finite = |number: f32| if number.is_finite() { number } else { 0.0 };
    let light = Vec3::from_array(light.to_array().map(finite)).clamp(Vec3::ZERO, Vec3::splat(MOST));
    let largest = light.max_element();
    if largest <= 0.0 {
        return 0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "each is within its bits, as the largest of them is"
    )]
    {
        let mut power = (largest.log2().floor() as i32 + 1).max(-BIAS);
        let in_steps = |power: i32| (light * f32::from(2_u8).powi(BITS - power)).round();
        // The largest one can be rounded up to the next power.
        if in_steps(power).max_element() > f32::from((1_u16 << BITS) - 1) {
            power += 1;
        }
        let [red, green, blue] = in_steps(power).to_array().map(|step| step as u32);
        ((power + BIAS) as u32) << (3 * BITS) | blue << (2 * BITS) | green << BITS | red
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::Handle;
    use nvengine_assets::Look;
    use nvengine_assets::material::{Fade, Material, Mixture};

    use super::*;

    /// What the graphics card reads from the number.
    fn read(packed: u32) -> Vec3 {
        let part = |from: u32| f32::from(u16::try_from(packed >> from & 0x1ff).unwrap());
        let power = i32::try_from(packed >> 27).unwrap() - 15 - 9;
        Vec3::new(part(0), part(9), part(18)) * 2.0_f32.powi(power)
    }

    #[test]
    fn sheets_of_light_are_drawn_last_and_side_by_side_when_they_are_drawn_alike() {
        let part = |behind, from_outside, double_sided, fades| {
            let mut part = Part {
                look: Look {
                    unlit: true,
                    double_sided,
                    ..Look::default()
                },
                mesh: Handle::default(),
                colour: None,
                material: Material::default(),
            };
            part.material.mixture = Some(Mixture {
                own: Factor::Alpha,
                behind,
            });
            part.material.glow.from_outside = from_outside;
            part.material.fade = fades;
            order(&part)
        };
        let sheet = part(Factor::One, true, false, None);
        assert!(sheet > 100_000.0, "{sheet}");
        assert_eq!(sheet, part(Factor::One, true, true, None), "both sides");
        let fades = Some(Fade {
            cosines: [1.0, 0.0],
            alphas: [1.0, 0.0],
        });
        assert!((sheet - part(Factor::One, true, false, fades)).abs() > 100_000.0);
        assert_eq!(part(Factor::One, false, false, None), 0.0, "a flame");
        assert_eq!(part(Factor::NotAlpha, true, false, None), 0.0, "a window");
    }

    #[test]
    fn a_light_comes_back_to_one_part_in_five_hundred() {
        for light in [
            Vec3::ONE,
            Vec3::new(1.0, 0.5, 0.25),
            Vec3::new(0.9999, 0.0, 0.3),
            Vec3::new(3.7, 12.0, 0.01),
            Vec3::splat(0.004),
            Vec3::splat(65_000.0),
        ] {
            let off = (read(packed(light)) - light).abs().max_element();
            assert!(off <= light.max_element() / 500.0, "{light} {off}");
        }
        for none in [Vec3::ZERO, Vec3::splat(-1.0), Vec3::splat(f32::NAN)] {
            assert_eq!(read(packed(none)), Vec3::ZERO);
        }
        assert_eq!(read(packed(Vec3::INFINITY)), Vec3::ZERO);
    }
}
