// SPDX-License-Identifier: GPL-3.0-only
//! Solid plants from flat pictures.
//!
//! A plant is often a few flat cards with a picture on them. This crate makes corners and triangles of such a picture, so
//! that the plant has a side and a back too:
//!
//! * [`tuft()`]: a tuft of grass becomes ribbons that are bent and lean to all sides.
//! * [`bent_card`]: a card with leaves becomes a grid that is bent.
//! * [`tree()`]: the picture of a whole tree becomes a round trunk, branches and a crown full of leaves.
//!
//! The colours stay those of the picture: every [`Corner`] says where it is in it, and also what the wind needs. A picture
//! that does not fit is refused with a [`Reason`], and its plant keeps the cards that it has.
//!
//! The same picture gives the same shape on every machine, to the last bit: only sums, products, quotients and square roots
//! are used, whose results are the same everywhere. Nothing here opens a file or draws.

#![forbid(unsafe_code)]

// So that the made-up plants can be used by the unit tests, the example and the benchmark.
#[cfg(test)]
extern crate self as nvdata_shapes;

mod blades;
mod chance;
pub mod leaf;
mod mask;
pub mod picture;
mod ribbon;
pub mod shape;
pub mod tree;
pub mod tuft;
mod vector;
mod web;

#[cfg(test)]
mod tests;

pub use leaf::bent_card;
pub use picture::{Picture, Reason, WHOLE};
pub use shape::{Corner, Shape};
pub use tree::{Tree, tree};
pub use tuft::{Tuft, tuft};
