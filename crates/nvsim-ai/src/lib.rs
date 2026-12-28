// SPDX-License-Identifier: GPL-3.0-only

//! What people do by themselves.
//!
//! The rules are pure functions over plain data, and know no store:
//!
//! 1. a [`Mesh`] is the ground of one record, and [`Grounds`] are all of them with their joints and their doors;
//! 2. a [`Search`] finds the cheapest [`Way`] over them;
//! 3. [`choose`] takes a [`Task`] from the list of a person, by its [`Schedule`] and its conditions, and an [`Area`] is
//!    its place. A [`Round`] is the row of markers of a patrol;
//! 4. [`Idles`] are the animations that people play by themselves. They give the pose of somebody who sits or lies.
//!
//! The system [`Decide`] uses them for everybody whom no player plays. It keeps what they do, where they go and on what
//! they sit in three stores, and writes one wish for each in every tick, which the mover reads like that of a player. What it has to know of
//! the game it asks through [`Around`].

#![forbid(unsafe_code)]

// The game of the tests uses this crate from outside, also in the unit tests.
#[cfg(test)]
extern crate self as nvsim_ai;

mod area;
mod around;
mod decide;
mod doing;
mod ground;
mod grounds;
mod idles;
mod lines;
mod luck;
#[cfg(test)]
#[path = "../tests/made/mod.rs"]
mod made;
mod marks;
mod named;
pub mod numbers;
mod schedule;
mod seat;
mod section;
mod steer;
mod task;
#[cfg(test)]
mod testing;
mod way;

pub use area::{Area, has_arrived};
pub use around::{Around, Mark, Person};
pub use decide::{Decide, Why, WhyNoMark};
pub use doing::{Doing, Now, Route, Stage};
pub use events::AiEvent;
pub use ground::{Joint, Marks, Mesh, Parts, RawTriangle, Side, Triangle};
pub use grounds::{Doorway, Exit, Grounds, On, Piece, Spot};
pub use idles::{Idles, PoseLeftOut};
pub use lines::{heading, turned};
pub use luck::Luck;
pub use marks::Round;
pub use rows::seat::SeatRow;
pub use schedule::Schedule;
pub use seat::{Act, Seat, SeatsSection};
pub use section::{AiSection, Routes, Seats, Tasks};
pub use task::{Choice, Kind, LeftOut, Near, Place, Task, WhyNot, choose};
pub use way::{NoWay, Search, Stop, Way};

/// What the records of the plugins become: one module per file of `src/forms/`.
pub mod forms {
    include!(concat!(env!("OUT_DIR"), "/forms.rs"));
}

/// The state of this domain, one store per file of `src/stores/`.
pub mod stores {
    include!(concat!(env!("OUT_DIR"), "/stores.rs"));
}

/// What readers outside the simulation can subscribe to: one module per file of `src/rows/`.
pub mod rows {
    include!(concat!(env!("OUT_DIR"), "/rows.rs"));
}

/// What happened, one event per file of `src/events/`.
pub mod events {
    include!(concat!(env!("OUT_DIR"), "/events.rs"));
}
