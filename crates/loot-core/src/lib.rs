// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! The rules of loot: read-only evaluation of LOOT masterlist rules over a Fallout: New Vegas load order, over bytes
//! and parsed values. Nothing here opens a file, starts a process or reads the environment or the clock; the files
//! are read by `loot-api`, which hands readers and values to this crate. The readers of the plugin header and
//! records, of the BSA archives of a plugin and of the version of an executable are in the data crates
//! (`nvdata_esm::read_header`, `nvdata_esm::loot_records`, `nvdata_bsa::sorter_index`,
//! `nvdata_pe` (`version_block`)).
//!
//! * [`metadata`]: masterlist YAML reader for the subset that matters for New Vegas.
//! * [`condition`]: parser and evaluator for LOOT condition strings.
//! * [`env`]: the load order a condition is evaluated against, and [`env::LoadOrderEnv`], the seam to the files.
//! * [`version`]: a plugin's version from its description, and LOOT's comparison of versions.
//! * [`check`]: applies the metadata to a load order and produces a [`check::Report`].
//! * [`validate`]: the rules for one plugin: messages, tags, cleaning data and masters.
//! * [`sort`]: the order of the plugins, from groups, rules and overlaps.
//! * [`explain`]: why a plugin moved.
//! * [`overlap`]: sorted lists of ids and which plugins share one.
//! * [`parallel`]: work spread over threads, with results in input order.
//! * [`plugin_header`]: the header of a plugin as loot reads it, over what `nvdata_esm` reads.
//! * [`sha1`]: the git blob id of a text.
#![forbid(unsafe_code)]

pub mod check;
pub mod condition;
pub mod env;
pub mod explain;
pub mod metadata;
pub mod overlap;
pub mod parallel;
pub mod plugin_header;
pub mod sha1;
pub mod sort;
pub mod validate;
pub mod version;
