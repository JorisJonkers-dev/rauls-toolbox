// SPDX-License-Identifier: GPL-3.0-only

//! The load order as a list, and the two text files that store it.
//!
//! This crate reads, checks and writes. It does not sort.
//!
//! The README says which claims about the files are documented and which are hypotheses.

#![forbid(unsafe_code)]

mod files;
mod list;
pub mod lockedorder;
pub mod pluginlist;

pub use files::{
    Parsed, PluginsStyle, parse_loadorder_txt, parse_plugins_txt, write_loadorder_txt,
    write_plugins_txt,
};
pub use list::{
    Entry, InvalidName, LoadOrder, PluginName, Problem, is_master_by_extension,
    masters_after_plugins,
};
