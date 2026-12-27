// SPDX-License-Identifier: GPL-3.0-only

//! God rays: what is in front of the sun throws shadows into the glow around it.
//!
//! The way is that of Mitchell, "Volumetric Light Scattering as a Post-Process" (GPU Gems 3, chapter 13): from each pixel one
//! goes over the picture to the sun and looks how much of that way is free. The shader `rays/rays.wesl` says what each of the four
//! passes draws. The rays are as bright as the glow of the scene around the sun and have the colour of its light, so they are
//! right at every hour.
//!
//! In this file is what the camera gets. [`draw`] has the passes.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod draw;

use bevy::app::{App, Update};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::math::{Mat4, Vec2, Vec3};
use nvengine_render::{Scene, SkyState};
use nvengine_settings::Settings;
use nvengine_wgpu_seam::{PartSystems, SceneCamera};

pub use draw::PASS;

use super::{plainness, smooth};

/// How strong the rays of a low sun are with the setting at 100. With 1 a house in front of the sun would lose its dark corners.
const STRONGEST: f32 = 0.4;
/// From this height above the horizon on the rays are as strong as they get, as the sine of it. It is about two degrees.
const RISEN: f32 = 0.035;
/// So far outside of the picture the sun may be until no ray is left, in heights of the picture.
const OUTSIDE: f32 = 0.4;

/// The light around which rays can stand. The camera has it while the setting is on and such a light is up.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: presentation
pub struct RaysFrom {
    /// Where it is, in the world.
    pub direction: Vec3,
    /// What the air close to it adds to the picture.
    pub colour: Vec3,
    /// How strong the rays are, from 0 to 1.
    pub strength: f32,
}

impl RaysFrom {
    /// The sun of this sky, or the moon while that one gives the light. Nothing when neither of them is up.
    fn of(sky: &SkyState, strength: f32) -> Option<Self> {
        let light = &sky.light;
        let direction = light.from;
        let glow = if direction == sky.moon.direction {
            sky.moon.glow
        } else {
            sky.air.halo
        };
        let glow = glow.max_element();
        let risen = smooth(0.0, RISEN, direction.y);
        let strength = strength * STRONGEST * plainness(sky) * risen;
        // The glow has the colour of the air, and a ray that of the light that falls on the ground.
        let colour = light.direct / light.direct.max_element().max(1.0e-6);
        (strength > 0.0 && glow > 0.0).then_some(Self {
            direction,
            colour: colour * glow,
            strength,
        })
    }
}

/// Where a light is in the picture of a camera.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seen {
    /// The place, from 0 to 1 to the right and down while it is inside of the picture.
    at: Vec2,
    /// How much of the rays is left: 1 inside of the picture, and less the farther outside it is.
    left: f32,
}

impl Seen {
    /// Where a direction of the world is. Nothing when it is behind the camera or too far outside.
    fn of(direction: Vec3, clip_from_world: Mat4, aspect: f32) -> Option<Self> {
        let clip = clip_from_world * direction.extend(0.0);
        if clip.w <= 0.0 {
            return None;
        }
        let at = clip.truncate().truncate() / clip.w * Vec2::new(0.5, -0.5) + 0.5;
        let outside = (at - at.clamp(Vec2::ZERO, Vec2::ONE)) * Vec2::new(aspect, 1.0);
        let left = 1.0 - smooth(0.0, OUTSIDE, outside.length());
        (left > 0.0).then_some(Self { at, left })
    }
}

/// Adds the system and the passes.
pub fn add(app: &mut App) {
    app.add_systems(Update, shine.in_set(PartSystems));
    draw::add(app);
}

/// Tells the camera from where rays come in this frame.
fn shine(
    mut commands: Commands<'_, '_>,
    settings: Res<'_, Settings>,
    scene: Res<'_, Scene>,
    cameras: Query<'_, '_, (Entity, Option<&RaysFrom>), With<SceneCamera>>,
) {
    let strength = super::strength(&settings);
    let sky = scene.frame().sky.as_ref();
    let from = sky.and_then(|sky| RaysFrom::of(sky, strength));
    for (camera, before) in &cameras {
        if from.as_ref() == before {
            continue;
        }
        match from {
            Some(from) => commands.entity(camera).insert(from),
            None => commands.entity(camera).remove::<RaysFrom>(),
        };
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_4;

    use bevy::math::Vec4;

    use super::*;

    #[test]
    fn rays_go_as_the_sun_leaves_the_picture_and_are_none_behind_the_camera() {
        // It looks north, and the picture is twice as wide as high.
        let high = 1.0 / (FRAC_PI_4 / 2.0).tan();
        let clip = Mat4::from_cols(
            Vec4::new(high / 2.0, 0.0, 0.0, 0.0),
            Vec4::new(0.0, high, 0.0, 0.0),
            Vec4::new(0.0, 0.0, 0.0, -1.0),
            Vec4::new(0.0, 0.0, 0.1, 0.0),
        );
        let seen = |x, y, z| Seen::of(Vec3::new(x, y, z).normalize(), clip, 2.0);
        let middle = seen(0.0, 0.0, -1.0).unwrap();
        let is_whole = |seen: Seen| (seen.left - 1.0).abs() < 1e-6;
        assert!(middle.at.distance(Vec2::splat(0.5)) < 1e-6 && is_whole(middle));
        // The upper edge is at 22.5 degrees, and the right one twice as far.
        let edge = (FRAC_PI_4 / 2.0).tan();
        let corner = seen(1.999 * edge, 0.999 * edge, -1.0).unwrap();
        assert!(corner.at.distance(Vec2::X) < 1e-3 && is_whole(corner));
        // A height of the picture is two of these edges.
        let [near, far] = [0.1, 0.3].map(|out| seen(0.0, edge * (1.0 + 2.0 * out), -1.0));
        let [near, far] = [near.unwrap().left, far.unwrap().left];
        assert!(
            1.0 > near && near > 0.6 && far < 0.4 && far > 0.0,
            "{near} {far}"
        );
        assert_eq!(seen(0.0, edge * 1.9, -1.0), None);
        assert_eq!(seen(0.0, 0.0, 1.0), None);
    }
}
