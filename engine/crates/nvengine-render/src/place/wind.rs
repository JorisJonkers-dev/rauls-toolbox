// SPDX-License-Identifier: GPL-3.0-only

//! Wind.

use bevy::math::Vec2;

use crate::digest::{DIRECTION, LIGHT, digest};

/// The wind of the weather. Grass, what falls and the clouds go by the same one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindState {
    /// Where it blows to: east and south, as x and z of a place. The length is 1.
    pub direction: Vec2,
    /// How strong it is, from 0 to 1, which is the strongest that a record can state.
    pub strength: f32,
}

digest!(WindState { direction in DIRECTION, strength in LIGHT });
