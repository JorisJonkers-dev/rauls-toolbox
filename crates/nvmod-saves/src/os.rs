// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-saves
//! The edge of this crate: the real file system, the real safe point and game check, and the public entry points
//! that bring them to the logic of the other files. Nothing decides here.

use crate::backup::{BackupReport, RestoreReport, backup_on, find_on, restore_on};
use crate::check::{CheckReport, check_on};
use crate::guard::{Guard, GuardReport, Sums, checksums_on, watch_plan};
use crate::list::{SaveInfo, list_on};
use crate::transfer::{TransferReport, transfer_on};
use crate::{Env, Error, Location, decide_location, shared_saves};
use nvbase_files::OsFs;
use nvmod_instance::NvmodInstance;
use nvmod_profile::{Settings, Target};
use std::path::{Path, PathBuf};

fn root(instance: &NvmodInstance) -> PathBuf {
    instance.root.join(".nvmod").join("saves-backup")
}

fn with_env<R>(instance_root: &Path, f: impl FnOnce(&Env<'_>) -> R) -> R {
    let running = || nvmod_backup::game_running(instance_root);
    let canonical = |p: &Path| std::fs::canonicalize(p).ok();
    f(&Env {
        fs: &OsFs,
        step: &nvmod_instance::cancel::step_point,
        running: &running,
        canonical: &canonical,
    })
}

/// The save folder of `profile`: its `saves/` with local saves on, else `Saves` under `My Games/FalloutNV` of
/// `target`.
///
/// # Errors
/// `Refused` when the profile does not exist, its `settings.ini` cannot be read, or it uses the shared folder and no
/// prefix was found.
pub fn locate(
    instance: &NvmodInstance,
    profile: &str,
    target: Option<&Target>,
) -> Result<Location, Error> {
    let dir = instance.profile_dir(profile);
    let exists = dir.is_dir();
    let local = exists && Settings::read(&dir).map_err(Error::Refused)?.local_saves;
    decide_location(
        profile,
        &dir,
        exists,
        local,
        target.map(|t| t.my_games.as_path()),
    )
}

/// The saves in `dir`, sorted by name. A save whose header cannot be read is listed as `unreadable`.
///
/// # Errors
/// `Refused` when the folder is there and cannot be read whole.
pub fn list(dir: &Path) -> Result<Vec<SaveInfo>, Error> {
    let mut saves = list_on(&OsFs, dir)?;
    for save in &mut saves {
        save.modified = std::fs::metadata(dir.join(&save.name))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|d| i64::try_from(d.as_secs()).ok());
    }
    Ok(saves)
}

/// Check every save of `location` against the active plugins of `profile`.
///
/// # Errors
/// `Refused` when the profile has no `plugins.txt`.
pub fn check(
    instance: &NvmodInstance,
    profile: &str,
    location: &Location,
) -> Result<CheckReport, Error> {
    check_on(&OsFs, profile, &instance.profile_dir(profile), location)
}

/// Copy the save folder of `location` into a new backup.
///
/// # Errors
/// `Refused` when the save folder is not there; `Failed` when a copy fails (the partial backup is removed).
pub fn backup(
    instance: &NvmodInstance,
    profile: &str,
    location: &Location,
    now: i64,
) -> Result<BackupReport, Error> {
    with_env(&instance.root, |env| {
        backup_on(env, &root(instance), profile, location, now)
    })
}

/// The id of the backup that [`restore`] puts back for `id` (or `latest`). It writes nothing.
///
/// # Errors
/// `Refused` for an unknown id or another profile's backup; `Corrupt` for a backup whose manifest cannot be read.
pub fn find_backup(instance: &NvmodInstance, profile: &str, id: &str) -> Result<String, Error> {
    find_on(&OsFs, &root(instance), profile, id).map(|(id, _, _)| id)
}

/// Put the backup `id` (or `latest`) back into the save folder of `location`.
///
/// # Errors
/// `Refused` for an unknown id, another profile's backup or a running game; `Corrupt` for a damaged backup;
/// `Failed` when a write fails.
pub fn restore(
    instance: &NvmodInstance,
    profile: &str,
    location: &Location,
    id: &str,
    now: i64,
) -> Result<RestoreReport, Error> {
    with_env(&instance.root, |env| {
        restore_on(env, &root(instance), profile, location, id, now)
    })
}

/// Copy the saves of `from` into the save folder of `to`.
///
/// # Errors
/// `Refused` when the folders are the same, there is nothing to copy, a co-save is missing (without `force`) or
/// a different file is in the way; `Failed` when a copy fails.
pub fn transfer(
    from: (&str, &Location),
    to: (&str, &Location),
    force: bool,
) -> Result<TransferReport, Error> {
    with_env(Path::new(""), |env| transfer_on(env, from, to, force))
}

/// The size and SHA-256 of every regular file directly in `dir` (links and folders are skipped).
///
/// # Errors
/// `Refused` when the folder, or a file in it, cannot be read.
pub fn checksums(dir: &Path) -> Result<Sums, Error> {
    checksums_on(&OsFs, dir)
}

impl Guard {
    /// Take the checksums for a run of `profile`: the folder it saves to, the shared `Saves` folder when it
    /// saves locally, and the `saves/` of every other profile.
    ///
    /// # Errors
    /// The Profiles, a save folder or the settings of `profile` cannot be read.
    pub fn before(
        instance: &NvmodInstance,
        profile: &str,
        target: Option<&Target>,
    ) -> Result<Guard, Error> {
        let dir = instance.profile_dir(profile);
        Settings::read(&dir).map_err(Error::Refused)?;
        let active = locate(instance, profile, target).ok();
        let profiles: Vec<(String, PathBuf)> = instance
            .profile_names()
            .map_err(|e| Error::Refused(e.to_string()))?
            .into_iter()
            .map(|name| {
                let dir = instance.profile_dir(&name);
                (name, dir)
            })
            .collect();
        let watches = watch_plan(
            active.as_ref().map(|a| (a.dir.as_path(), a.local)),
            target.map(shared_saves),
            profile,
            &profiles,
        );
        Guard::take(&OsFs, profile, watches)
    }

    /// Compare with the folders as they are now.
    ///
    /// # Errors
    /// A save folder cannot be read.
    pub fn after(&self) -> Result<GuardReport, Error> {
        self.compare(&OsFs)
    }
}
