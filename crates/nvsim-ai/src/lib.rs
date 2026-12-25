// SPDX-License-Identifier: GPL-3.0-only

//! What people do by themselves.
//!
//! The rules are pure functions over plain data, and know no store:
//!
//! 1. a [`Mesh`] is the ground of one record, and [`Grounds`] are all of them with their joints and their doors;
//! 2. a [`Search`] finds the cheapest [`Way`] over them.

#![forbid(unsafe_code)]

mod ground;
mod grounds;
mod lines;
#[cfg(test)]
#[path = "../tests/made/mod.rs"]
mod made;
mod named;
pub mod numbers;
#[cfg(test)]
mod testing;
mod way;

pub use ground::{Joint, Marks, Mesh, Parts, RawTriangle, Side, Triangle};
pub use grounds::{Doorway, Exit, Grounds, On, Piece, Spot};
pub use way::{NoWay, Search, Stop, Way};

/// What the records of the plugins become: one module per file of `src/forms/`.
pub mod forms {
    include!(concat!(env!("OUT_DIR"), "/forms.rs"));
}
