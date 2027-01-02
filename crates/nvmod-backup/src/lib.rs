// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-backup
//! Snapshots of a profile's text lists and INI files, under `<instance>/.nvmod/backups/<profile>/<UTC time>/`.
//!
//! A snapshot is a folder of real copies (never links) plus `manifest.json` with the size and SHA-256 of every
//! file. `create` writes one, `list` shows them (and the timestamped backups MO2 itself left in a profile), `prune`
//! keeps the newest few and one per day for a while, and `restore` puts one back: the snapshot is verified first,
//! the current state is snapshotted, and a step that fails puts the current state back. Every function takes the
//! time as an argument, so tests run on a fake clock.
#![forbid(unsafe_code)]

pub mod clock;
mod files;
mod pins;
mod restore;
mod retention;
#[cfg(test)]
mod scratch;

use nvbase_files::{Atomic, FileSystem, OsFs};
use nvmod_instance::NvmodInstance;
pub(crate) use nvmod_instance::restore_note::snapshots_dir as backups_dir;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub use files::{InUse, game_running, in_use, in_use_with, tracked};
pub use pins::{PINS_FILE, PINS_SCHEMA, pin, pinned, remove, unpin};
pub use restore::{RestoreReport, restore};
pub use retention::{PruneReport, prune, select_keep};

/// The schema version of `manifest.json`.
pub const MANIFEST_SCHEMA: u32 = 1;
/// The file name of a snapshot's manifest.
pub const MANIFEST: &str = "manifest.json";

/// Why a backup command did not do its work.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Refused before anything was changed (exit code 2).
    Refused(String),
    /// A snapshot does not match its manifest (exit code 3); nothing was changed.
    Corrupt(String),
    /// A step failed and the profile was put back (exit code 4).
    Failed(String),
}

/// How long snapshots are kept and how often an automatic one is taken. Read from `.nvmod/backups.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// An automatic snapshot is taken before a writing command when the newest one is at least this old.
    pub interval_secs: u64,
    /// `prune` keeps this many of the newest snapshots.
    pub keep_newest: usize,
    /// `prune` also keeps the newest snapshot of each of the last this many UTC days.
    pub daily_days: u32,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            interval_secs: 3600,
            keep_newest: 10,
            daily_days: 14,
        }
    }
}

/// The configuration of the Instance; the defaults when there is no file.
///
/// # Errors
/// `Refused` when the file is there and cannot be read: the player asked for other numbers than the defaults, and a
/// `prune` with the defaults could remove what they wanted to keep.
pub fn load_config(instance: &NvmodInstance) -> Result<Config, Error> {
    let path = instance.root.join(".nvmod").join("backups.json");
    let read = match fs::read(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => Err(e.to_string()),
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
    };
    read.map_err(|why| {
        Error::Refused(format!(
            "{}: {why}; so it is not known which backups to keep, and nothing was removed. Repair the file, or delete it to use the defaults",
            path.display()
        ))
    })
}

/// One file of a snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    /// The path relative to the profile folder, with `/`.
    pub path: String,
    /// Size in bytes.
    pub size: u64,
    /// SHA-256, lowercase hex.
    pub sha256: String,
}

/// `manifest.json` of a snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// [`MANIFEST_SCHEMA`].
    pub schema_version: u32,
    /// The snapshot id: the folder name.
    pub id: String,
    /// The profile.
    pub profile: String,
    /// Creation time, `YYYYMMDDTHHMMSSZ`.
    pub created: String,
    /// Creation time, Unix seconds.
    pub created_unix: i64,
    /// Whether `saves/` was copied.
    pub with_saves: bool,
    /// The files, sorted by path.
    pub files: Vec<FileEntry>,
}

/// A snapshot as `list` shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Snapshot {
    /// The id to give `restore`: a timestamp, or `mo2-<stamp>` for MO2's own backups.
    pub id: String,
    /// `nvmod` or `mo2`.
    pub source: &'static str,
    /// Creation time, Unix seconds.
    pub created_unix: i64,
    /// Creation time, `YYYYMMDDTHHMMSSZ`.
    pub created: String,
    /// Number of files.
    pub files: usize,
    /// Total size in bytes.
    pub bytes: u64,
    /// Whether `saves/` was copied.
    pub with_saves: bool,
    /// Set when the manifest cannot be read.
    pub problem: Option<String>,
    /// Pinned: `prune` keeps it (a saved version or a known-stable setup depends on it).
    pub pinned: bool,
}

