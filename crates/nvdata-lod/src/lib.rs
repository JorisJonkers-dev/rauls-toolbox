// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-lod
//! The far land of a worldspace: the files in which New Vegas and Fallout 3 have what is seen beyond the cells that are
//! near.
//!
//! * [`names`]: where each file is, and which file a name means.
//! * [`files`]: which of them a worldspace has, on one grid.
//! * [`settings`]: the settings of a worldspace (`.dlodsettings`).
//! * [`block`]: a block of far land or of far things (`.nif`).
//! * [`trees`]: a list of far trees (`.dtl`) and the list of their kinds (`treetypes.lst`). [`kinds`] puts the two together.
//!
//! `lodwright` writes these files and the engine reads them, and both have the names and the layouts from here. Nothing
//! here reads a disk: a caller hands over names and bytes.
//!
//! A `// source: <id>` comment names a row of the provenance records in `notices/lodwright-rs/provenance/`.

#![forbid(unsafe_code)]

pub mod block;
mod error;
pub mod files;
pub mod kinds;
pub mod names;
pub mod settings;
pub mod trees;

pub use error::Error;
