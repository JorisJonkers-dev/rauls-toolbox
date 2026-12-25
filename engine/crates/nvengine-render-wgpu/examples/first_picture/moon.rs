// SPDX-License-Identifier: GPL-3.0-only

//! The moon as from the middle of the earth, with the north of the sky up. That is how NASA shows it in
//! its pictures of a whole year, so the two can be laid next to each other. It is not seen so from any
//! place: the moon looks turned there, and it is below the horizon half of the time.

use std::sync::Arc;

use bevy::math::{DMat3, DVec3, Mat3, Vec3};
use bevy::transform::components::Transform;
use nvengine_render::{
    AirState, CameraState, MilkyWayState, MoonState, SkyState, StarState, SunState,
};
use nvsim_almanac::Moon;

/// Where this moon stands, whatever the date: high enough that nothing is in front of it.
const THERE: Vec3 = Vec3::new(0.0, 0.6, -0.8);

/// A black sky with nothing in it but this moon. What else a sky has is taken from another one.
pub fn alone(moon: &Moon, sky: &SkyState) -> SkyState {
    let single = |direction: [f64; 3]| DVec3::from_array(direction).as_vec3();
    let from_map = DMat3::from_cols_array_2d(&moon.from_map).transpose();
    // The almanac gives it with the pole of the sky as z. The camera has its own up.
    let direction = single(moon.body.direction);
    let turn = upright(THERE, Vec3::Y) * upright(direction, Vec3::Z).transpose();
    SkyState {
        air: AirState {
            overhead: Vec3::ZERO,
            horizon: Vec3::ZERO,
            glow: Vec3::ZERO,
            above_glow: Vec3::ZERO,
            glow_strength: 0.0,
            halo: Vec3::ZERO,
        },
        sun: SunState {
            colour: Vec3::ZERO,
            ..sky.sun
        },
        moon: MoonState {
            direction: THERE,
            #[allow(clippy::cast_possible_truncation, reason = "it is a small angle")]
            radius: moon.body.angular_radius as f32,
            to_sun: turn * single(moon.to_sun),
            from_map: turn * from_map.as_mat3(),
            lit: Vec3::splat(1.2),
            dark: Vec3::ZERO,
            glow: Vec3::ZERO,
            map: sky.moon.map,
        },
        milky_way: MilkyWayState {
            light: Vec3::ZERO,
            ..sky.milky_way
        },
        stars: Arc::new([]),
        planets: sky.planets.map(|planet| StarState {
            magnitude: 100.0,
            ..planet
        }),
        ..sky.clone()
    }
}

/// The camera that looks at it, with a picture that is so many radians high.
pub fn camera(field_of_view: f32) -> CameraState {
    CameraState {
        // Far above the world.
        place: Vec3::Y * 500.0,
        rotation: Transform::default().looking_to(THERE, Vec3::Y).rotation,
        field_of_view,
    }
}

/// What is right, up and ahead for somebody who looks there.
fn upright(ahead: Vec3, up: Vec3) -> Mat3 {
    let right = ahead.cross(up).normalize();
    Mat3::from_cols(right, right.cross(ahead), ahead)
}