pub(crate) fn io(path: &Path, e: &std::io::Error) -> String {
    format!("{}: {e}", path.display())
}

/// Read and check the shape of `manifest.json` in the snapshot folder `dir`.
pub(crate) fn read_manifest(dir: &Path) -> Result<Manifest, Error> {
    let path = dir.join(MANIFEST);
    let text = fs::read_to_string(&path).map_err(|e| {
        Error::Corrupt(format!(
            "the backup has no readable manifest ({})",
            io(&path, &e)
        ))
    })?;
    let manifest: Manifest = serde_json::from_str(&text)
        .map_err(|e| Error::Corrupt(format!("{}: {e}", path.display())))?;
    if manifest.schema_version != MANIFEST_SCHEMA {
        return Err(Error::Refused(format!(
            "{} is schema {}, this nvmod reads {MANIFEST_SCHEMA}",
            path.display(),
            manifest.schema_version
        )));
    }
    Ok(manifest)
}

/// Take a snapshot of `profile` at the time `now`.
///
/// # Errors
/// `Refused` for a missing profile, a file that is not a regular file or is too large, or a folder of the profile
/// that cannot be read; `Failed` when a copy fails (nothing is left behind).
pub fn create(
    instance: &NvmodInstance,
    profile: &str,
    now: i64,
    with_saves: bool,
) -> Result<Manifest, Error> {
    let profile_dir = instance.profile_dir(profile);
    if !profile_dir.is_dir() {
        return Err(Error::Refused(format!(
            "the Instance has no profile `{profile}`"
        )));
    }
    let wanted = files::collect(&OsFs, &profile_dir, with_saves).map_err(Error::Refused)?;
    let parent = backups_dir(instance, profile);
    fs::create_dir_all(&parent).map_err(|e| Error::Failed(io(&parent, &e)))?;
    let base = clock::format_utc(now);
    let mut id = base.clone();
    let mut n = 1;
    while parent.join(&id).exists() {
        n += 1;
        id = format!("{base}-{n:02}");
    }
    let partial = parent.join(format!(".{id}.partial"));
    let _ = fs::remove_dir_all(&partial);
    let built = (|| -> Result<Manifest, String> {
        fs::create_dir_all(&partial).map_err(|e| io(&partial, &e))?;
        let mut entries = Vec::new();
        let mut folders = BTreeSet::new();
        for (relative, source) in &wanted {
            nvmod_instance::cancel::step_point("backup-create")?;
            let target = partial.join(relative);
            if let Some(dir) = target.parent() {
                fs::create_dir_all(dir).map_err(|e| io(dir, &e))?;
                folders.insert(dir.to_path_buf());
            }
            let (size, sha256) = files::copy_hashed(source, &target)?;
            entries.push(FileEntry {
                path: relative.clone(),
                size,
                sha256,
            });
        }
        let manifest = Manifest {
            schema_version: MANIFEST_SCHEMA,
            id: id.clone(),
            profile: profile.to_owned(),
            created: clock::format_utc(now),
            created_unix: now,
            with_saves,
            files: entries,
        };
        let text = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
        for folder in &folders {
            OsFs.sync_dir(folder).map_err(|e| io(folder, &e))?;
        }
        publish(&OsFs, &partial, &parent.join(&id), text.as_bytes())?;
        Ok(manifest)
    })();
    built.map_err(|why| {
        let _ = fs::remove_dir_all(&partial);
        Error::Failed(why)
    })
}

/// Finishes the snapshot in the folder `partial`, whose files are on the disk: writes the manifest, then gives the folder
/// its name `named`. Each step is on the disk before the next one, so a power cut never leaves a snapshot with an empty
/// manifest.
fn publish(
    fs: &dyn FileSystem,
    partial: &Path,
    named: &Path,
    manifest: &[u8],
) -> Result<(), String> {
    Atomic::new()
        .sync_dir()
        .write(fs, &partial.join(MANIFEST), manifest)
        .map_err(|e| e.to_string())?;
    fs.rename(partial, named).map_err(|e| io(partial, &e))?;
    let above = named.parent().unwrap_or(named);
    fs.sync_dir(above).map_err(|e| io(above, &e))
}

