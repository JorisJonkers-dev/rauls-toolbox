// SPDX-License-Identifier: GPL-3.0-only
//! The files of a face, as the maker of the face system describes them.
//!
//! * [`tri`]: the mesh of a head or of a part of it, with its expressions and the shapes of its mouth (`.tri`).
//! * [`egm`]: the shapes that a mesh can take, such as a wide nose (`.egm`).
//! * [`egt`]: the colours that a picture of skin can take (`.egt`).
//! * [`ctl`]: which mix of shapes and colours is "older" or "a wider nose" (`.ctl`).
//!
//! Every reader takes the bytes of one file and gives plain values. Nothing here opens a file, draws, or knows whose
//! face it is: the numbers of one face are in the records of the plugins.
//!
//! What is known of the files, with a tag and a source for each claim, is in `specs/faces/face-files.md`. No file of a
//! game was read for it.

#![forbid(unsafe_code)]

// So that the made-up files can be used by the unit tests and by `tests/fuzz_seeds.rs`.
#[cfg(test)]
extern crate self as nvdata_face;

pub mod ctl;
pub mod egm;
pub mod egt;
mod error;
mod io;
pub mod tri;

#[cfg(test)]
mod tests;

pub use error::{FaceError, Result};
pub use io::Moves;

/// The most modes of one kind that a file may have. A face has 50 of one kind and 30 of another (C2).
pub const MAX_MODES: usize = 1024;
/// The most vertices that a mesh may have.
pub const MAX_VERTICES: usize = 1 << 20;
/// The most rows and the most columns that a picture may have.
pub const MAX_SIDE: usize = 8192;
/// The most things with a name that a file may have of one kind: expressions, controls, or named places.
pub const MAX_NAMED: usize = 1 << 16;
/// The largest number that is read. One above it, or one that is none, is an error.
pub const LARGEST: f32 = 1e9;
