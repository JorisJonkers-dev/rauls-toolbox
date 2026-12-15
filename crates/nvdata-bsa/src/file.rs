// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-bsa
//! Reading an archive from a file on disk.

use crate::{BsaError, Directory, read_directory};
use std::path::Path;

/// Read the directory of the archive at `path`.
///
/// # Errors
/// See [`read_directory`]; [`BsaError::Io`] when the file cannot be opened.
pub fn read_file(path: &Path) -> Result<Directory, BsaError> {
    let file = std::fs::File::open(path).map_err(|e| BsaError::Io(e.to_string()))?;
    let length = file
        .metadata()
        .map_err(|e| BsaError::Io(e.to_string()))?
        .len();
    read_directory(&mut std::io::BufReader::new(file), length)
}