/// Check every file of the snapshot `id` against its manifest.
///
/// # Errors
/// `Corrupt` when the manifest cannot be read, a file is missing or a size or hash differs, or a path would
/// leave the snapshot.
pub fn verify(instance: &NvmodInstance, profile: &str, id: &str) -> Result<Manifest, Error> {
    let dir = backups_dir(instance, profile).join(id);
    let manifest = read_manifest(&dir)?;
    for entry in &manifest.files {
        if files::unsafe_path(&entry.path) {
            return Err(Error::Corrupt(format!(
                "the manifest names `{}`, which leaves the backup",
                entry.path
            )));
        }
        let path = dir.join(&entry.path);
        let (size, hash) =
            files::hash(&path).map_err(|why| Error::Corrupt(format!("{}: {why}", entry.path)))?;
        if size != entry.size || hash != entry.sha256 {
            return Err(Error::Corrupt(format!(
                "`{}` differs from the manifest (the backup is damaged)",
                entry.path
            )));
        }
    }
    Ok(manifest)
}

/// The snapshots of `profile`, newest first: nvmod's own, then the timestamped backups MO2 left in the profile
/// folder (`<list>.txt.<yyyy_MM_dd_hh_mm_ss>`, read as UTC).
#[must_use]
pub fn list(instance: &NvmodInstance, profile: &str) -> Vec<Snapshot> {
    let pins = pinned(instance, profile);
    let mut out = Vec::new();
    for entry in fs::read_dir(backups_dir(instance, profile))
        .into_iter()
        .flatten()
        .flatten()
    {
        let id = entry.file_name().to_string_lossy().into_owned();
        if id.starts_with('.') || !entry.path().is_dir() {
            continue;
        }
        let guess = clock::parse_utc(&id).unwrap_or(0);
        let is_pinned = pins.contains(&id);
        out.push(match read_manifest(&entry.path()) {
            Ok(m) => Snapshot {
                id,
                source: "nvmod",
                created_unix: m.created_unix,
                created: m.created.clone(),
                files: m.files.len(),
                bytes: m.files.iter().map(|f| f.size).sum(),
                with_saves: m.with_saves,
                problem: None,
                pinned: is_pinned,
            },
            Err(Error::Corrupt(why) | Error::Refused(why) | Error::Failed(why)) => Snapshot {
                created: clock::format_utc(guess),
                id,
                source: "nvmod",
                created_unix: guess,
                files: 0,
                bytes: 0,
                with_saves: false,
                problem: Some(why),
                pinned: is_pinned,
            },
        });
    }
    out.extend(files::mo2_backups(&instance.profile_dir(profile)));
    out.sort_by(|a, b| {
        b.created_unix
            .cmp(&a.created_unix)
            .then_with(|| b.id.cmp(&a.id))
    });
    out
}

/// Take an automatic snapshot before a writing command: one when the newest of nvmod's own is at least
/// `config.interval_secs` old, or there is none. `Ok(None)` when the newest is recent enough.
///
/// # Errors
/// As [`create`]; `Refused` also when a restore did not finish ([`nvmod_instance::restore_note`]), because the lists are then no state
/// that anyone wants back.
pub fn auto(
    instance: &NvmodInstance,
    profile: &str,
    now: i64,
    config: &Config,
) -> Result<Option<Manifest>, Error> {
    if due(instance, profile, now, config)? {
        create(instance, profile, now, false).map(Some)
    } else {
        Ok(None)
    }
}

