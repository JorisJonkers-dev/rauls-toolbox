// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
mod archive;
mod install;
mod runtime;
mod stats;

pub use runtime::system_memory;

// The media adapter opens the archives of the games: with the checks, not with `ba2` itself.
pub use nvdata_bsa::installer_archive;

pub use archive::*;
pub use install::*;
pub use runtime::*;
pub use stats::*;
