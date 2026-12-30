// SPDX-License-Identifier: GPL-3.0-only

//! Tamarisk Junction: a made-up town in the desert, in the style of the 1950s and long left to the weather, that code
//! builds from kits of pieces. `docs/design/demo-town.md` is its plan.
//!
//! - [`kit`] has the words that a kit is written in;
//! - [`kits`] has the kits, one folder each, which the build finds;
//! - [`map`] says where the streets, the lots and the poles are;
//! - [`write`] holds what the kits put there.
//!
//! All distances are in metres: X to the east, Y up, Z to the south, and the junction is at 0, 0.

#![forbid(unsafe_code)]

mod form;
pub mod kit;
mod letters;
pub mod map;
mod tools;
pub mod write;

/// The kits. Each is a folder below `src/kits/` with `pub fn kit() -> &'static dyn Kit` in its `mod.rs`.
pub mod kits {
    include!(concat!(env!("OUT_DIR"), "/kits.rs"));
}
