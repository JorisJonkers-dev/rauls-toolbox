// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of the engine share.
//!
//! A [`MadeUpWorld`] is a plugin and an archive with some [`places`], which code makes. A [`person`] has bones and a body that
//! they move, and so has a [`hound`]. A [`ScriptedPlayer`] is somebody who walks there by a list. A [`DigestBackend`] takes
//! what is drawn and hashes it.
//!
//! No program of the engine links this crate: only tests and examples do.

#![forbid(unsafe_code)]

mod digest;
pub mod hound;
mod models;
pub mod person;
pub mod places;
mod player;
pub mod things;
mod world;

pub use digest::{DigestBackend, Digests, made_up_sky};
pub use places::village::solid_model;
pub use player::ScriptedPlayer;
pub use world::MadeUpWorld;
