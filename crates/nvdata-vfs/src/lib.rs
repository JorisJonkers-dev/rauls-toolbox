// SPDX-License-Identifier: GPL-3.0-only

//! The single source of file precedence between mod folders and archives.
//!
//! The README gives the order, the folding rule, and which claims are hypotheses.

#![forbid(unsafe_code)]

mod build;
pub mod limited;
pub mod lod_resolve;
mod path;
mod scan;
pub mod subtree;
mod vfs;

pub use build::VfsBuilder;
pub use path::{PathRefused, VPath};
pub use vfs::{
    ArchiveListing, ArchiveStrength, ArchiveTier, OverrideRank, Problem, Provider, SourceKind, Vfs,
    WriteRefused,
};