/// Whether [`auto`] would take a snapshot at `now`: the newest of nvmod's own is at least `config.interval_secs` old, or
/// there is none.
///
/// # Errors
/// `Refused` when a restore did not finish ([`nvmod_instance::restore_note`]).
pub fn due(
    instance: &NvmodInstance,
    profile: &str,
    now: i64,
    config: &Config,
) -> Result<bool, Error> {
    nvmod_instance::restore_note::check_finished(instance, profile).map_err(Error::Refused)?;
    let newest = list(instance, profile)
        .into_iter()
        .find(|s| s.source == "nvmod" && s.problem.is_none())
        .map(|s| s.created_unix);
    Ok(newest.is_none_or(|t| {
        now.saturating_sub(t) >= i64::try_from(config.interval_secs).unwrap_or(i64::MAX)
    }))
}

/// Whether the tracked files of the profile are the ones that `snapshot` holds. False when one cannot be read.
#[must_use]
pub fn is_as_now(instance: &NvmodInstance, snapshot: &Manifest) -> bool {
    let folder = instance.profile_dir(&snapshot.profile);
    let Ok(now) = files::collect(&OsFs, &folder, snapshot.with_saves) else {
        return false;
    };
    now.len() == snapshot.files.len()
        && now.iter().all(|(path, source)| {
            files::hash(source).is_ok_and(|(size, sha256)| {
                snapshot
                    .files
                    .iter()
                    .any(|held| held.path == *path && held.size == size && held.sha256 == sha256)
            })
        })
}

/// Which of the folders a snapshot lives in existed before an automatic snapshot was taken.
#[derive(Debug, Clone, Copy)]
pub struct Presence {
    nvmod: bool,
    backups: bool,
}

/// Note which of `.nvmod` and `.nvmod/backups` exist now, to hand to [`discard`] later.
#[must_use]
pub fn presence(instance: &NvmodInstance) -> Presence {
    Presence {
        nvmod: instance.root.join(".nvmod").is_dir(),
        backups: instance.root.join(".nvmod").join("backups").is_dir(),
    }
}

