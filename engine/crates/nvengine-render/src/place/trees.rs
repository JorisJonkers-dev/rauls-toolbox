// SPDX-License-Identifier: GPL-3.0-only

//! Trees that are flat pictures. A tree with a model is a mesh like any other thing.

use std::sync::Arc;

use bevy::math::{Rect, Vec2, Vec3};

use super::Shared;
use crate::digest::{LIGHT, PLACE, digest};

/// The trees of a cell, or of a square of far cells.
#[derive(Debug, Clone, PartialEq)]
pub struct TreesState {
    /// The file with the picture that has every kind of tree of the worldspace, by its path in the game.
    pub picture: Arc<str>,
    /// The trees.
    pub trees: Shared<[TreeState]>,
}

/// One tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeState {
    /// Where the middle of its foot is.
    pub place: Vec3,
    /// How wide and how high it is, in metres.
    pub size: Vec2,
    /// The part of the picture with its kind. Both sides of the picture go from 0 to 1, from the left and from the top.
    pub part: Rect,
}

digest!(TreesState { picture, trees });
digest!(TreeState { place in PLACE, size in PLACE, part in LIGHT });
