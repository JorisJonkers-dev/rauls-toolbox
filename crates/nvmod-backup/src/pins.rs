// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-backup
//! Pinned snapshots: a snapshot someone else depends on (a saved version of a profile, a known-stable setup) is
//! listed in `pinned.json` beside the profile's snapshots, and `prune` never removes it. A pin names an id; the
//! snapshot stays an ordinary snapshot that `list`, `verify` and `restore` handle as before.

use crate::{Error, backups_dir, io, read_manifest};
use nvmod_instance::NvmodInstance;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// The schema version of `pinned.json`.
pub const PINS_SCHEMA: u32 = 1;
/// The file name, in the profile's backup folder.
pub const PINS_FILE: &str = "pinned.json";

#[derive(Serialize, Deserialize)]
struct Pins {
    schema_version: u32,
    pinned: Vec<String>,
}

fn pins_path(instance: &NvmodInstance, profile: &str) -> PathBuf {
    backups_dir(instance, profile).join(PINS_FILE)
}

/// The ids pinned for `profile`, to show them: a file that cannot be read shows none. A change that depends on the
/// pins ([`pin`], [`unpin`], [`remove`] and `prune`) is refused then, because it could remove a pinned snapshot.
#[must_use]
pub fn pinned(instance: &NvmodInstance, profile: &str) -> BTreeSet<String> {
    read_pins(instance, profile).unwrap_or_default()
}

/// The ids pinned for `profile`, for a change that depends on them. No file means that nothing is pinned.
///
/// # Errors
/// `Refused` when the file is there and cannot be read, is damaged, or is of a schema this nvmod does not know: which
/// snapshots are pinned is then not known.
pub(crate) fn read_pins(
    instance: &NvmodInstance,
    profile: &str,
) -> Result<BTreeSet<String>, Error> {
    let path = pins_path(instance, profile);
    let refuse = |why: String| {
        Error::Refused(format!(
            "{}: {why}; which snapshots are pinned is not known, so nothing was changed (repair the file, or delete it and pin again what you want to keep: with nothing pinned, the next prune can remove a snapshot that was pinned)",
            path.display()
        ))
    };
    let text = match fs::read_to_string(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        text => text.map_err(|e| refuse(e.to_string()))?,
    };
    let pins: Pins = serde_json::from_str(&text).map_err(|e| refuse(e.to_string()))?;
    if pins.schema_version != PINS_SCHEMA {
        return Err(refuse(format!(
            "it is schema {}, this nvmod reads {PINS_SCHEMA}",
            pins.schema_version
        )));
    }
    Ok(pins.pinned.into_iter().collect())
}

fn write(instance: &NvmodInstance, profile: &str, ids: &BTreeSet<String>) -> Result<(), Error> {
    let path = pins_path(instance, profile);
    let text = serde_json::to_string_pretty(&Pins {
        schema_version: PINS_SCHEMA,
        pinned: ids.iter().cloned().collect(),
    })
    .map_err(|e| Error::Failed(e.to_string()))?;
    nvbase_files::Atomic::new()
        .write(&nvbase_files::OsFs, &path, text.as_bytes())
        .map(|_| ())
        .map_err(|e| Error::Failed(e.to_string()))
}

/// Pins the snapshot `id` of `profile`, so `prune` keeps it. Pinning twice is fine.
///
/// # Errors
/// `Refused` when there is no snapshot of nvmod's own with that id, or the pins cannot be read; `Failed` when the
/// file cannot be written.
pub fn pin(instance: &NvmodInstance, profile: &str, id: &str) -> Result<(), Error> {
    let dir = backups_dir(instance, profile).join(id);
    if !dir.is_dir() || read_manifest(&dir).is_err() {
        return Err(Error::Refused(format!(
            "`{id}` is not a snapshot of profile `{profile}`"
        )));
    }
    let mut ids = read_pins(instance, profile)?;
    if ids.insert(id.to_owned()) {
        write(instance, profile, &ids)?;
    }
    Ok(())
}

/// Lets go of the pin on `id`: `prune` treats the snapshot like any other again. Unpinning an id that is not
/// pinned is fine.
///
/// # Errors
/// `Refused` when the pins cannot be read; `Failed` when the file cannot be written.
pub fn unpin(instance: &NvmodInstance, profile: &str, id: &str) -> Result<(), Error> {
    let mut ids = read_pins(instance, profile)?;
    if ids.remove(id) {
        write(instance, profile, &ids)?;
    }
    Ok(())
}

/// Removes the snapshot `id` of `profile` from disk.
///
/// # Errors
/// `Refused` when the snapshot is pinned (unpin it first) or does not exist, or the pins cannot be read; `Failed`
/// when the folder cannot be removed.
pub fn remove(instance: &NvmodInstance, profile: &str, id: &str) -> Result<(), Error> {
    if read_pins(instance, profile)?.contains(id) {
        return Err(Error::Refused(format!("snapshot `{id}` is pinned")));
    }
    let dir = backups_dir(instance, profile).join(id);
    if id.is_empty() || id.contains(['/', '\\']) || id.starts_with('.') || !dir.is_dir() {
        return Err(Error::Refused(format!(
            "`{id}` is not a snapshot of profile `{profile}`"
        )));
    }
    fs::remove_dir_all(&dir).map_err(|e| Error::Failed(io(&dir, &e)))
}

