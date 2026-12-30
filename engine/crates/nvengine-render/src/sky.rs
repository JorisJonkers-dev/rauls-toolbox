// SPDX-License-Identifier: GPL-3.0-only

//! What is behind everything: the sky of a frame.
//!
//! All directions are unit vectors with the axes of `nvengine_world::axes`: x is east, y is up, and z is
//! south. A colour is linear, and 1 in it is the white of the screen, so more than that is white too.

use std::sync::Arc;

use bevy::ecs::resource::Resource;
use bevy::math::{Mat3, Vec3};

use crate::digest::{DIRECTION, LIGHT, digest};

/// The sky of the next frame. Whoever knows the date and the place writes it.
///
/// Nothing in it is the plain sky, which is there at first: one colour everywhere, and one light that
/// stands still. It is the same `Arc` for as long as nothing in it changed enough to be seen.
#[derive(Resource, Debug, Clone, PartialEq, Default)]
// state: presentation
pub struct Sky(pub Option<Arc<SkyState>>);

/// A sky with a sun, a moon and stars in it, as it is seen from one place.
///
/// It exists so that every backend draws the same sky and works nothing out about it.
#[derive(Debug, Clone, PartialEq)]
pub struct SkyState {
    /// The colours of the air.
    pub air: AirState,
    /// The sun.
    pub sun: SunState,
    /// The moon.
    pub moon: MoonState,
    /// The stars, in directions of their own that stay as they are for a year. It is the same `Arc` for
    /// that long.
    pub stars: Arc<[StarState]>,
    /// Turns the direction of a star into one of the world.
    pub from_stars: Mat3,
    /// The planets, which are seen as stars. Their directions are those of the world.
    pub planets: [StarState; 5],
    /// How the light of a star is shown.
    pub starlight: StarlightState,
    /// The band of the stars that are too far away to be seen one by one.
    pub milky_way: MilkyWayState,
    /// What falls on the ground.
    pub light: LightState,
    /// How much of the light of the sun and of the moon comes through the clouds as it is, from 0 to 1. Under thick clouds
    /// neither of the two is seen, and no beam stands in the air. It is one number for the whole sky.
    pub clear: f32,
    /// How much the clouds spread that light over the whole sky, from 0 to 1, so that shadows are soft and weak. It is another number,
    /// because a fine weather can have clouds before the sun and still hard shadows.
    pub spread: f32,
    /// The light is that of a weather of the game. What a surface makes of the two parts of it is claim C36 of
    /// `specs/weather/weather-climate-and-day.md`.
    pub is_of_weather: bool,
}

/// The colours of the air from the horizon to the point overhead.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirState {
    /// Straight up.
    pub overhead: Vec3,
    /// At the horizon.
    pub horizon: Vec3,
    /// At the horizon where the sun goes down or comes up. It takes the place of the colour that is
    /// there.
    pub glow: Vec3,
    /// Above that glow, where it goes over into the colour overhead.
    pub above_glow: Vec3,
    /// How much of the two there is, from 0 to 1.
    pub glow_strength: f32,
    /// What the air around the sun adds.
    pub halo: Vec3,
}

/// The sun as a disc.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunState {
    /// Where it is.
    pub direction: Vec3,
    /// Half of its width, in radians.
    pub radius: f32,
    /// What its disc adds to the colour of the air.
    pub colour: Vec3,
}

/// The moon as a ball with a map on it. The sun lights it, so its phase is what is seen of the lit half.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoonState {
    /// Where it is.
    pub direction: Vec3,
    /// Half of its width, in radians.
    pub radius: f32,
    /// The way from the moon to the sun.
    pub to_sun: Vec3,
    /// Turns a point of the map into a direction of the world, from the middle of the moon. In the map x
    /// is where longitude and latitude are 0, y is 90 degrees east, and z is the north pole.
    pub from_map: Mat3,
    /// What a white place of the lit half adds to the colour of the air.
    pub lit: Vec3,
    /// What a white place of the dark half adds. That light comes from the earth.
    pub dark: Vec3,
    /// What the air close to the moon adds, at the edge of its disc. Farther away it is less.
    pub glow: Vec3,
    /// The map: a JPEG file with the whole ball. Longitude goes evenly from 180 degrees west on the left
    /// to 180 degrees east on the right, and latitude from the north pole down to the south pole.
    pub map: &'static [u8],
}

/// A star, or a planet that looks like one. It is a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StarState {
    /// Where it is.
    pub direction: Vec3,
    /// How bright it is, in magnitudes: 0 is a bright star, and 6 is one that is hard to see.
    pub magnitude: f32,
    /// Its colour, of which the largest part is 1.
    pub colour: Vec3,
}

/// How bright a star is drawn. A star of magnitude `m` adds
/// `strength * (10^(0.4 * contrast * (faintest - m)) - 1)` times its colour in its middle, and nothing when
/// that is below 0. A backend draws it as a spot with a soft edge, and no brighter than keeps that edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StarlightState {
    /// The magnitude of a star that is just too faint to be seen. A brighter star has a smaller one.
    pub faintest: f32,
    /// How far bright and faint stars are apart: 1 is as they are, and less brings them together, because
    /// a screen cannot show as much as the eye sees.
    pub contrast: f32,
    /// How bright all of them are.
    pub strength: f32,
    /// How much larger a bright star is drawn than a faint one, because a screen shows nothing that is
    /// brighter than white. With 0 all have one size.
    pub growth: f32,
}

/// The glow of the Milky Way, as a picture of the whole sky.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MilkyWayState {
    /// Turns a point of the map into a direction of the world. In the map x is its middle, where longitude
    /// and latitude are 0, y is at 90 degrees of longitude, and z is the north pole.
    pub from_map: Mat3,
    /// What a white place of the map adds to the colour of the air, high in the sky.
    pub light: Vec3,
    /// The map: a JPEG file with the whole sky, as it is seen from inside. Longitude goes evenly from 180
    /// degrees on the left through 0 in the middle down to -180 on the right, and latitude from the north
    /// pole down to the south pole.
    pub map: &'static [u8],
}

/// The light that falls on the things in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightState {
    /// Where the light comes from that has a direction: the sun, or the moon at night.
    pub from: Vec3,
    /// That light in lux, by colour. Nothing when neither of the two is there.
    pub direct: Vec3,
    /// The light from the whole sky in candela per square metre, by colour.
    pub around: Vec3,
}

impl LightState {
    /// How much of the light of a sky a white surface gives back. The strength of the plain sky and of the real one were
    /// chosen under Bevy's own light around, of which a rough surface gives back this share. So a place outside looks as it
    /// did there. The light of a room is that of its record, and a white wall gives back all of it.
    pub const OF_A_SKY: f32 = 0.452_4;
}

/// The light of a number of a file, by colour. 1 stands for 255 in both.
///
/// A plain power is the one way by which the product of two lights is that of their numbers, and the games show the product of
/// numbers. So the light of a file goes through here, and not through the curve of a screen. `numbers.wesl` of the seam says how a
/// surface comes from there to what it shows. What is no light on something, such as the fog, has the curve of a screen.
#[must_use]
pub fn light_of_number(number: Vec3) -> Vec3 {
    number.max(Vec3::ZERO).powf(2.2)
}

digest!(LightState { from in DIRECTION, direct in LIGHT, around in LIGHT });
