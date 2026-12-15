// SPDX-License-Identifier: GPL-3.0-or-later
// Ported-From: loot-rs/loot-rs
//! The records of a plugin file, read from disk: opens the file and hands the reader to `nvdata_esm::loot_records`. An edge
//! file.

use loot_core::parallel::SharedBudget;
use nvdata_esm::loot_records::{
    NameIds, OwnerIds, PluginRecords, RecordsError, read_records_from, read_records_shared,
};
use std::fs::File;
use std::path::Path;

/// Read the record ids of the plugin at `path` whose header lists `masters`.
///
/// `budget` is the number of records that may still be kept for all plugins together; it is reduced by what this
/// plugin holds.
///
/// # Errors
/// [`RecordsError`] for an unreadable or malformed file, or when a limit is passed.
pub fn read_records(
    path: &Path,
    own_name: &str,
    masters: &[String],
    names: &mut NameIds,
    budget: &mut usize,
) -> Result<PluginRecords, RecordsError> {
    let file = File::open(path).map_err(RecordsError::Io)?;
    let length = file.metadata().map_err(RecordsError::Io)?.len();
    read_records_from(file, length, own_name, masters, names, budget)
}

/// Read the record ids of the plugin at `path`, taking what it keeps from `budget` (shared by every plugin of the
/// load order). On an error nothing stays taken.
///
/// # Errors
/// [`RecordsError`] for an unreadable or malformed file, or when a limit is passed.
pub fn read_records_at(
    path: &Path,
    ids: &OwnerIds,
    budget: &SharedBudget,
) -> Result<PluginRecords, RecordsError> {
    let file = File::open(path).map_err(RecordsError::Io)?;
    let length = file.metadata().map_err(RecordsError::Io)?.len();
    read_records_shared(file, length, ids, budget)
}
