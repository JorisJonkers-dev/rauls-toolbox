// SPDX-License-Identifier: GPL-3.0-only

//! From the almanac to the sky of a frame.

use std::sync::Arc;

use bevy::math::{DMat3, DVec3, Mat3, Vec3};
use nvengine_render::{AirState, LightState, MoonState, SkyState, StarState, SunState};
use nvsim_almanac::{Body, Civil, Place, Sky, refracted};

use crate::MOON_MAP;
use crate::look::{Taste, look, planet_colour, star_colour};

/// The sky at this time in this place. `stars` are those of the year.
pub fn sky(civil: Civil, place: Place, stars: Arc<[StarState]>, taste: Taste) -> SkyState {
    let sky = Sky::at(civil, place);
    let sun = seen(sky.sun.direction);
    let moon = seen(sky.moon.body.direction);
    #[allow(clippy::cast_possible_truncation, reason = "a part from 0 to 1")]
    let look = look(height(sun), height(moon), sky.moon.lit as f32, taste);
    let by_moon = look.moon_light.max_element() > look.sun_light.max_element();
    SkyState {
        air: AirState {
            overhead: look.overhead,
            horizon: look.horizon,
            glow: look.glow,
            above_glow: look.above_glow,
            glow_strength: look.glow_strength,
            halo: look.halo,
        },
        sun: SunState {
            direction: sun,
            radius: radius(&sky.sun) * taste.sun_size,
            colour: look.sun_disc,
        },
        moon: MoonState {
            direction: moon,
            radius: radius(&sky.moon.body) * taste.moon_size,
            to_sun: single(sky.moon.to_sun),
            from_map: turn(sky.moon.from_map),
            lit: look.moon_lit,
            dark: look.moon_dark,
            glow: look.moon_glow,
            map: MOON_MAP,
        },
        stars,
        from_stars: turn(sky.from_stars),
        planets: sky.planets.map(|(planet, body)| StarState {
            direction: seen(body.direction),
            #[allow(clippy::cast_possible_truncation, reason = "magnitudes are small")]
            magnitude: body.magnitude as f32,
            colour: planet_colour(planet),
        }),
        starlight: look.starlight,
        light: LightState {
            from: if by_moon { moon } else { sun },
            direct: if by_moon {
                look.moon_light
            } else {
                look.sun_light
            },
            around: look.around,
        },
    }
}

/// The stars as they stand in this year.
pub fn stars(year: i32) -> Arc<[StarState]> {
    let stars = nvsim_almanac::stars(year);
    stars
        .map(|star| StarState {
            direction: single(star.direction),
            magnitude: star.magnitude,
            colour: star_colour(star.colour),
        })
        .collect()
}

/// Where something is seen. The air bends its light, so close to the horizon it seems higher than it is.
fn seen(direction: [f64; 3]) -> Vec3 {
    single(refracted(direction))
}

/// How high a direction is, in radians.
fn height(direction: Vec3) -> f32 {
    direction.y.clamp(-1.0, 1.0).asin()
}

#[allow(clippy::cast_possible_truncation, reason = "the engine draws with f32")]
fn radius(body: &Body) -> f32 {
    body.angular_radius as f32
}

fn single(direction: [f64; 3]) -> Vec3 {
    DVec3::from_array(direction).as_vec3()
}

/// The almanac has rows, and this has columns.
fn turn(rows: [[f64; 3]; 3]) -> Mat3 {
    DMat3::from_cols_array_2d(&rows).transpose().as_mat3()
}
