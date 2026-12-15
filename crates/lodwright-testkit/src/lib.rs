// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-testkit
//! Synthetic fixture builders: the only test data this repository allows.
//!
//! Everything is built in memory by code. No game file, no extract of one and no committed binary is ever used
//! (`docs/TESTING.md`, enforced by the data guard). The layouts are stand-ins for the real formats and are only
//! as accurate as their rows in `provenance/sources.toml`; each builder has a reader (or decoder) written here
//! so that round trips can be tested before the real readers exist.

#![forbid(unsafe_code)]

pub mod dds;
pub mod land;
pub mod plugin;
pub mod probe_nif;
pub mod world;

// The generators below moved to `nvdata-testkit` with the readers that use them; they stay reachable here under their
// old paths.
pub use nvdata_testkit::lod_bsa as bsa;
pub use nvdata_testkit::{golden, image, nif, rng};

// The feature catalogue's ids (catalogue/lodwright, docs/testing.md "Feature catalogue"): a test says which items it
// proves with `covers(&[ids::area::group::ITEM])`; an id the catalogue does not have does not compile.
#[allow(missing_docs)] // generated constants: the id is its own documentation
mod tally_generated {
    include!(concat!(env!("OUT_DIR"), "/tally_ids.rs"));
}
pub use tally_generated::{Id, covers, ids};
