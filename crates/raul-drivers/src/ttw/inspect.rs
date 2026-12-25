// SPDX-License-Identifier: GPL-3.0-only
//! What a package says about itself, asked with the media work that this program installs with.

use std::path::Path;

use ttwright_api::InstallError;
use ttwright_api::app::LocationBindings;
use ttwright_api::package::Inspected;

/// What the package at `path` says about itself: a `.mpi` file, of which only the manifest is unpacked, or the folder
/// that one was unpacked into. `locations` are the folders and archives that it asks for by name, each as `NAME=PATH`.
///
/// # Errors
/// The code and the words of `ttwright`.
pub fn inspect(path: &Path, locations: &[String]) -> Result<Inspected, InstallError> {
    let bindings = LocationBindings::parse(locations)?;
    ttwright_api::package::inspect(path, &bindings, &ttwright_media::Media)
        .map_err(|error| ttwright_api::classify(&error))
}