/// Remove the snapshot `id`, and the folders that only it made (a failed command takes the automatic snapshot
/// it made back, so a command that fails leaves the Instance as it was).
pub fn discard(instance: &NvmodInstance, profile: &str, id: &str, before: Presence) {
    if id.is_empty() || id.contains(['/', '\\']) || id.starts_with('.') {
        return;
    }
    let _ = fs::remove_dir_all(backups_dir(instance, profile).join(id));
    let _ = fs::remove_dir(backups_dir(instance, profile));
    if !before.backups {
        let _ = fs::remove_dir(instance.root.join(".nvmod").join("backups"));
    }
    if !before.nvmod {
        let _ = fs::remove_dir(instance.root.join(".nvmod"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::{Scratch, scratch};

    const T0: i64 = 1_700_000_000;

    fn made(s: &Scratch, now: i64, with_saves: bool) -> Manifest {
        create(&s.instance, "Default", now, with_saves).expect("create")
    }

    #[test]
    fn a_snapshot_holds_the_lists_and_inis_and_nothing_else() {
        let s = scratch();
        let m = made(&s, T0, false);
        let paths: Vec<&str> = m.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            ["fallout.ini", "loadorder.txt", "modlist.txt", "plugins.txt"]
        );
        assert_eq!(
            (m.id.as_str(), m.created.as_str()),
            ("20231114T221320Z", "20231114T221320Z")
        );
        assert_eq!(
            (m.created_unix, m.with_saves, m.profile.as_str()),
            (T0, false, "Default")
        );
        let dir = backups_dir(&s.instance, "Default").join(&m.id);
        assert_eq!(fs::read(dir.join("modlist.txt")).unwrap(), b"+Far\r\n");
        assert!(dir.join(MANIFEST).is_file());
        assert!(!dir.join("notes.md").exists());
    }

    #[test]
    fn the_manifest_records_each_files_size_and_sha256() {
        let s = scratch();
        let m = made(&s, T0, false);
        let plugins = m.files.iter().find(|f| f.path == "plugins.txt").unwrap();
        assert_eq!(plugins.size, 9);
        assert_eq!(
            plugins.sha256,
            nvbase_digest::Sha256::of(b"Far.esp\r\n").to_hex()
        );
    }

    #[test]
    fn saves_are_in_a_snapshot_only_when_asked_for() {
        let s = scratch();
        let without = made(&s, T0, false);
        assert!(!without.files.iter().any(|f| f.path.starts_with("saves/")));
        let with = made(&s, T0 + 1, true);
        assert!(with.with_saves);
        assert!(with.files.iter().any(|f| f.path == "saves/Save1.fos"));
    }

    #[test]
    fn two_snapshots_in_one_second_get_numbered_ids() {
        let s = scratch();
        let ids: Vec<String> = (0..3).map(|_| made(&s, T0, false).id).collect();
        assert_eq!(
            ids,
            [
                "20231114T221320Z",
                "20231114T221320Z-02",
                "20231114T221320Z-03"
            ]
        );
    }

    #[test]
    fn a_profile_that_does_not_exist_is_refused() {
        let s = scratch();
        let error = create(&s.instance, "Nope", T0, false).unwrap_err();
        assert!(matches!(&error, Error::Refused(why) if why.contains("no profile `Nope`")));
        assert!(!backups_dir(&s.instance, "Nope").exists());
    }

    #[test]
    fn a_tracked_name_that_is_not_a_regular_file_refuses_the_snapshot() {
        let s = scratch();
        fs::create_dir(s.profile().join("folder.ini")).unwrap();
        let error = create(&s.instance, "Default", T0, false).unwrap_err();
        assert!(
            matches!(&error, Error::Refused(why) if why.contains("folder.ini") && why.contains("never follows links"))
        );
    }

    #[test]
    fn a_tracked_file_over_the_size_limit_refuses_the_snapshot() {
        let s = scratch();
        s.put("big.ini", &vec![b'a'; 16 * 1024 * 1024 + 1]);
        let error = create(&s.instance, "Default", T0, false).unwrap_err();
        assert!(
            matches!(&error, Error::Refused(why) if why.contains("big.ini") && why.contains("larger than"))
        );
        assert_eq!(list(&s.instance, "Default").len(), 0);
    }

    #[test]
    fn a_stale_partial_folder_does_not_stop_a_new_snapshot_and_none_is_left() {
        let s = scratch();
        // The id folder exists as a file, so the final rename fails.
        let parent = backups_dir(&s.instance, "Default");
        fs::create_dir_all(&parent).unwrap();
        fs::create_dir(parent.join(".20231114T221320Z.partial")).unwrap();
        let m = made(&s, T0, false);
        assert!(parent.join(&m.id).is_dir());
        let leftovers: Vec<_> = fs::read_dir(&parent)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".partial"))
            .collect();
        assert_eq!(leftovers.len(), 0);
    }

    #[test]
    fn a_power_cut_never_leaves_a_snapshot_with_an_empty_manifest() {
        use nvbase_files::{MemFs, Op};
        let (partial, named) = (Path::new("/b/.1.partial"), Path::new("/b/1"));
        let fs = MemFs::new().file_bytes("/b/.1.partial/modlist.txt", "+Far\n");
        publish(&fs, partial, named, b"{}").unwrap();
        assert_eq!(fs.power_cut().content(named.join(MANIFEST)).unwrap(), b"{}");
        // The folder is flushed before it gets its name, and the folder above it afterwards.
        let last: Vec<_> = fs.log().into_iter().rev().take(3).rev().collect();
        let want = [
            (Op::SyncDir, partial.into()),
            (Op::Rename, named.into()),
            (Op::SyncDir, "/b".into()),
        ];
        assert_eq!(last, want);
        let full = MemFs::new().dir(partial).sized(1);
        assert!(publish(&full, partial, named, b"{}").is_err());
        assert!(full.stat(named).is_err());
    }

    #[test]
    fn a_manifest_with_the_wrong_schema_is_refused_and_an_unreadable_one_is_corrupt() {
        let s = scratch();
        let m = made(&s, T0, false);
        let dir = backups_dir(&s.instance, "Default").join(&m.id);
        let path = dir.join(MANIFEST);
        let text = fs::read_to_string(&path)
            .unwrap()
            .replace("\"schema_version\": 1", "\"schema_version\": 9");
        fs::write(&path, text).unwrap();
        assert!(
            matches!(read_manifest(&dir), Err(Error::Refused(why)) if why.contains("is schema 9"))
        );
        fs::write(&path, "not json").unwrap();
        assert!(matches!(read_manifest(&dir), Err(Error::Corrupt(_))));
        fs::remove_file(&path).unwrap();
        assert!(
            matches!(read_manifest(&dir), Err(Error::Corrupt(why)) if why.contains("no readable manifest"))
        );
    }

    #[test]
    fn a_snapshot_verifies_and_a_changed_file_is_reported_by_name() {
        let s = scratch();
        let m = made(&s, T0, false);
        assert_eq!(verify(&s.instance, "Default", &m.id).unwrap(), m);
        let dir = backups_dir(&s.instance, "Default").join(&m.id);
        fs::write(dir.join("plugins.txt"), b"Other.esp\r\n").unwrap();
        let error = verify(&s.instance, "Default", &m.id).unwrap_err();
        assert!(matches!(&error, Error::Corrupt(why) if why.contains("`plugins.txt` differs")));
    }

    #[test]
    fn a_file_missing_from_a_snapshot_makes_it_corrupt_and_a_manifest_path_that_escapes_is_refused()
    {
        let s = scratch();
        let m = made(&s, T0, false);
        let dir = backups_dir(&s.instance, "Default").join(&m.id);
        fs::remove_file(dir.join("modlist.txt")).unwrap();
        assert!(
            matches!(verify(&s.instance, "Default", &m.id), Err(Error::Corrupt(why)) if why.starts_with("modlist.txt"))
        );
        let text = fs::read_to_string(dir.join(MANIFEST))
            .unwrap()
            .replace("modlist.txt", "../x");
        fs::write(dir.join(MANIFEST), text).unwrap();
        assert!(
            matches!(verify(&s.instance, "Default", &m.id), Err(Error::Corrupt(why)) if why.contains("leaves the backup"))
        );
    }

    #[test]
    fn the_list_is_newest_first_and_counts_files_and_bytes() {
        let s = scratch();
        let a = made(&s, T0, false);
        let b = made(&s, T0 + 100, true);
        let listed = list(&s.instance, "Default");
        let ids: Vec<&str> = listed.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, [b.id.as_str(), a.id.as_str()]);
        assert_eq!(listed[1].files, 4);
        assert_eq!(listed[1].bytes, a.files.iter().map(|f| f.size).sum::<u64>());
        assert!(listed[0].with_saves && listed[0].problem.is_none() && !listed[0].pinned);
    }

    #[test]
    fn a_folder_without_a_manifest_is_listed_with_a_problem_and_the_time_its_name_gives() {
        let s = scratch();
        let dir = backups_dir(&s.instance, "Default");
        fs::create_dir_all(dir.join("20231114T221320Z")).unwrap();
        fs::create_dir_all(dir.join("whatever")).unwrap();
        fs::create_dir_all(dir.join(".hidden")).unwrap();
        fs::write(dir.join("a-file"), b"x").unwrap();
        let listed = list(&s.instance, "Default");
        let ids: Vec<&str> = listed.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, ["20231114T221320Z", "whatever"]);
        assert_eq!(listed[0].created_unix, T0);
        assert!(listed[0].problem.is_some());
        assert_eq!(
            (listed[1].created_unix, listed[1].created.as_str()),
            (0, "19700101T000000Z")
        );
    }

    #[test]
    fn the_backups_mo2_left_in_the_profile_are_listed_as_one_snapshot_per_stamp() {
        let s = scratch();
        s.put("modlist.txt.2023_11_14_22_13_20", b"old");
        s.put("plugins.txt.2023_11_14_22_13_20", b"old!");
        s.put("plugins.txt.2023_11_14_22_13_2x", b"bad stamp");
        let listed = list(&s.instance, "Default");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "mo2-2023_11_14_22_13_20");
        assert_eq!(
            (listed[0].source, listed[0].files, listed[0].bytes),
            ("mo2", 2, 7)
        );
        assert_eq!(listed[0].created_unix, T0);
    }

    #[test]
    fn an_automatic_snapshot_is_made_when_there_is_none_and_when_the_interval_has_passed() {
        let s = scratch();
        let config = Config {
            interval_secs: 3600,
            ..Config::default()
        };
        assert!(auto(&s.instance, "Default", T0, &config).unwrap().is_some());
        assert!(
            auto(&s.instance, "Default", T0 + 3599, &config)
                .unwrap()
                .is_none()
        );
        assert!(
            auto(&s.instance, "Default", T0 + 3600, &config)
                .unwrap()
                .is_some()
        );
        assert_eq!(list(&s.instance, "Default").len(), 2);
    }

    #[test]
    fn a_snapshot_with_a_problem_does_not_hold_the_automatic_one_back() {
        let s = scratch();
        let dir = backups_dir(&s.instance, "Default").join(clock::format_utc(T0));
        fs::create_dir_all(dir).unwrap();
        assert!(
            auto(&s.instance, "Default", T0 + 1, &Config::default())
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn the_config_defaults_and_reads_what_the_instance_file_says() {
        let s = scratch();
        assert_eq!(load_config(&s.instance), Ok(Config::default()));
        let file = s.instance.root.join(".nvmod/backups.json");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, r#"{"keep_newest": 3}"#).unwrap();
        let c = load_config(&s.instance).unwrap();
        assert_eq!(
            (c.keep_newest, c.interval_secs, c.daily_days),
            (3, 3600, 14)
        );
    }

    #[test]
    fn a_config_that_is_there_and_cannot_be_read_is_not_taken_for_the_defaults() {
        let s = scratch();
        let file = s.instance.root.join(".nvmod").join("backups.json");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let refused = || match load_config(&s.instance).unwrap_err() {
            Error::Refused(why) => assert!(why.starts_with(&file.display().to_string()), "{why}"),
            other => panic!("{other:?}"),
        };
        for damage in [r#"{"keep_newest": 300"#, r#"{"keep_newest": "300"}"#, ""] {
            fs::write(&file, damage).unwrap();
            refused();
        }
        fs::remove_file(&file).unwrap();
        fs::create_dir(&file).unwrap();
        refused();
    }

    #[test]
    fn discarding_a_snapshot_removes_the_folders_that_were_not_there_before_it() {
        let s = scratch();
        let before = presence(&s.instance);
        let m = made(&s, T0, false);
        discard(&s.instance, "Default", &m.id, before);
        assert!(!s.instance.root.join(".nvmod/backups").exists());
        assert!(!s.instance.root.join(".nvmod").exists());
    }

    #[test]
    fn discarding_keeps_the_folders_that_were_there_before() {
        let s = scratch();
        fs::create_dir_all(s.instance.root.join(".nvmod/backups")).unwrap();
        let before = presence(&s.instance);
        let m = made(&s, T0, false);
        discard(&s.instance, "Default", &m.id, before);
        assert!(s.instance.root.join(".nvmod/backups").is_dir());
    }

    #[test]
    fn discarding_an_id_that_could_leave_the_folder_does_nothing() {
        let s = scratch();
        let m = made(&s, T0, false);
        let before = presence(&s.instance);
        for id in ["", "../x", "a/b", "a\\b", ".hidden"] {
            discard(&s.instance, "Default", id, before);
        }
        assert!(backups_dir(&s.instance, "Default").join(&m.id).is_dir());
    }

    #[test]
    fn copying_a_file_that_is_gone_is_an_error_naming_it() {
        let s = scratch();
        let wanted = files::collect(&nvbase_files::OsFs, &s.profile(), false).unwrap();
        fs::remove_file(s.profile().join("plugins.txt")).unwrap();
        let (relative, source) = wanted.iter().find(|(r, _)| r == "plugins.txt").unwrap();
        let target = s.profile().join("copy-of-plugins");
        let why = files::copy_hashed(source, &target).unwrap_err();
        assert!(
            why.contains(relative) || why.contains("plugins.txt"),
            "{why}"
        );
    }

    #[test]
    fn a_snapshot_is_as_now_until_a_tracked_file_changes() {
        let s = scratch();
        let m = made(&s, T0, false);
        assert!(is_as_now(&s.instance, &m), "nothing has changed");
        // The same name and the same size, but other bytes: the hash differs.
        s.put("plugins.txt", b"Far.esq\r\n");
        assert!(!is_as_now(&s.instance, &m), "plugins.txt has changed");
    }
}
