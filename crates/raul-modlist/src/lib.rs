// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! Mod lists (ADR-0023): a file of references that names Mods, where to get each one and in what order they go.
//!
//! [`ModList::parse`] reads and checks one; [`bundled`] holds the lists raul carries and [`plan`] says what an Instance has and lacks. A list
//! can build on others: [`layer`] is what its file says, and [`stack`] makes the whole list. This crate links no Component and holds no
//! mod data, so it builds and tests on its own.

#![forbid(unsafe_code)]

#[cfg(test)]
use raul_testkit as _;
#[cfg(test)]
use tempfile as _;

pub mod archives;
mod bundled;
pub mod difference;
mod error;
mod export;
pub mod fomod;
pub mod graphics;
pub mod groups;
pub mod install;
pub mod installed;
pub mod layer;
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
pub mod stack;
pub mod store;
pub mod watch;
pub mod way;

pub use bundled::{BUNDLED_IDS, bundled, bundled_layer};
pub use error::Error;
pub use export::{ExportError, ExportOptions, Meta, ProfileFiles, export_modlist, export_profile};
pub use model::{Game, Group, ListPick, ModEntry, ModList, PluginOrder, SCHEMA, Source, Target};
