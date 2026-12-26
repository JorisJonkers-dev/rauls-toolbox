// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-saves
//! The edge of this crate: the real file system, the real safe point and game check, and the public entry points
//! that bring them to the logic of the other files. Nothing decides here.

use crate::backup::{
    BackupReport, KeptBackup, RestoreReport, backup_on, find_on, kept_on, restore_on,
};
use crate::check::{CheckReport, check_on};
use crate::delete::{DeleteReport, chosen_on, delete_on};
use crate::guard::{Guard, GuardReport, Sums, checksums_on, watch_plan};
use crate::list::{SaveInfo, list_on};
use crate::transfer::{TransferReport, transfer_on};
use crate::{Alone, Env, Error, Location, decide_location, io, shared_saves};
use nvbase_files::{OsFs, SystemLock};
use nvmod_instance::NvmodInstance;
use nvmod_profile::{Settings, Target};
use std::path::{Path, PathBuf};

fn root(instance: &NvmodInstance) -> PathBuf {
    instance.root.join(".nvmod").join("saves-backup")
}

/// The save folder `dir` for this command alone. The lock is a file next to the folder and not in it, so that it is never
/// taken for a save. The system drops it when the program ends.
fn alone(dir: &Path) -> Result<Alone, Error> {
    let real = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let (Some(parent), Some(name)) = (real.parent(), real.file_name()) else {
        return Ok(None);
    };
    std::fs::create_dir_all(parent).map_err(|e| Error::Failed(io(parent, &e)))?;
    let lock = parent.join(format!(".{}.nvmod-lock", name.to_string_lossy()));
    match SystemLock::try_take(&lock).map_err(|e| Error::Failed(io(&lock, &e)))? {
        Some(held) => Ok(Some(held)),
        None => Err(Error::Refused(format!(
            "another program is working with the saves in {}, maybe for another Instance; nothing was changed, wait for \
             it to end and try again",
            dir.display()
        ))),
    }
}

fn with_env<R>(instance_root: &Path, f: impl FnOnce(&Env<'_>) -> R) -> R {
    let running = || nvmod_backup::game_running(instance_root);
    let canonical = |p: &Path| std::fs::canonicalize(p).ok();
    f(&Env {
        fs: &OsFs,
        step: &nvmod_instance::cancel::step_point,
        running: &running,
        canonical: &canonical,
        alone: &alone,
    })
}

/// The save folder of `profile`: its `saves/` with local saves on, else `Saves` in the folder of the game in `My Games` of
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
        instance.config.game,
    )
}

/// The saves of `location`, sorted by name. A save whose header cannot be read is listed as `unreadable`.
///
/// # Errors
/// `Refused` when the folder is there and cannot be read whole.
pub fn list(location: &Location) -> Result<Vec<SaveInfo>, Error> {
    let dir = &location.dir;
    let mut saves = list_on(&OsFs, dir, location.game)?;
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

/// The backups of the saves of `profile`, the newest first. It writes nothing.
///
/// # Errors
/// `Refused` when the folder of the backups is there and cannot be read whole.
pub fn backups(instance: &NvmodInstance, profile: &str) -> Result<Vec<KeptBackup>, Error> {
    kept_on(&OsFs, &root(instance), profile)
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

/// The files that [`delete`] would move for `names`: each save, and its co-save after it. It writes nothing.
///
/// # Errors
/// `Refused` when no save is named, or one of the names is no save of the folder.
pub fn chosen(location: &Location, names: &[String]) -> Result<Vec<String>, Error> {
    with_env(Path::new(""), |env| chosen_on(env, location, names))
}

/// Move the saves `names` of `location`, each with its co-save, to a new folder `.nvmod/trash/saves/<millis>-<pid>`. The
/// retention of the Instance removes it later.
///
/// # Errors
/// `Refused` as [`chosen`], or when the game runs; `Failed` when a move fails (what was moved is put back).
pub fn delete(
    instance: &NvmodInstance,
    location: &Location,
    names: &[String],
) -> Result<DeleteReport, Error> {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let folder = instance
        .root
        .join(".nvmod")
        .join("trash")
        .join("saves")
        .join(format!("{millis:016}-{}", std::process::id()));
    with_env(&instance.root, |env| {
        delete_on(env, &folder, location, names)
    })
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

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{TempDir, write_file};
    use std::cell::RefCell;

    const NOW: i64 = 1_794_657_600;

    /// Two Instances, each with a backup of its own save, and the one folder where both keep their saves.
    fn two_instances() -> (TempDir, Location) {
        let dir = TempDir::new("saves-shared");
        let location = Location {
            dir: dir.path().join("My Games/Saves"),
            local: false,
            game: nvmod_instance::Game::NewVegas,
        };
        for one in ["one", "two"] {
            write_file(&location.dir, "a.fos", one.as_bytes());
            let made = with_env(&dir.path().join(one), |env| {
                backup_on(env, &dir.path().join(one), "P", &location, NOW)
            });
            assert_eq!(made.unwrap().files, 1);
        }
        (dir, location)
    }

    #[test]
    fn a_restore_waits_for_no_other_instance_that_restores_into_the_same_folder() {
        let (dir, location) = two_instances();
        let other = RefCell::new(None);
        let restore = |env: &Env<'_>, one: &str| {
            restore_on(env, &dir.path().join(one), "P", &location, "latest", NOW)
        };
        // The second Instance begins when the first is about to write its first save.
        let meet = |step: &str| {
            if step == "saves-restore" {
                let second = with_env(&dir.path().join("two"), |env| restore(env, "two"));
                other.borrow_mut().get_or_insert(second);
            }
            Ok(())
        };
        let first = with_env(&dir.path().join("one"), |env| {
            let env = Env {
                step: &meet,
                ..*env
            };
            restore(&env, "one")
        });
        assert_eq!(first.unwrap().files, 1);
        let Some(Err(Error::Refused(why))) = other.into_inner() else {
            panic!("the second one is not refused");
        };
        assert!(why.contains("another program") && why.contains("nothing was changed"));
        assert_eq!(std::fs::read(location.dir.join("a.fos")).unwrap(), b"one");
        // The folder is free again, and no trace of the lock is left.
        with_env(&dir.path().join("two"), |env| restore(env, "two")).unwrap();
        assert_eq!(std::fs::read(location.dir.join("a.fos")).unwrap(), b"two");
        let beside = std::fs::read_dir(dir.path().join("My Games")).unwrap();
        assert_eq!(beside.count(), 1);
    }

    #[test]
    fn a_backup_and_a_transfer_leave_a_folder_that_is_in_use_alone() {
        let (dir, location) = two_instances();
        let _held = alone(&location.dir).unwrap();
        let root = dir.path().join("one");
        let made = with_env(&root, |env| backup_on(env, &root, "P", &location, NOW));
        assert!(matches!(made, Err(Error::Refused(_))));
        let empty = Location {
            dir: dir.path().join("other"),
            local: true,
            game: nvmod_instance::Game::NewVegas,
        };
        for (from, to) in [(&location, &empty), (&empty, &location)] {
            write_file(&empty.dir, "b.fos", b"b");
            let done = transfer(("A", from), ("B", to), true);
            let Err(Error::Refused(why)) = done else {
                panic!("not refused");
            };
            assert!(why.contains("another program"), "{why}");
        }
    }
}
