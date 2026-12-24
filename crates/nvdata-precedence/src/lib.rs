// SPDX-License-Identifier: GPL-3.0-only

//! The rules of file precedence as plain values, with no input and output: how two spellings of a
//! path are compared ([`VPath`]), which of two archives wins ([`ArchiveStrength`]) and what a caller
//! may put in front of the usual order ([`OverrideRank`]).
//!
//! `nvdata-vfs` applies them to folders and archives; its README gives the whole order and says which
//! claims are not verified. A domain crate that needs one of the rules takes it from here.

#![forbid(unsafe_code)]

mod path;
mod rank;

pub use path::{PathRefused, VPath, parts};
pub use rank::{ArchiveStrength, ArchiveTier, OverrideRank, SourceKind};
