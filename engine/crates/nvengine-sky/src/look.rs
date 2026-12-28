// SPDX-License-Identifier: GPL-3.0-only

//! How bright and in which colours the sky is drawn.
//!
//! **Every number here is a choice of this engine.** Where the sun, the moon and the stars are comes from the
//! almanac and not from here. The real sky is a billion times brighter by
//! day than at night, and no screen shows that. So the numbers are picked by eye, for a day that looks
//! like one and for a night in which one still finds the way. They say nothing about the game.

use bevy::math::{FloatExt, Vec3};
use nvengine_render::StarlightState;
use nvsim_almanac::Planet;

use crate::weather::WeatherLight;

/// The air when the sun is this high.
struct Hour {
    /// How high the sun is, in degrees.
    sun: f32,
    /// The colours overhead, at the horizon, at the horizon where the sun is, and above that. They are
    /// written as a screen has them, like a colour of a web page.
    colours: [u32; 4],
    /// How much of the last two colours there is.
    glow: f32,
    /// The light of the whole sky on the ground, in candela per square metre.
    around: f32,
    /// The magnitude of the faintest star that is seen.
    faintest: f32,
}

/// From the darkest night to noon. Between two of them the numbers go evenly.
#[allow(
    clippy::unreadable_literal,
    reason = "two digits are one part of a colour"
)]
const HOURS: [Hour; 12] = [
    hour(
        -18.0,
        [0x060912, 0x0d1422, 0x0d1422, 0x0a0f1b],
        0.0,
        60.0,
        6.5,
    ),
    hour(
        -14.0,
        [0x080d1b, 0x162036, 0x242a3a, 0x131c30],
        0.5,
        63.0,
        5.8,
    ),
    hour(
        -10.0,
        [0x0e1934, 0x2a3854, 0x7a5040, 0x3a4458],
        0.8,
        67.0,
        4.2,
    ),
    hour(
        -7.0,
        [0x172b56, 0x435272, 0xc87444, 0x747a80],
        0.95,
        75.0,
        2.4,
    ),
    hour(
        -4.0,
        [0x284a80, 0x70789a, 0xf09448, 0xb8a890],
        1.0,
        90.0,
        0.0,
    ),
    hour(
        -1.0,
        [0x3c68a4, 0xa09eac, 0xfcae58, 0xdcc8a0],
        1.0,
        115.0,
        -2.0,
    ),
    hour(
        2.0,
        [0x467ab6, 0xb8b8b8, 0xfec678, 0xe6d8b4],
        0.9,
        140.0,
        -3.5,
    ),
    hour(
        6.0,
        [0x4a7fbe, 0xbcc8d0, 0xf6dcac, 0xdcdccc],
        0.7,
        190.0,
        -4.6,
    ),
    hour(
        12.0,
        [0x457cc0, 0xb4cbdc, 0xe6e4d4, 0xc4d4dc],
        0.45,
        240.0,
        -5.0,
    ),
    hour(
        25.0,
        [0x3a72bc, 0xa9c8e0, 0xc4dae6, 0xb0cce0],
        0.3,
        280.0,
        -5.0,
    ),
    hour(
        50.0,
        [0x2f67b4, 0xa2c4e0, 0xa2c4e0, 0xa2c4e0],
        0.0,
        300.0,
        -5.0,
    ),
    hour(
        90.0,
        [0x295fae, 0xa0c3e0, 0xa0c3e0, 0xa0c3e0],
        0.0,
        300.0,
        -5.0,
    ),
];

const fn hour(sun: f32, colours: [u32; 4], glow: f32, around: f32, faintest: f32) -> Hour {
    Hour {
        sun,
        colours,
        glow,
        around,
        faintest,
    }
}

/// How much of red, green and blue the air takes away from light that comes from straight up. Low
/// light has a longer way through the air, so it is red.
const AIR: Vec3 = Vec3::new(0.045, 0.095, 0.21);

/// The light of a high sun on the ground, in lux.
const SUN: f32 = 2000.0;
/// Between these heights the light of the sun comes, when a weather says how strong it is.
pub const SUN_COMES: [f32; 2] = [-0.6, 3.0];
/// The light of the full moon on the ground, in lux, by colour. It is bluish, as eyes see it.
const MOON: Vec3 = Vec3::new(700.0, 860.0, 1150.0);
/// What the full moon adds to the air when it is high at night, and to the light of the whole sky.
const MOONLIT_AIR: Vec3 = Vec3::new(0.0035, 0.0065, 0.0145);
const MOONLIT_AROUND: f32 = 25.0;
/// By how many magnitudes the full moon hides the faint stars.
const MOON_HIDES: f32 = 1.4;
/// The colour of the light from the whole sky, by day and at night.
const AROUND: [Vec3; 2] = [Vec3::new(0.93, 0.98, 1.0), Vec3::new(0.62, 0.78, 1.0)];

