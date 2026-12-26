// SPDX-License-Identifier: GPL-3.0-only

//! Fog.

use bevy::math::Vec3;

use crate::digest::{LIGHT, PLACE, digest};

/// The fog of a room or of a weather. Everything in the place fades into it alike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FogState {
    /// Its colour. It is linear, and 1 is the white of the screen.
    pub colour: Vec3,
    /// Where it begins, in metres from the camera.
    pub near: f32,
    /// Where nothing else is seen any more.
    pub far: f32,
    /// How it gets thicker between the two: the power of its record. With 1 it does so evenly.
    pub power: f32,
    /// Past this distance nothing is drawn. Only a room has one.
    pub end: Option<f32>,
}

digest!(FogState { colour in LIGHT, near in PLACE, far in PLACE, power in LIGHT, end in PLACE });
