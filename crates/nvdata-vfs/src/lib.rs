// SPDX-License-Identifier: GPL-3.0-only

//! The single source of file precedence between mod folders and archives.
//!
//! The README gives the order, the folding rule, and which claims are hypotheses.

#![forbid(unsafe_code)]

mod build;
pub mod limited;
pub mod lod_resolve;
pub mod override_file;
mod scan;
pub mod subtree;
mod vfs;

pub use build::VfsBuilder;
pub use nvdata_precedence::{
    ArchiveStrength, ArchiveTier, OverrideRank, PathRefused, SourceKind, VPath,
};
pub use vfs::{ArchiveListing, Problem, Provider, Vfs, WriteRefused};
