// SPDX-License-Identifier: GPL-3.0-only

//! From the almanac to the sky of a frame.

use std::sync::Arc;

use bevy::math::{DMat3, DVec3, Mat3, Vec3};
use nvengine_render::{
    AirState, LightState, MilkyWayState, MoonState, SkyState, StarState, SunState,
};
use nvsim_almanac::{Body, Civil, Place, Sky, refracted};

use crate::look::{Taste, look, planet_colour, star_colour};
use crate::weather::{Colours, SunPlace};
use crate::{MILKY_WAY_MAP, MOON_MAP};

/// The galaxy in the frame of the stars: the way to its middle, that to 90 degrees of its longitude, and
/// that to its north pole. The numbers are those of the International Astronomical Union, for the year
/// 2000 (The Hipparcos Catalogue, volume 1, section 1.5.3).
pub const GALAXY: [[f64; 3]; 3] = [
    [-0.054_875_560_4, -0.873_437_090_2, -0.483_835_015_5],
    [0.494_109_427_9, -0.444_829_630_0, 0.746_982_244_5],
    [-0.867_666_149_0, -0.198_076_373_4, 0.455_983_776_2],
];

/// The sky at this time in this place. `stars` are those of the year. The light on the ground is that of the weather, when
/// there is one.
pub fn sky(
    civil: Civil,
    place: Place,
    stars: Arc<[StarState]>,
    taste: Taste,
    weather: Option<&Colours>,
) -> SkyState {
    let sky = Sky::at(civil, place);
    let sun = seen(sky.sun.direction);
    let moon = seen(sky.moon.body.direction);
    #[allow(clippy::cast_possible_truncation, reason = "a part from 0 to 1")]
    let mut look = look(height(sun), height(moon), sky.moon.lit as f32, taste);
    let clear = weather.map_or(1.0, Colours::clear);
    if let Some(weather) = weather {
        let sun = sun_place(sun, place);
        look.lights_by(&weather.light(sun), sun.height);
        look.under_clouds(weather.air(sun), clear);
    }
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
        milky_way: MilkyWayState {
            from_map: turn(sky.from_stars) * DMat3::from_cols_array_2d(&GALAXY).as_mat3(),
            light: look.milky_way,
            map: MILKY_WAY_MAP,
        },
        light: LightState {
            from: if by_moon { moon } else { sun },
            direct: if by_moon {
                look.moon_light
            } else {
                look.sun_light
            },
            around: look.around,
        },
        clear,
        spread: weather.map_or(0.0, Colours::spread),
        is_of_weather: weather.is_some(),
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

/// Where the sun is on its way through the day at this time in this place.
pub fn sun_at(civil: Civil, place: Place) -> SunPlace {
    sun_place(seen(Sky::at(civil, place).sun.direction), place)
}

/// The same from the way to where it is seen.
pub fn sun_place(sun: Vec3, place: Place) -> SunPlace {
    #[allow(clippy::cast_possible_truncation, reason = "the engine draws with f32")]
    let latitude = place.latitude.to_radians() as f32;
    let (sine, cosine) = latitude.sin_cos();
    // The sky turns around this point, so the sun keeps its distance from it all day.
    let pole = Vec3::new(0.0, sine, -cosine);
    let above_the_equator = height_over(sun, pole);
    SunPlace {
        height: height(sun).to_degrees(),
        highest: 90.0 - (latitude - above_the_equator).abs().to_degrees(),
        lowest: (latitude + above_the_equator).abs().to_degrees() - 90.0,
        rises: sun.x > 0.0,
    }
}

/// How high a direction is, in radians.
fn height(direction: Vec3) -> f32 {
    height_over(direction, Vec3::Y)
}

/// How far a direction is from the plane that has this one upright on it, in radians.
fn height_over(direction: Vec3, upright: Vec3) -> f32 {
    direction.dot(upright).clamp(-1.0, 1.0).asin()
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
