// SPDX-License-Identifier: GPL-3.0-only

//! Trees that are flat pictures. A tree with a model is a mesh like any other thing.

use std::sync::Arc;

use bevy::math::{Rect, Vec2, Vec3};
use nvdata_resolve::FormId;

use super::Shared;
use crate::digest::{LIGHT, PLACE, digest};
use crate::ground::CellId;

/// One kind of tree in one cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TreesId {
    /// The cell in which they stand.
    pub cell: CellId,
    /// The record of the tree.
    pub kind: FormId,
}

/// The trees of a kind in a cell, or all trees of a square of far cells.
#[derive(Debug, Clone, PartialEq)]
pub struct TreesState {
    /// The file with the picture, by its path in the game. Those of far cells have every kind of tree of the worldspace in one.
    pub picture: Arc<str>,
    /// By what the colours of the picture are multiplied, as linear light.
    pub bright: f32,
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

digest!(TreesId { cell, kind });
digest!(TreesState { picture, bright in LIGHT, trees });
digest!(TreeState { place in PLACE, size in PLACE, part in LIGHT });
