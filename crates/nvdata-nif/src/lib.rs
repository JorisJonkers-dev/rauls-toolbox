// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-nif
//! A clean-room generic reader and writer for the NIF container, version 20.2.0.7 (the version Fallout 3 and
//! New Vegas meshes use).
//!
//! The header, the block table, the string table and the footer are modelled in full. `NiNode`, `NiTriShape`,
//! `NiTriShapeData` and the common property blocks (`NiAlphaProperty`, `NiMaterialProperty`,
//! `NiZBufferProperty`) are typed values; every other block is carried as the exact bytes the header sizes it by,
//! so files that hold blocks this crate does not understand still round trip byte for byte. There is no block
//! profile for the New Vegas LOD meshes here: which blocks a terrain or object block mesh holds is a later,
//! separately recorded step.
//!
//! [`model`] gives the static geometry of any model of the game as plain data, [`figure`] the nodes and the skins of one
//! that moves, [`surface`] how the parts of both look, [`motion`] the animations of a file, [`solid`] what a body bumps
//! into, [`particles`] the fire, smoke and dust of a model, [`shapes`] the shapes of a model that change corner by
//! corner, and [`furniture`] where people sit and lie on it.
//!
//! Layout facts come from the rows in `provenance/sources.toml` named in the `source:` comments.

#![forbid(unsafe_code)]

mod block;
mod error;
mod fields;
pub mod figure;
mod file;
pub mod furniture;
mod io;
pub mod joints;
mod links;
pub mod model;
pub mod motion;
mod object;
pub mod particles;
pub mod shapes;
pub mod solid;
pub mod surface;
mod terrain;

pub use block::{
    AvObject, Body, GeometryData, NiAlphaProperty, NiMaterialProperty, NiNode, NiTriShape,
    NiTriShapeData, NiTriStripsData, NiZBufferProperty, ObjectNet, Profile, Vec3, names,
};
pub use error::{NifError, Result};
pub use file::{Block, ExportInfo, Header, MAX_BLOCKS, NifFile};
pub use links::MAX_BYTES;
pub use object::{
    FAR_LIGHTS_MARKER, FarLightsShape, MAX_TEXTURE_PATH, ObjectBlock, ObjectShape, SEGMENTS,
    object_block, object_block_shapes, object_block_with_lights, read_object_shapes,
};
pub use terrain::{TerrainBlock, WaterShape, terrain_block};