#[cfg(test)]
mod scratch_tests {
    use super::*;
    use crate::scratch::scratch;
    use crate::{Config, create, list, prune};

    #[test]
    fn nothing_is_pinned_until_a_pin_is_written() {
        let s = scratch();
        assert_eq!(pinned(&s.instance, "Default"), BTreeSet::new());
    }

    #[test]
    fn a_pinned_snapshot_is_listed_as_pinned_and_unpinning_clears_it() {
        let s = scratch();
        let m = create(&s.instance, "Default", 1_700_000_000, false).unwrap();
        pin(&s.instance, "Default", &m.id).unwrap();
        assert!(pinned(&s.instance, "Default").contains(&m.id));
        assert!(list(&s.instance, "Default")[0].pinned);
        unpin(&s.instance, "Default", &m.id).unwrap();
        assert_eq!(pinned(&s.instance, "Default"), BTreeSet::new());
    }

    #[test]
    fn pinning_twice_and_unpinning_what_is_not_pinned_change_nothing() {
        let s = scratch();
        let m = create(&s.instance, "Default", 1_700_000_000, false).unwrap();
        pin(&s.instance, "Default", &m.id).unwrap();
        let before = fs::read(pins_path(&s.instance, "Default")).unwrap();
        pin(&s.instance, "Default", &m.id).unwrap();
        assert_eq!(fs::read(pins_path(&s.instance, "Default")).unwrap(), before);
        unpin(&s.instance, "Default", "other").unwrap();
        assert_eq!(fs::read(pins_path(&s.instance, "Default")).unwrap(), before);
    }

    #[test]
    fn only_a_snapshot_with_a_manifest_can_be_pinned() {
        let s = scratch();
        fs::create_dir_all(backups_dir(&s.instance, "Default").join("no-manifest")).unwrap();
        for id in ["missing", "no-manifest"] {
            let error = pin(&s.instance, "Default", id).unwrap_err();
            assert!(
                matches!(&error, Error::Refused(why) if why.contains("is not a snapshot")),
                "{id}"
            );
        }
    }

    #[test]
    fn a_pin_file_that_cannot_be_read_stops_every_change_that_depends_on_it() {
        for damage in [
            &br#"{"schema_version": 2, "pinned": []}"#[..],
            &b"{ half"[..],
            &b"\xff\xfe"[..],
        ] {
            let s = scratch();
            let old = create(&s.instance, "Default", 1_700_000_000, false).unwrap();
            create(&s.instance, "Default", 1_700_000_100, false).unwrap();
            pin(&s.instance, "Default", &old.id).unwrap();
            let path = pins_path(&s.instance, "Default");
            fs::write(&path, damage).unwrap();
            let none = Config {
                interval_secs: 0,
                keep_newest: 0,
                daily_days: 0,
            };
            let now = 1_700_000_200;
            for error in [
                pin(&s.instance, "Default", &old.id).unwrap_err(),
                unpin(&s.instance, "Default", &old.id).unwrap_err(),
                remove(&s.instance, "Default", &old.id).unwrap_err(),
                prune(&s.instance, "Default", &none, now, true).unwrap_err(),
                prune(&s.instance, "Default", &none, now, false).unwrap_err(),
            ] {
                assert!(
                    matches!(&error, Error::Refused(why) if why.contains(PINS_FILE)),
                    "{error:?}"
                );
            }
            assert_eq!(list(&s.instance, "Default").len(), 2);
            assert_eq!(fs::read(&path).unwrap(), damage);
            assert_eq!(pinned(&s.instance, "Default"), BTreeSet::new());
        }
    }

    #[test]
    fn a_pinned_snapshot_cannot_be_removed_and_an_unpinned_one_can() {
        let s = scratch();
        let m = create(&s.instance, "Default", 1_700_000_000, false).unwrap();
        pin(&s.instance, "Default", &m.id).unwrap();
        let error = remove(&s.instance, "Default", &m.id).unwrap_err();
        assert!(matches!(&error, Error::Refused(why) if why.contains("is pinned")));
        unpin(&s.instance, "Default", &m.id).unwrap();
        remove(&s.instance, "Default", &m.id).unwrap();
        assert_eq!(list(&s.instance, "Default").len(), 0);
    }

    #[test]
    fn an_id_that_could_leave_the_snapshot_folder_or_names_nothing_is_not_removed() {
        let s = scratch();
        create(&s.instance, "Default", 1_700_000_000, false).unwrap();
        for id in ["", "../x", "a/b", "a\\b", ".partial", "missing"] {
            let error = remove(&s.instance, "Default", id).unwrap_err();
            assert!(matches!(error, Error::Refused(_)), "{id:?}");
        }
        assert_eq!(list(&s.instance, "Default").len(), 1);
    }
}