/// How bright the disc of a high sun is, and of one at the horizon. By day it is far more than white. A low
/// one has its colour, which is only seen below white.
const SUN_DISC: [f32; 2] = [1.0, 40.0];
/// What the air adds around a high sun.
const HALO: f32 = 0.9;

/// How bright a white place of the moon is, by day and at night.
const MOON_DISC: [f32; 2] = [0.5, 1.25];
/// How bright the dark half of a new moon is at night, as a part of the lit one, by colour. The light is
/// that of the earth, which is blue.
const EARTHSHINE: Vec3 = Vec3::new(0.016, 0.021, 0.03);

/// What the air at the edge of a full moon adds at night.
const MOON_GLOW: Vec3 = Vec3::new(0.06, 0.072, 0.095);

/// How far bright and faint stars are apart, and how bright all of them are.
const STAR_CONTRAST: f32 = 0.5;
const STAR_STRENGTH: f32 = 0.2;
/// How much larger bright stars get with each step of their strength.
const STAR_GROWTH: f32 = 0.45;

/// How a night without the moon shows the Milky Way, as a part of the picture of it. The picture is a
/// photograph of a long time, so it has more light and colour than an eye sees, and a part of that stays.
const MILKY_WAY: f32 = 0.5;

/// What the player chose. Every number is how many times.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Taste {
    /// How large the sun and the moon are drawn. 1 is their real size.
    pub sun_size: f32,
    pub moon_size: f32,
    /// How strong the stars are. With 1 all of them are equally wide.
    pub stars: f32,
    /// How bright the Milky Way is.
    pub milky_way: f32,
}

/// What the sky looks like.
pub struct Look {
    pub overhead: Vec3,
    pub horizon: Vec3,
    pub glow: Vec3,
    pub above_glow: Vec3,
    pub glow_strength: f32,
    pub halo: Vec3,
    pub sun_disc: Vec3,
    pub moon_lit: Vec3,
    pub moon_dark: Vec3,
    pub moon_glow: Vec3,
    pub starlight: StarlightState,
    pub milky_way: Vec3,
    pub sun_light: Vec3,
    pub moon_light: Vec3,
    /// How much of the light of a full moon that is high there is.
    pub moon_share: f32,
    pub around: Vec3,
}

impl Look {
    /// Takes the light of a weather in the place of that of this file, with the sun so many degrees high. The moon that is up
    /// and how much of it is lit say how much of the light of a night comes from one side.
    pub fn lights_by(&mut self, weather: &WeatherLight, sun: f32) {
        self.around = weather.around;
        self.sun_light = weather.sun * smooth(SUN_COMES[0], SUN_COMES[1], sun);
        self.moon_light = weather.moon * self.moon_share;
    }

    /// Pulls the air to the colours that the weather has for the sky, straight up and at the horizon, as far as its clouds are
    /// thick. The real air is blue there, and the holes in the clouds of a storm would shine. `clear` is that of
    /// [`SkyState`](nvengine_render::SkyState::clear), so in clear weather nothing changes.
    pub fn under_clouds(&mut self, [above, horizon]: [Vec3; 2], clear: f32) {
        self.overhead = above.lerp(self.overhead, clear);
        self.horizon = horizon.lerp(self.horizon, clear);
        self.glow_strength *= clear;
        self.halo *= clear;
        self.moon_glow *= clear;
    }
}

