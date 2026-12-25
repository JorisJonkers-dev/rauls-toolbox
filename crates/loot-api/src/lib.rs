// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Read-only evaluation of LOOT masterlist rules over a Fallout: New Vegas load order, for a mod manager.
//!
//! * [`api`]: the library API (sort or check a load order, messages, cleaning data, copyable errors). Start here.
//! * [`env`]: [`env::FsEnv`], the load order and the `Data` directory on disk that conditions are evaluated against.
//! * [`on_files`]: a masterlist, a userlist and a `plugins.txt` read from files, for a caller without an Instance.
//! * [`contracts`]: the names and versions of the JSON documents.
//! * [`plugin`], [`records`], [`archives`], [`exe_version`]: reading plugin headers, records, BSA archives and
//!   executables from files, over the readers of `loot-core`.
//!
//! The rules themselves are in `loot-core`; the program is `loot-cli`.
#![forbid(unsafe_code)]

pub mod api;
#[cfg(feature = "serde")]
mod api_serde;
pub mod archives;
pub mod contracts;
pub mod env;
pub mod exe_version;
mod files;
mod load;
pub mod on_files;
pub mod plugin;
pub mod records;

#[cfg(test)]
mod check_tests;
#[cfg(test)]
mod validate_tests;
