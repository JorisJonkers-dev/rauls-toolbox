// SPDX-License-Identifier: GPL-3.0-only

//! Grass.

use std::sync::Arc;

use bevy::math::{Quat, Vec3};
use nvdata_resolve::FormId;

use super::Shared;
use crate::digest::{LIGHT, PLACE, digest};
use crate::ground::CellId;

/// One kind of grass in one cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GrassId {
    /// The cell in which it grows.
    pub cell: CellId,
    /// The record of the grass.
    pub kind: FormId,
}

/// All grass of one kind in a cell.
#[derive(Debug, Clone, PartialEq)]
pub struct GrassState {
    /// The file with the model of a tuft, by its path in the game.
    pub model: Arc<str>,
    /// How long it takes to sway to and fro, in seconds.
    pub period: f32,
    /// The tufts.
    pub tufts: Shared<[TuftState]>,
}

/// One tuft of grass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TuftState {
    /// Where it grows.
    pub place: Vec3,
    /// How it is turned.
    pub rotation: Quat,
    /// How many times wider it is than in the file.
    pub width: f32,
    /// How many times higher it is than in the file.
    pub height: f32,
    /// By what the colours of the model are multiplied. It is linear.
    pub colour: Vec3,
}

digest!(GrassId { cell, kind });
digest!(GrassState { model, period in LIGHT, tufts });
digest!(TuftState { place in PLACE, rotation, width in LIGHT, height in LIGHT, colour in LIGHT });
