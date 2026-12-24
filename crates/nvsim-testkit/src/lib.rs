// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of the simulation share.
//!
//! [`Plugins`] are generated plugins with made-up records and their record table, which is what a game starts from.

#![forbid(unsafe_code)]

mod plugins;

pub use plugins::{Plugin, Plugins, id, placed, schema};
