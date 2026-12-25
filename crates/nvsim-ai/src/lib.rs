// SPDX-License-Identifier: GPL-3.0-only

//! What people do by themselves.
//!
//! The rules are pure functions over plain data, and know no store:
//!
//! 1. a [`Mesh`] is the ground of one record, and [`Grounds`] are all of them with their joints and their doors;
//! 2. a [`Search`] finds the cheapest [`Way`] over them;
//! 3. [`choose`] takes a [`Task`] from the list of a person, by its [`Schedule`] and its conditions, and an [`Area`] is
//!    its place. A [`Round`] is the row of markers of a patrol.

#![forbid(unsafe_code)]

mod area;
mod ground;
mod grounds;
mod lines;
mod luck;
#[cfg(test)]
#[path = "../tests/made/mod.rs"]
mod made;
mod marks;
mod named;
pub mod numbers;
mod schedule;
mod task;
#[cfg(test)]
mod testing;
mod way;

pub use area::{Area, has_arrived};
pub use ground::{Joint, Marks, Mesh, Parts, RawTriangle, Side, Triangle};
pub use grounds::{Doorway, Exit, Grounds, On, Piece, Spot};
pub use marks::Round;
pub use schedule::Schedule;
pub use task::{Choice, Kind, LeftOut, Near, Place, Task, WhyNot, choose};
pub use way::{NoWay, Search, Stop, Way};

/// What the records of the plugins become: one module per file of `src/forms/`.
pub mod forms {
    include!(concat!(env!("OUT_DIR"), "/forms.rs"));
}
