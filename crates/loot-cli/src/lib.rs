// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! The program `loot-rs`: the command line (`check`, `sort`, `contracts`) and the plain-text and JSON output of
//! a report. `main` only forwards to [`cli::main_with`].
//!
//! * [`cli`]: argument parsing and the commands.
//! * [`render`]: plain-text and JSON output of a report or a sort result.
#![forbid(unsafe_code)]

pub mod cli;
pub mod render;
