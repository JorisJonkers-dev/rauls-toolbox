// SPDX-License-Identifier: GPL-3.0-or-later
// Ported-From: loot-rs/loot-rs
//! The BSA archives of a plugin, found and read on disk: lists directories, opens archives and hands the readers to
//! `nvdata_bsa::sorter_index`. An edge file.

use loot_core::parallel::{Holder, SharedBudget};
use nvdata_bsa::sorter_index::{
    ArchiveError, ArchiveIndex, PathIds, PluginAssets, read_archive_holder,
};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

/// The BSA files directly in each of `dirs`, listed once, so that finding the archives of each plugin of a load
/// order does not list a directory per plugin (a directory that cannot be listed has none).
#[must_use]
pub fn archive_index(dirs: &[&Path]) -> ArchiveIndex {
    let listings = dirs
        .iter()
        .map(|dir| {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return Vec::new();
            };
            entries
                .filter_map(Result::ok)
                .filter(|entry| {
                    entry
                        .file_type()
                        .is_ok_and(|kind| kind.is_file() || kind.is_symlink())
                })
                .map(|entry| {
                    (
                        entry.file_name().to_string_lossy().into_owned(),
                        entry.path(),
                    )
                })
                .collect()
        })
        .collect();
    ArchiveIndex::from_listings(listings)
}

/// The archives `plugin_name` loads: BSA files directly in `data_dir` whose names begin with the plugin's name
/// without its extension, compared without regard to case. (A plugin `A.esp` therefore also loads `AB.bsa`, as in
/// libloot.) Sorted by name.
#[must_use]
pub fn associated_archives(data_dir: &Path, plugin_name: &str) -> Vec<PathBuf> {
    archive_index(&[data_dir]).archives_of(plugin_name)
}

/// The files of the archive at `path`, as keys of `ids`, appended to `keys` (not sorted, may repeat).
///
/// # Errors
/// [`ArchiveError`] for an unreadable or unsupported archive, or one over a limit. Nothing is appended then.
pub fn read_archive(
    path: &Path,
    ids: &PathIds,
    keys: &mut Vec<u64>,
    budget: &mut usize,
) -> Result<(), ArchiveError> {
    let shared = SharedBudget::new(budget.saturating_sub(keys.len()), 1);
    let mut holder = shared.holder();
    read_archive_at(path, ids, keys, &mut holder)
}

/// Read the archive at `path` into `keys` (not sorted, may repeat), taking each file from `holder`.
///
/// # Errors
/// As [`read_archive`]; on an error nothing is appended.
pub fn read_archive_with(
    path: &Path,
    ids: &PathIds,
    keys: &mut Vec<u64>,
    holder: &mut Holder,
) -> Result<(), ArchiveError> {
    read_archive_at(path, ids, keys, holder)
}

fn read_archive_at(
    path: &Path,
    ids: &PathIds,
    keys: &mut Vec<u64>,
    holder: &mut Holder,
) -> Result<(), ArchiveError> {
    let file = File::open(path).map_err(ArchiveError::Io)?;
    let length = file.metadata().map_err(ArchiveError::Io)?.len();
    read_archive_holder(BufReader::new(file), length, ids, keys, holder)
}

/// Read every archive in `archives` for one plugin. An archive that cannot be read is skipped and described in
/// `skipped`, as libloot logs it and goes on.
///
/// # Errors
/// [`ArchiveError::TooMuch`] when the files pass what is left of `budget`.
pub fn read_plugin_assets(
    archives: &[PathBuf],
    ids: &PathIds,
    budget: &mut usize,
    skipped: &mut Vec<(PathBuf, ArchiveError)>,
) -> Result<PluginAssets, ArchiveError> {
    let shared = SharedBudget::new(*budget, 1);
    let assets = read_plugin_assets_shared(archives, ids, &shared, skipped)?;
    *budget = budget.saturating_sub(assets.keys.len());
    Ok(assets)
}

/// [`read_plugin_assets`] with a budget shared by every plugin of the load order (and the threads that read them):
/// the plugin keeps as many files of it as it has distinct files.
///
/// # Errors
/// [`ArchiveError::TooMuch`] when the files pass what is left of `budget`.
pub fn read_plugin_assets_shared(
    archives: &[PathBuf],
    ids: &PathIds,
    budget: &SharedBudget,
    skipped: &mut Vec<(PathBuf, ArchiveError)>,
) -> Result<PluginAssets, ArchiveError> {
    let mut holder = budget.holder();
    let mut keys = Vec::new();
    for path in archives {
        match read_archive_at(path, ids, &mut keys, &mut holder) {
            Ok(()) => {}
            Err(ArchiveError::TooMuch) => return Err(ArchiveError::TooMuch),
            Err(error) => skipped.push((path.clone(), error)),
        }
    }
    keys.sort_unstable();
    keys.dedup();
    holder.keep(keys.len());
    Ok(PluginAssets { keys })
}