/// The look for the height of the sun and of the moon, in radians, and for how much of the moon is lit.
pub fn look(sun: f32, moon: f32, lit: f32, taste: Taste) -> Look {
    let (sun, moon) = (sun.to_degrees(), moon.to_degrees());
    let now = at(sun);
    // The moon gives light when it is up and the sun is well down. A half moon gives far less than half
    // of the light of a full one.
    let night = 1.0 - smooth(-9.0, -2.0, sun);
    let moonlit = night * smooth(-0.5, 8.0, moon) * lit * lit;
    let day = smooth(-8.0, 6.0, sun);
    let clear = through_air(90.0);
    let sun_colour = through_air(sun) / clear;
    let moon_colour = (through_air(moon) / clear).powf(0.6);
    let up = |height: f32| smooth(-0.6, 0.6, height);
    // To the eye a low sun is orange, not red.
    let low = sun_colour.powf(0.4);
    let moon_share = moonlit * up(moon);
    let disc = (low / low.max_element()).lerp(sun_colour, smooth(4.0, 20.0, sun))
        * SUN_DISC[0].lerp(SUN_DISC[1], smooth(2.0, 14.0, sun));
    let moon_disc = MOON_DISC[1].lerp(MOON_DISC[0], day);
    let faintest = now.faintest - MOON_HIDES * moonlit;
    Look {
        overhead: now.overhead + MOONLIT_AIR * moonlit,
        horizon: now.horizon + MOONLIT_AIR * moonlit * 2.0,
        glow: now.glow + MOONLIT_AIR * moonlit * 2.0,
        above_glow: now.above_glow + MOONLIT_AIR * moonlit * 1.5,
        glow_strength: now.glow_strength,
        halo: now.horizon * sun_colour.powf(0.5) * HALO * smooth(-6.0, 4.0, sun),
        sun_disc: disc,
        moon_lit: moon_colour * moon_disc,
        moon_dark: moon_colour * EARTHSHINE * MOON_DISC[1] * night * (1.0 - lit),
        moon_glow: moon_colour * MOON_GLOW * moonlit,
        starlight: StarlightState {
            faintest,
            contrast: STAR_CONTRAST,
            // Stronger stars get larger more than brighter, or the faint ones become a fog.
            strength: STAR_STRENGTH * taste.stars.min(taste.stars.max(0.0).sqrt()),
            growth: STAR_GROWTH * (taste.stars - 1.0).max(0.0),
        },
        milky_way: Vec3::splat(MILKY_WAY * taste.milky_way * smooth(4.7, 6.5, faintest)),
        sun_light: sun_colour * SUN * up(sun),
        moon_light: MOON * moon_colour * moon_share,
        moon_share,
        around: AROUND[1].lerp(AROUND[0], day) * (now.around + MOONLIT_AROUND * moonlit),
    }
}

/// The numbers of the table for a height of the sun.
struct Now {
    overhead: Vec3,
    horizon: Vec3,
    glow: Vec3,
    above_glow: Vec3,
    glow_strength: f32,
    around: f32,
    faintest: f32,
}

fn at(sun: f32) -> Now {
    let sun = sun.clamp(HOURS[0].sun, HOURS[HOURS.len() - 1].sun);
    let next = HOURS.partition_point(|hour| hour.sun < sun).max(1);
    let [low, high] = [&HOURS[next - 1], &HOURS[next]];
    let part = (sun - low.sun) / (high.sun - low.sun);
    let colour = |which: usize| linear(low.colours[which]).lerp(linear(high.colours[which]), part);
    Now {
        overhead: colour(0),
        horizon: colour(1),
        glow: colour(2),
        above_glow: colour(3),
        glow_strength: low.glow.lerp(high.glow, part),
        around: low.around.lerp(high.around, part),
        faintest: low.faintest.lerp(high.faintest, part),
    }
}

/// How much light of each colour is left on its way through the air, for something this many degrees
/// high. The length of the way is the formula of Kasten and Young of 1989.
fn through_air(height: f32) -> Vec3 {
    let height = height.max(-0.8);
    let way = 1.0 / (height.to_radians().sin() + 0.505_72 * (height + 6.079_95).powf(-1.636_4));
    (-AIR * way).exp()
}

