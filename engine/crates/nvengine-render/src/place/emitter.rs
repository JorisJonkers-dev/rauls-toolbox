// SPDX-License-Identifier: GPL-3.0-only

//! What gives particles: fire, smoke, steam, rain and snow.

use std::sync::Arc;
use std::time::Duration;

use bevy::math::{Quat, Vec3};

use crate::digest::{LIGHT, PLACE, digest};

/// A model with particle systems. The particles are a function of its file, its seed and its age, so they are not here.
#[derive(Debug, Clone, PartialEq)]
pub struct EmitterState {
    /// The file with the model, by its path in the game. Every particle system in it plays.
    pub model: Arc<str>,
    /// Where it is. What falls from the sky goes with the camera.
    pub place: Vec3,
    /// How it is turned.
    pub rotation: Quat,
    /// How many times larger it is than in the file.
    pub size: f32,
    /// Two emitters with one file and one age look alike only when they have the same.
    pub seed: u64,
    /// When it began. Its age is how much later [`Place::time`](super::Place::time) is.
    pub born: Duration,
    /// The most particles that it may have, when a record says so beside the file.
    pub limit: Option<u32>,
    /// How many of its particles there are, from 0 to 1. Rain that begins or ends has less than all of them.
    pub share: f32,
}

digest!(EmitterState {
    model,
    place in PLACE,
    rotation,
    size in LIGHT,
    seed,
    born,
    limit,
    share in LIGHT,
});
