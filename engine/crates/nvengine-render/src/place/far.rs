// SPDX-License-Identifier: GPL-3.0-only

//! The far land: blocks of land and of things. Its trees are [`TreesState`](super::TreesState).

use std::sync::Arc;

use bevy::math::Vec3;

use crate::digest::{PLACE, digest};

/// The square of cells for which a far block stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FarId {
    /// How many cells it has along a side: 4, 8, 16 or 32. More is coarser.
    pub side: u8,
    /// Its south-west cell, to the east and to the north on the grid of the worldspace.
    pub grid: [i32; 2],
}

/// A block of far land or of far things. What of it is inside [`Place::near`](super::Place::near) is not seen.
#[derive(Debug, Clone, PartialEq)]
pub struct FarBlockState {
    /// The file with its model, by its path in the game.
    pub model: Arc<str>,
    /// Where it stands.
    pub place: Vec3,
    /// The files with its pictures. Without them it has those that the model names.
    pub pictures: Option<FarPictures>,
}

/// The pictures of a block of land.
#[derive(Debug, Clone, PartialEq)]
pub struct FarPictures {
    /// The one with the colours.
    pub colours: Arc<str>,
    /// The one that says where the land faces.
    pub normals: Arc<str>,
}

digest!(FarId { side, grid });
digest!(FarBlockState { model, place in PLACE, pictures });
digest!(FarPictures { colours, normals });
