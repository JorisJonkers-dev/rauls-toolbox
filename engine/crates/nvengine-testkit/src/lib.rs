// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of the engine share.
//!
//! A [`MadeUpWorld`] is a plugin and an archive with some [`places`], which code makes. A [`DigestBackend`] takes what
//! is drawn and hashes it.
//!
//! No program of the engine links this crate: only tests and examples do.

#![forbid(unsafe_code)]

mod digest;
mod models;
pub mod places;
pub mod things;
mod world;

pub use digest::{DigestBackend, Digests, made_up_sky};
pub use world::MadeUpWorld;
