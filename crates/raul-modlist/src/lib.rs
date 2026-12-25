// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! Mod lists (ADR-0023): a file of references that names Mods, where to get each one and in what order they go.
//!
//! [`ModList::parse`] reads and checks one; [`bundled`] holds the lists raul carries and [`plan`] says what an Instance has and lacks. This crate links no Component and holds no
//! mod data, so it builds and tests on its own.

#![forbid(unsafe_code)]

#[cfg(test)]
use raul_testkit as _;
#[cfg(test)]
use tempfile as _;

pub mod archives;
mod bundled;
mod error;
mod export;
pub mod fomod;
pub mod groups;
pub mod install;
pub mod installed;
pub mod library;
pub mod masters;
pub mod matcher;
mod model;
pub mod name;
pub mod overrides;
mod parse;
pub mod pattern;
pub mod picks;
pub mod plan;
pub mod profile;
pub mod progress;
pub mod store;
pub mod watch;
pub mod way;

pub use bundled::{BUNDLED_IDS, bundled};
pub use error::Error;
pub use export::{ExportError, ExportOptions, export_modlist};
pub use model::{Game, Group, ListPick, ModEntry, ModList, PluginOrder, SCHEMA, Source, Target};
