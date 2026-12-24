// SPDX-License-Identifier: GPL-3.0-only
//! What a package says about itself, asked with the media work that this program installs with.

use std::path::Path;

use ttwright_api::InstallError;
use ttwright_api::package::Inspected;

/// What the package at `path` says about itself: a `.mpi` file, of which only the manifest is unpacked, or the folder
/// that one was unpacked into.
///
/// # Errors
/// The code and the words of `ttwright`.
pub fn inspect(path: &Path) -> Result<Inspected, InstallError> {
    ttwright_api::package::inspect(path, &ttwright_media::Media)
        .map_err(|error| ttwright_api::classify(&error))
}
