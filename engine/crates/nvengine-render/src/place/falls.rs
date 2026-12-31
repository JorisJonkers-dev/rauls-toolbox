// SPDX-License-Identifier: GPL-3.0-only

//! Rain and snow.

use bevy::math::Vec2;

use super::Shared;
use crate::digest::{LIGHT, PLACE, digest};

/// What falls from the sky around the camera. It goes down in the [wind](super::WindState) of the place.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FallsState {
    /// How dense the rain is, from 0 to 1, which is a heavy shower.
    pub rain: f32,
    /// The same for snow. Both are there while one weather goes over into another.
    pub snow: f32,
    /// How wet the ground is under the open sky, from 0 to 1. It stays wet for a while after the rain.
    pub wet: f32,
    /// What keeps things dry. Without it all of the place is under the open sky.
    pub roofs: Option<Shared<RoofsState>>,
}

digest!(FallsState { rain in LIGHT, snow in LIGHT, wet in LIGHT, roofs });

/// How high the highest thing is over each point of a square around the camera. What is lower than that has a roof.
#[derive(Debug, PartialEq)]
pub struct RoofsState {
    /// The corner in the north-west: the x and the z of a place.
    pub corner: Vec2,
    /// The height at each point as the y of a place, [`Self::SIDE`] of them in a row from the west to the east, and the rows from the
    /// north to the south. [`Self::OPEN`] where no thing stands. The first point is half a [`Self::STEP`] from the corner.
    pub heights: Vec<f32>,
}

impl RoofsState {
    /// How many points a row has, and how many rows there are.
    pub const SIDE: u16 = 256;
    /// How far two points of a row are from each other, in metres.
    pub const STEP: f32 = 0.5;
    /// Lower than every place.
    pub const OPEN: f32 = f32::MIN;
}

digest!(RoofsState { corner in PLACE, heights in PLACE });
