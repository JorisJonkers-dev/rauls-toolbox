// SPDX-License-Identifier: GPL-3.0-only
//! Test helpers shared by the crates of loot: a throwaway game directory with synthetic plugins, an in-memory world
//! for the condition language, the settings of the property tests and the ids of the feature catalogue.

#![forbid(unsafe_code)]
// The helpers are written for tests, and each test file uses some of them. They panic on a failed setup, which is
// what a test wants, so their panics are not documented one by one.
#![allow(
    dead_code,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::new_without_default
)]

mod fixture;
pub mod model;
mod temp;

pub use fixture::{Fixture, build_data, proptest_config};
pub use temp::TempDir;

// The ids of the feature catalogue (`catalogue/`), written by build.rs: tests tag what they prove with
// `covers(&[ids::...])`.
#[allow(missing_docs)] // generated constants: the id is its own documentation
mod tally_generated {
    include!(concat!(env!("OUT_DIR"), "/tally_ids.rs"));
}
pub use tally_generated::*;
