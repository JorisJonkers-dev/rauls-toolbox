// SPDX-License-Identifier: GPL-3.0-only

//! How strong the light in the air of a place is: that of a window, the cone below a lamp, and the glow around one.
//!
//! In a file it is a stack of faint sheets, each of which adds its number to the picture, in the light that the place gives it. A
//! sheet has a tenth or so. A room with many of them, or an eye within a stack, gets milky from that, and light that is looked at
//! hides the wall behind it. So this says how much of them is seen, for all of them at once.

use bevy::ecs::resource::Resource;
use bevy::math::Vec3;
use nvengine_render::light_of_number;

/// How much is seen of the light in the air. Who has a setting for it writes it.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
// state: presentation
pub enum Beams {
    /// What the files and the place say, up to the eye.
    #[default]
    OfTheFiles,
    /// This part of the number, from 0 to 1. A lamp that is brighter than white counts as white, or a third of all beams would be
    /// stronger than their own pictures `[observed]`: a count in a Tale of Two Wastelands installation. Right before the eye there
    /// is none. The game has nothing like it.
    Weaker(f32),
}

impl Beams {
    /// Between these depths, in metres, a weaker one appears.
    const BEFORE_THE_EYE: [f32; 2] = [0.3, 2.0];

    /// What is seen of a beam in this light.
    #[must_use]
    pub fn seen(self, light: Vec3) -> Vec3 {
        match self {
            Self::OfTheFiles => light,
            Self::Weaker(part) => {
                light / light.max_element().max(1.0) * light_of_number(Vec3::splat(part))
            }
        }
    }

    /// Before which depth there is none, and from which on it is whole. Both are 0 when that is so everywhere.
    pub(crate) const fn begin(self) -> [f32; 2] {
        match self {
            Self::OfTheFiles => [0.0; 2],
            Self::Weaker(_) => Self::BEFORE_THE_EYE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weaker_beam_adds_its_part_of_the_number_and_is_never_above_white() {
        let number = Vec3::new(1.0, 0.5, 0.25);
        let light = light_of_number(number);
        let bright = light_of_number(number * 3.0);
        assert_eq!(Beams::default().seen(bright), bright);
        let near = |seen: Vec3, number| {
            let expected = light_of_number(number);
            assert!(seen.abs_diff_eq(expected, 1e-5), "{seen} for {expected}");
        };
        near(Beams::Weaker(0.4).seen(light), number * 0.4);
        near(Beams::Weaker(0.4).seen(bright), number * 0.4);
        near(
            Beams::Weaker(1.0).seen(light * 0.5),
            number * 0.5_f32.powf(1.0 / 2.2),
        );
        assert_eq!(Beams::Weaker(0.0).seen(bright), Vec3::ZERO);
    }
}
