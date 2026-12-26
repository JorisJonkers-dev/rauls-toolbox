// SPDX-License-Identifier: GPL-3.0-only

//! The sky of the original game, from its files. It is there when the real sky is switched off.

use std::sync::Arc;

use bevy::math::Vec3;

use crate::digest::{DIRECTION, LIGHT, WIDTH, digest};

/// The sky of the original, in the place of [`SceneFrame::sky`](crate::SceneFrame::sky). The clouds are not in it, because
/// they are the same under both.
#[derive(Debug, Clone, PartialEq)]
pub struct DomeState {
    /// The colour straight up. The three are linear, and 1 is the white of the screen.
    pub above: Vec3,
    /// The colour at the horizon.
    pub horizon: Vec3,
    /// The colour below it.
    pub below: Vec3,
    /// What is fixed on the dome, the farthest first: the moons, the sun, and its glare.
    pub discs: Vec<DiscState>,
    /// The night sky.
    pub night: Option<NightState>,
}

/// A picture on the dome.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscState {
    /// The file with the picture, by its path in the game. A moon has one for each phase.
    pub picture: Arc<str>,
    /// Where its middle is. The length is 1.
    pub direction: Vec3,
    /// Half of its width, in radians.
    pub radius: f32,
    /// By what the picture is multiplied. It is linear.
    pub colour: Vec3,
    /// How much of it there is, from 0 to 1.
    pub share: f32,
}

/// The model of the night sky.
#[derive(Debug, Clone, PartialEq)]
pub struct NightState {
    /// The file with the model, by its path in the game.
    pub model: Arc<str>,
    /// By what its stars are multiplied, so nothing by day. It is linear.
    pub colour: Vec3,
}

digest!(DomeState { above in LIGHT, horizon in LIGHT, below in LIGHT, discs, night });
digest!(DiscState { picture, direction in DIRECTION, radius in WIDTH, colour in LIGHT, share in LIGHT });
digest!(NightState { model, colour in LIGHT });
