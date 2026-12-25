// SPDX-License-Identifier: GPL-3.0-only

//! What holds a body in the world: the ground, the walls and the steps.
//!
//! [`Solids`] are what is solid in a cell, made from its [`Contents`]. [`step_body`] says where a [`Body`] is one tick
//! later, and it is a pure function.

#![forbid(unsafe_code)]

#[allow(dead_code, reason = "the system comes with the next change")]
mod cache;
mod cell;
mod motion;
mod mover;
mod rules;
mod solids;
#[cfg(test)]
mod testing;

pub use cache::SolidsCache;
pub use cell::CellKey;
pub use motion::Motion;
pub use mover::{Body, Wish, step_body};
pub use rules::Rules;
pub use solids::{Contents, Solids, Thing};
