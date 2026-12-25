// SPDX-License-Identifier: GPL-3.0-only

//! What holds a body in the world: the ground, the walls and the steps.
//!
//! [`Solids`] are what is solid in a cell, made from its [`Contents`]. [`SolidsCache`] keeps those that were made already.

#![forbid(unsafe_code)]

#[allow(dead_code, reason = "the mover comes with the next change")]
mod cache;
mod cell;
#[allow(dead_code, reason = "the mover comes with the next change")]
mod solids;
#[cfg(test)]
mod testing;

pub use cache::SolidsCache;
pub use cell::CellKey;
pub use solids::{Contents, Solids, Thing};
