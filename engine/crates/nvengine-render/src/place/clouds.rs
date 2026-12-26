// SPDX-License-Identifier: GPL-3.0-only

//! Clouds and lightning.

use std::sync::Arc;

use bevy::math::{Vec2, Vec3};

use crate::digest::{LIGHT, digest};

/// What the weather has in the sky.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CloudsState {
    /// The layers, the farthest first. A weather has four at most. While one goes over into another, those of both are here,
    /// each with its share.
    pub layers: Vec<CloudState>,
    /// The light of a lightning at this moment, by colour, in candela per square metre. It comes on top of the light around
    /// and of that of the clouds.
    pub flash: Vec3,
}

/// One layer of clouds over the whole sky.
#[derive(Debug, Clone, PartialEq)]
pub struct CloudState {
    /// The file with its picture, by its path in the game.
    pub picture: Arc<str>,
    /// How far the picture has moved, as a part of its width and of its height.
    pub moved: Vec2,
    /// By what the picture is multiplied. It is linear.
    pub colour: Vec3,
    /// How much of the layer there is, from 0 to 1.
    pub share: f32,
}

digest!(CloudsState { layers, flash in LIGHT });
digest!(CloudState { picture, moved in LIGHT, colour in LIGHT, share in LIGHT });
