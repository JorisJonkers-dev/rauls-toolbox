// SPDX-License-Identifier: GPL-3.0-only
//! The description of a tree (`.spt`).
//!
//! The file does not hold the mesh of a tree. It says how the tree grows: how long its branches are, how many there
//! are, how they bend, and which pictures cover them. A tree is grown from that and a number for chance.
//!
//! * [`section`]: the file as it is stored: numbered sections, one in the other. Written again, it is the same file.
//! * [`tree`]: what the sections mean, as plain values with names.
//! * [`curve`]: the curves that say how something changes along a branch.
//!
//! Nothing here opens a file or grows a tree. What is known of the files, with a tag and a source for each claim, is in
//! `specs/trees/tree-files.md`. No file of a game was read for it.

#![forbid(unsafe_code)]

// So that the made-up files can be used by the unit tests and by `tests/fuzz_seeds.rs`.
#[cfg(test)]
extern crate self as nvdata_tree;

pub mod curve;
mod error;
mod fields;
pub mod section;
pub mod tree;

pub use error::{Result, TreeError};

#[cfg(test)]
mod tests;

/// The most sections that a file may have.
pub const MAX_SECTIONS: usize = 1 << 18;
/// The most blocks that may be in each other. The described ones go four deep.
pub const MAX_DEPTH: usize = 8;
/// The largest number that is read. One above it, or one that is none, is an error.
pub const LARGEST: f32 = 1e9;
