// SPDX-License-Identifier: MIT
// Ported-From: loot-rs/loot-rs
//! The header of a plugin file, read from disk: opens the file and hands the reader to `loot_core::plugin_header` (the header as loot reads it, over `nvdata_esm`). An edge
//! file.

use loot_core::plugin_header::{PluginHeader, read_header_from};
use std::fs::File;
use std::io;
use std::path::Path;

/// Read and parse the header of a plugin file, reading only as many bytes as needed.
///
/// # Errors
/// Returns an I/O error for unreadable files; malformed headers become
/// [`io::ErrorKind::InvalidData`] wrapping a [`loot_core::plugin_header::PluginError`].
pub fn read_header(path: &Path) -> io::Result<PluginHeader> {
    let file = File::open(path)?;
    let length = file.metadata()?.len();
    read_header_from(file, length)
}