/// From 0 below `from` to 1 above `to`, without an edge.
pub fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let part = ((x - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// The colour of a web page as light.
fn linear(colour: u32) -> Vec3 {
    let [_, r, g, b] = colour.to_be_bytes();
    Vec3::from_array([r, g, b].map(|part| {
        let part = f32::from(part) / 255.0;
        if part <= 0.040_45 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    }))
}

/// The colour of a planet. Their light is that of the sun, and Mars makes it red.
pub fn planet_colour(planet: Planet) -> Vec3 {
    star_colour(match planet {
        Planet::Mars => 1.4,
        Planet::Mercury | Planet::Saturn => 1.0,
        Planet::Venus | Planet::Jupiter => 0.8,
    })
}

/// The colour of a star from its colour index B-V, of which the largest part is 1. Blue stars are below
/// 0, the sun is at 0.65, and red ones are at 1.5 and more.
///
/// The temperature is the formula of Ballesteros of 2012. The colour of the temperature is a fit through
/// a few points of the light of a black body, drawn paler, because eyes see little colour in a star.
#[allow(
    clippy::unreadable_literal,
    reason = "two digits are one part of a colour"
)]
pub fn star_colour(index: f32) -> Vec3 {
    let index = index.clamp(-0.4, 2.0);
    let temperature = 4600.0 * (1.0 / (0.92 * index + 1.7) + 1.0 / (0.92 * index + 0.62));
    let points = [
        (2500.0, 0xff9d3f),
        (3500.0, 0xffc185),
        (5000.0, 0xffe2c8),
        (6600.0, 0xffffff),
        (9000.0, 0xd2dfff),
        (15000.0, 0xb3caff),
        (30000.0, 0xa1bfff),
    ];
    let next = points.partition_point(|point| point.0 < temperature);
    let next = next.clamp(1, points.len() - 1);
    let [low, high] = [points[next - 1], points[next]];
    let part = ((temperature - low.0) / (high.0 - low.0)).clamp(0.0, 1.0);
    linear(low.1).lerp(linear(high.1), part)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The look for heights in degrees.
    fn look_at(sun: f32, moon: f32, lit: f32) -> Look {
        let taste = Taste {
            sun_size: 4.0,
            moon_size: 4.0,
            stars: 2.0,
            milky_way: 1.0,
        };
        look(sun.to_radians(), moon.to_radians(), lit, taste)
    }

    fn numbers(look: &Look) -> Vec<f32> {
        let light = look.starlight;
        let colours = [
            look.overhead,
            look.horizon,
            look.glow,
            look.above_glow,
            look.halo,
            look.moon_lit,
            look.moon_dark,
            look.moon_glow,
            look.sun_disc / SUN_DISC[1],
            look.sun_light / SUN,
            look.moon_light / MOON.z,
            look.around / 300.0,
            look.milky_way,
        ];
        let colours = colours.into_iter().flat_map(|colour| colour.to_array());
        colours
            .chain([look.glow_strength, light.faintest, light.contrast])
            .collect()
    }

    #[test]
    fn nothing_jumps_while_the_sun_and_the_moon_rise_and_set() {
        let mut before = numbers(&look_at(-90.0, 90.0, 1.0));
        for step in 1..=18_000_i16 {
            let sun = f32::from(step) / 100.0 - 90.0;
            // Full, half and new, high and low.
            let now = look_at(sun, -sun, 1.0);
            let now = numbers(&now);
            for (number, (was, is)) in before.iter().zip(&now).enumerate() {
                assert!((was - is).abs() < 0.03, "number {number} at {sun}");
                assert!(is.is_finite());
            }
            before = now;
        }
    }

    #[test]
    fn it_gets_darker_and_more_stars_come_out_as_the_sun_goes_down() {
        let mut before = look_at(60.0, -30.0, 0.5);
        for sun in [30.0, 10.0, 4.0, 0.0, -3.0, -6.0, -9.0, -12.0, -16.0] {
            let now = look_at(sun, -30.0, 0.5);
            assert!(now.overhead.element_sum() <= before.overhead.element_sum() * 1.15);
            assert!(now.around.max_element() < before.around.max_element());
            assert!(now.starlight.faintest >= before.starlight.faintest);
            before = now;
        }
        // The brightest star is of magnitude -1.5: none by day, and those that eyes see at night.
        assert!(look_at(10.0, -30.0, 0.5).starlight.faintest < -4.5);
        assert!((look_at(-40.0, -30.0, 0.5).starlight.faintest - 6.5).abs() < 1e-6);
    }

    #[test]
    fn the_ground_has_the_light_of_the_sun_or_of_the_moon_and_never_of_one_that_is_down() {
        assert_eq!(look_at(-1.0, 40.0, 1.0).sun_light, Vec3::ZERO);
        assert_eq!(look_at(-40.0, -1.0, 1.0).moon_light, Vec3::ZERO);
        assert_eq!(look_at(10.0, 40.0, 1.0).moon_light, Vec3::ZERO);
        let [full, half] = [1.0, 0.5].map(|lit| look_at(-40.0, 40.0, lit).moon_light);
        assert!(half.max_element() > 0.0 && half.max_element() * 3.0 < full.max_element());
        assert!(full.element_sum() < look_at(40.0, -40.0, 1.0).sun_light.element_sum() / 2.0);
    }

    #[test]
    fn low_light_is_red_and_high_light_is_white() {
        let low = look_at(1.0, -40.0, 1.0).sun_light;
        assert!(low.x > 2.0 * low.y && low.y > 2.0 * low.z, "{low}");
        let high = look_at(80.0, -40.0, 1.0).sun_light;
        assert!(high.min_element() > 0.95 * high.max_element(), "{high}");
    }

    #[test]
    fn a_star_has_the_colour_of_its_index() {
        let [blue, sun, red] = [-0.2, 0.65, 1.8].map(star_colour);
        assert!(blue.z > blue.x && red.x > 1.5 * red.z);
        assert!(sun.min_element() > 0.75, "{sun}");
        let [mars, venus] = [Planet::Mars, Planet::Venus].map(planet_colour);
        assert!(mars.z < venus.z && mars.x > 1.3 * mars.z, "{mars}");
        for colour in [blue, sun, red] {
            assert!((colour.max_element() - 1.0).abs() < 1e-3);
        }
    }
}
