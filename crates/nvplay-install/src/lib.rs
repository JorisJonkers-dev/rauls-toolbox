// SPDX-License-Identifier: GPL-3.0-only

//! Finding and verifying installs of the game.
//!
//! This crate reads. It never writes into an install.

#![forbid(unsafe_code)]

mod discover;
mod find;
mod locate;
mod manifest;
mod places;

pub use discover::{discover, in_prefix};
pub use find::{FindOutput, FindRequest, FoundInstall, find_installs};
pub use locate::{
    FolderLocator, Game, Install, InstallLocator, StoreKind, data_folder_of, executable_of,
    inspect_folder, missing_dlc,
};
pub use manifest::{Manifest, ManifestEntry, RefusedReason, Verification, file_digest, verify};
pub use places::{
    Candidate, Places, Platform, candidates_in_prefix, parse_epic_location, parse_library_folders,
};
