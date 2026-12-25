// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-land
//! The ground of a cell: what the records LAND, CELL and WRLD of a plugin say about it.
//!
//! Every function takes the payload of one subrecord, already inflated, and returns plain values. Nothing here reads
//! a file or walks the groups of a plugin, and `FormID`s stay as the plugin stores them.
//!
//! * [`heights`]: the heights of a cell (`VHGT`).
//! * [`layers`]: normals, vertex colours and texture layers (`VNML`, `VCLR`, `BTXT`, `ATXT`, `VTXT`).
//! * [`land`]: a whole `LAND` record, collected from its subrecords in order.
//! * [`cell`]: where a `CELL` lies and what its flags and water height are (`XCLC`, `DATA`, `XCLW`).
//! * [`world`]: the parent of a `WRLD`, what it takes from it, its default heights and its corners.
//!
//! The claims about the game are in `specs/records/cell-world-land.md`; the README lists what this crate takes from
//! them. A `// source: <id>` comment names a row of the provenance records in `notices/lodwright-rs/provenance/`.

#![forbid(unsafe_code)]

pub mod cell;
mod error;
pub mod heights;
pub mod land;
pub mod layers;
pub mod world;
#[cfg(any(test, feature = "writer"))]
pub mod write;

pub use error::Error;
