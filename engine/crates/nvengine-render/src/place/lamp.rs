// SPDX-License-Identifier: GPL-3.0-only

//! Lamps.

use bevy::math::Vec3;

use super::WallsState;
use crate::digest::{ANGLE, DIRECTION, LIGHT, PLACE, digest};

/// A lamp that is on, as it is at the moment of the frame.
#[derive(Debug, Clone, PartialEq)]
pub struct LampState {
    /// Where it is.
    pub place: Vec3,
    /// How much light it gives at its place, by colour. The colour is linear, and 1 is the white of the screen. A lamp that
    /// flickers has another one in each frame. A lamp that takes light away has numbers below 0.
    pub colour: Vec3,
    /// How far its light reaches, in metres.
    pub radius: f32,
    /// How its light gets less on the way there: the exponent of its record. The curve is that of the backend.
    pub exponent: f32,
    /// Whether what it shines on throws a shadow. In the files of the games only a spot has a mark for it.
    pub shadow: bool,
    /// The cone of a lamp that does not shine to all sides.
    pub spot: Option<SpotState>,
    /// Where its light ends before its radius. Without it the lamp shines through everything.
    pub walls: Option<WallsState>,
}

impl LampState {
    /// How bright a surface is that is seen as the white of the screen, in candela per square metre. A lamp whose colour is 1
    /// shows a white surface close by like that, and so does as much light from all sides.
    ///
    /// It is the brightness that Bevy shows as 1 as long as nobody changes how much light its camera takes in: 1.2 times 2
    /// to the power of 9.7.
    pub const WHITE: f32 = 998.095_7;
}

/// The cone of a lamp.
#[derive(Debug, Clone, PartialEq)]
pub struct SpotState {
    /// Where it shines to. The length is 1.
    pub direction: Vec3,
    /// The angle from one side of the cone to the other, in radians.
    pub angle: f32,
}

digest!(LampState { place in PLACE, colour in LIGHT, radius in PLACE, exponent in LIGHT, shadow, spot, walls });
digest!(SpotState { direction in DIRECTION, angle in ANGLE });
