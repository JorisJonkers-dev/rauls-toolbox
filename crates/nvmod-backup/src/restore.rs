// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-backup
//! Restore a snapshot: verify it, snapshot the current state, write the files, stage again, and put the current
//! state back when a step fails. The journal is `restore.journal.json` beside the profile's snapshots.

use crate::{Error, Manifest, backups_dir, create, files, io, read_manifest, verify};
use nvmod_instance::NvmodInstance;
use nvmod_instance::restore_note::{self, FAILED, IN_PROGRESS, RestoreNote, unfinished};
use serde::Serialize;
use std::fs;
use std::path::Path;

/// What a restore did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RestoreReport {
    /// The snapshot restored.
    pub restored: String,
    /// The snapshot of the state before the restore; restoring it undoes this restore.
    pub pre_restore: String,
    /// Files written.
    pub files: usize,
    /// Files removed because the snapshot did not have them.
    pub removed: Vec<String>,
    /// Files in the Staging tree afterwards, `None` when the profile was not staged.
    pub staged_files: Option<usize>,
}

fn write_journal(
    instance: &NvmodInstance,
    profile: &str,
    status: &str,
    from: &str,
    pre: &str,
) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&RestoreNote {
        schema_version: 1,
        status: status.to_owned(),
        restoring: from.to_owned(),
        pre_restore: pre.to_owned(),
    })
    .map_err(|e| e.to_string())?;
    write_atomic(&restore_note::path(instance, profile), text.as_bytes())
}

/// The snapshots that a restore which did not finish needs, so that no clean-up takes them.
///
/// # Errors
/// As [`unfinished`] for a journal that cannot be read.
pub(crate) fn needed(instance: &NvmodInstance, profile: &str) -> Result<Vec<String>, Error> {
    let note = unfinished(instance, profile).map_err(Error::Refused)?;
    Ok(note.map_or_default(|n| vec![n.pre_restore, n.restoring]))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    // The folder too: the journal must not say `complete` about a list that a power cut takes back.
    nvbase_files::Atomic::new()
        .sync_dir()
        .write(&nvbase_files::OsFs, path, bytes)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// What a snapshot holds: its folder, and `(profile-relative path, source file)` for each file.
struct Source {
    files: Vec<(String, std::path::PathBuf)>,
    /// Remove tracked files of the profile that the snapshot lacks (nvmod's own snapshots only).
    exact: bool,
}

fn source_of(
    instance: &NvmodInstance,
    profile: &str,
    id: &str,
) -> Result<(Source, Option<Manifest>), Error> {
    if let Some(stamp) = id.strip_prefix("mo2-") {
        let dir = instance.profile_dir(profile);
        let mut found = Vec::new();
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some((base, s)) = files::mo2_stamped(&name)
                && s == stamp
            {
                found.push((base.to_owned(), entry.path()));
            }
        }
        if found.is_empty() {
            return Err(Error::Refused(format!(
                "the profile has no MO2 backup `{id}`"
            )));
        }
        found.sort();
        return Ok((
            Source {
                files: found,
                exact: false,
            },
            None,
        ));
    }
    if id.is_empty() || id.contains(['/', '\\']) || id.starts_with('.') {
        return Err(Error::Refused(format!("`{id}` is not a backup id")));
    }
    let dir = backups_dir(instance, profile).join(id);
    if !dir.is_dir() {
        return Err(Error::Refused(format!(
            "the profile has no backup `{id}` (see `raul backup list`)"
        )));
    }
    let manifest = verify(instance, profile, id)?;
    let files = manifest
        .files
        .iter()
        .map(|f| (f.path.clone(), dir.join(&f.path)))
        .collect();
    Ok((Source { files, exact: true }, Some(manifest)))
}

/// Write the files of `source` into the profile folder (a temporary file and a rename each) and remove tracked
/// files the snapshot does not have. Returns the removed names.
fn apply(profile_dir: &Path, source: &Source, step: bool) -> Result<Vec<String>, String> {
    for (relative, from) in &source.files {
        if step {
            nvmod_instance::cancel::step_point("backup-restore")?;
        }
        let bytes = fs::read(from).map_err(|e| io(from, &e))?;
        write_atomic(&profile_dir.join(relative), &bytes)?;
    }
    let mut removed = Vec::new();
    if source.exact {
        let keep: std::collections::BTreeSet<&str> =
            source.files.iter().map(|(r, _)| r.as_str()).collect();
        for entry in fs::read_dir(profile_dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if files::tracked(&name) && !keep.contains(name.as_str()) && entry.path().is_file() {
                fs::remove_file(entry.path()).map_err(|e| io(&entry.path(), &e))?;
                removed.push(name);
            }
        }
    }
    removed.sort();
    Ok(removed)
}

fn staged(instance: &NvmodInstance, profile: &str) -> bool {
    instance.staging_dir(profile).exists()
        || instance
            .root
            .join("staging")
            .join(format!("{profile}.json"))
            .exists()
}

fn restage(instance: &NvmodInstance, profile: &str) -> Result<usize, String> {
    nvmod_deploy::stage(instance, profile, nvmod_deploy::Options::default())
        .map(|r| r.manifest.files)
        .map_err(|e| match e {
            nvmod_deploy::StageError::Refused(m) | nvmod_deploy::StageError::Failed(m) => m,
        })
}

/// Restore the snapshot `id` of `profile` (an nvmod timestamp or an `mo2-<stamp>` id; `latest` is the newest of
/// nvmod's own). The caller refuses while the game runs.
///
/// # Errors
/// `Refused` for an unknown snapshot; `Corrupt` when a file of the snapshot does not match its manifest (nothing
/// is changed); `Failed` when a step failed, after the state before the restore was put back.
pub fn restore(
    instance: &NvmodInstance,
    profile: &str,
    id: &str,
    now: i64,
) -> Result<RestoreReport, Error> {
    let id = if id == "latest" {
        crate::list(instance, profile)
            .into_iter()
            .find(|s| s.source == "nvmod")
            .map(|s| s.id)
            .ok_or_else(|| Error::Refused("the profile has no backup yet".to_owned()))?
    } else {
        id.to_owned()
    };
    let (source, manifest) = source_of(instance, profile, &id)?;
    let profile_dir = instance.profile_dir(profile);
    let with_saves = manifest.as_ref().is_some_and(|m| m.with_saves);
    // The state before: itself a snapshot, so a restore is never a one way door.
    let pre = create(instance, profile, now, with_saves)?;
    let was_staged = staged(instance, profile);
    // After a restore that did not finish, `pre` is the half state: the way back stays the snapshot from before that one.
    let earlier = unfinished(instance, profile).ok().flatten();
    let way_back = earlier.as_ref().map_or(&pre.id, |j| &j.pre_restore);
    write_journal(instance, profile, IN_PROGRESS, &id, way_back).map_err(Error::Failed)?;
    let outcome = (|| -> Result<(Vec<String>, Option<usize>), String> {
        let removed = apply(&profile_dir, &source, true)?;
        nvmod_instance::cancel::step_point("backup-stage")?;
        let staged_files = if was_staged {
            Some(restage(instance, profile)?)
        } else {
            None
        };
        Ok((removed, staged_files))
    })();
    match outcome {
        Ok((removed, staged_files)) => {
            write_journal(instance, profile, "complete", &id, way_back).map_err(Error::Failed)?;
            Ok(RestoreReport {
                restored: id,
                pre_restore: pre.id,
                files: source.files.len(),
                removed,
                staged_files,
            })
        }
        Err(why) => {
            let back = undo(instance, profile, &pre, was_staged);
            let (status, from) = match (&back, &earlier) {
                (Err(_), _) => (FAILED, &id),
                (Ok(()), None) => ("rolled-back", &id),
                // Put back as it was: still the half state of the earlier restore.
                (Ok(()), Some(earlier)) => (earlier.status.as_str(), &earlier.restoring),
            };
            let _ = write_journal(instance, profile, status, from, way_back);
            Err(Error::Failed(match back {
                Ok(()) => format!("{why}; the profile was restored to how it was"),
                Err(undo) => format!(
                    "{why}; restoring the profile to how it was failed too ({undo}); restore the backup `{}`",
                    pre.id
                ),
            }))
        }
    }
}

/// Put the profile back as the pre-restore snapshot `pre` has it.
fn undo(
    instance: &NvmodInstance,
    profile: &str,
    pre: &Manifest,
    was_staged: bool,
) -> Result<(), String> {
    let dir = backups_dir(instance, profile).join(&pre.id);
    let manifest = read_manifest(&dir).map_err(|e| format!("{e:?}"))?;
    let source = Source {
        files: manifest
            .files
            .iter()
            .map(|f| (f.path.clone(), dir.join(&f.path)))
            .collect(),
        exact: true,
    };
    apply(&instance.profile_dir(profile), &source, false)?;
    if was_staged {
        restage(instance, profile)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::{Scratch, scratch};
    use nvmod_instance::restore_note::check_finished;

    const T0: i64 = 1_700_000_000;

    fn journal(s: &Scratch) -> serde_json::Value {
        let text = fs::read(backups_dir(&s.instance, "Default").join("restore.journal.json"))
            .expect("the journal");
        serde_json::from_slice(&text).expect("json")
    }

    #[test]
    fn a_restore_puts_the_snapshot_back_and_removes_tracked_files_it_did_not_have() {
        let s = scratch();
        let snap = create(&s.instance, "Default", T0, false).unwrap();
        s.put("modlist.txt", b"+Changed\r\n");
        s.put("extra.ini", b"[X]\r\n");
        let report = restore(&s.instance, "Default", &snap.id, T0 + 10).unwrap();
        assert_eq!(report.restored, snap.id);
        assert_eq!(report.files, 4);
        assert_eq!(report.removed, ["extra.ini"]);
        assert_eq!(report.staged_files, None);
        assert_eq!(s.read("modlist.txt"), b"+Far\r\n");
        assert!(!s.profile().join("extra.ini").exists());
        assert_eq!(s.read("notes.md"), b"not tracked");
    }

    #[test]
    fn the_state_before_a_restore_is_a_snapshot_that_restores_it() {
        let s = scratch();
        let snap = create(&s.instance, "Default", T0, false).unwrap();
        s.put("modlist.txt", b"+Changed\r\n");
        let report = restore(&s.instance, "Default", &snap.id, T0 + 10).unwrap();
        assert_ne!(report.pre_restore, snap.id);
        restore(&s.instance, "Default", &report.pre_restore, T0 + 20).unwrap();
        assert_eq!(s.read("modlist.txt"), b"+Changed\r\n");
    }

    #[test]
    fn the_journal_says_complete_with_both_snapshot_ids() {
        let s = scratch();
        let snap = create(&s.instance, "Default", T0, false).unwrap();
        let report = restore(&s.instance, "Default", &snap.id, T0 + 10).unwrap();
        let j = journal(&s);
        assert_eq!(j["status"], "complete");
        assert_eq!(j["restoring"], snap.id.as_str());
        assert_eq!(j["pre_restore"], report.pre_restore.as_str());
        assert_eq!(j["schema_version"], 1);
    }

    /// Leaves the Profile as a restore of `snap` that was cut off after its first list does, and returns the id of the
    /// snapshot from before it.
    fn cut_off(s: &Scratch, snap: &str) -> String {
        s.put("modlist.txt", b"+Mine\r\n");
        s.put("plugins.txt", b"Mine.esp\r\n");
        let pre = create(&s.instance, "Default", T0 + 10, false).unwrap().id;
        write_journal(&s.instance, "Default", "in-progress", snap, &pre).unwrap();
        s.put("modlist.txt", b"+Far\r\n");
        pre
    }

    #[test]
    fn a_restore_that_was_cut_off_is_told_and_the_snapshot_before_it_puts_the_lists_back() {
        let s = scratch();
        let check = || check_finished(&s.instance, "Default");
        let snap = create(&s.instance, "Default", T0, false).unwrap().id;
        assert_eq!(check(), Ok(()));
        restore(&s.instance, "Default", &snap, T0 + 1).unwrap();
        assert_eq!(check(), Ok(()));
        let pre = cut_off(&s, &snap);
        let why = check().unwrap_err();
        assert!(why.contains(&snap) && why.contains(&pre), "{why}");
        assert!(why.contains("did not finish") && why.contains("restore.journal.json"));
        // No automatic snapshot of the half state either.
        let config = crate::Config::default();
        let auto = crate::auto(&s.instance, "Default", T0 + 90_000, &config);
        assert_eq!(auto.unwrap_err(), Error::Refused(why));
        restore(&s.instance, "Default", &pre, T0 + 20).unwrap();
        assert_eq!(s.read("modlist.txt"), b"+Mine\r\n");
        assert_eq!(s.read("plugins.txt"), b"Mine.esp\r\n");
        assert_eq!(check(), Ok(()));
    }

    #[test]
    fn a_second_restore_that_stops_offers_the_state_before_the_first_one() {
        let s = scratch();
        let snap = create(&s.instance, "Default", T0, false).unwrap().id;
        let pre = cut_off(&s, &snap);
        // The second one fails and is put back: the half state is still there.
        s.put("modlist.txt.2023_11_14_22_13_20", b"+Old\r\n");
        fs::create_dir(s.profile().join("plugins.txt.2023_11_14_22_13_20")).unwrap();
        restore(&s.instance, "Default", "mo2-2023_11_14_22_13_20", T0 + 20).unwrap_err();
        assert_eq!(s.read("modlist.txt"), b"+Far\r\n");
        let j = journal(&s);
        assert_eq!(j["status"], "in-progress");
        assert_eq!(
            (&j["restoring"], &j["pre_restore"]),
            (&snap.into(), &pre.clone().into())
        );
        assert!(check_finished(&s.instance, "Default").is_err());
        restore(&s.instance, "Default", &pre, T0 + 40).unwrap();
        assert_eq!(s.read("plugins.txt"), b"Mine.esp\r\n");
    }

    #[test]
    fn a_journal_that_cannot_be_read_is_told_and_a_restore_replaces_it() {
        let s = scratch();
        let snap = create(&s.instance, "Default", T0, false).unwrap().id;
        let path = restore_note::path(&s.instance, "Default");
        fs::write(&path, b"{").unwrap();
        let why = check_finished(&s.instance, "Default").unwrap_err();
        assert!(why.starts_with(&path.display().to_string()), "{why}");
        restore(&s.instance, "Default", &snap, T0 + 5).unwrap();
        assert_eq!(check_finished(&s.instance, "Default"), Ok(()));
    }

    #[test]
    fn latest_is_the_newest_snapshot_of_nvmod_and_never_an_mo2_one() {
        let s = scratch();
        s.put("modlist.txt.2030_01_01_00_00_00", b"future mo2");
        let old = create(&s.instance, "Default", T0, false).unwrap();
        let new = create(&s.instance, "Default", T0 + 100, false).unwrap();
        assert_eq!(
            restore(&s.instance, "Default", "latest", T0 + 200)
                .unwrap()
                .restored,
            new.id
        );
        assert_ne!(new.id, old.id);
    }

    #[test]
    fn latest_with_no_snapshot_of_nvmod_is_refused() {
        let s = scratch();
        s.put("modlist.txt.2023_11_14_22_13_20", b"mo2 only");
        let error = restore(&s.instance, "Default", "latest", T0).unwrap_err();
        assert!(matches!(&error, Error::Refused(why) if why.contains("no backup yet")));
    }

    #[test]
    fn an_id_that_is_not_a_snapshot_is_refused_and_nothing_is_written() {
        let s = scratch();
        for id in ["", "../x", "a/b", "a\\b", ".partial", "missing"] {
            let error = restore(&s.instance, "Default", id, T0).unwrap_err();
            assert!(matches!(error, Error::Refused(_)), "{id:?}");
        }
        assert!(!backups_dir(&s.instance, "Default").exists());
    }

    #[test]
    fn a_snapshot_that_does_not_match_its_manifest_is_corrupt_and_changes_nothing() {
        let s = scratch();
        let snap = create(&s.instance, "Default", T0, false).unwrap();
        let dir = backups_dir(&s.instance, "Default").join(&snap.id);
        fs::write(dir.join("modlist.txt"), b"tampered").unwrap();
        s.put("plugins.txt", b"Mine.esp\r\n");
        let error = restore(&s.instance, "Default", &snap.id, T0 + 10).unwrap_err();
        assert!(matches!(error, Error::Corrupt(_)));
        assert_eq!(s.read("plugins.txt"), b"Mine.esp\r\n");
        assert_eq!(crate::list(&s.instance, "Default").len(), 1);
    }

    #[test]
    fn an_mo2_backup_restores_its_lists_and_removes_nothing() {
        let s = scratch();
        s.put("modlist.txt.2023_11_14_22_13_20", b"+Old\r\n");
        s.put("modlist.txt.2023_11_15_22_13_20", b"+Other\r\n");
        let report = restore(&s.instance, "Default", "mo2-2023_11_14_22_13_20", T0).unwrap();
        assert_eq!((report.files, report.removed.len()), (1, 0));
        assert_eq!(s.read("modlist.txt"), b"+Old\r\n");
        assert_eq!(s.read("plugins.txt"), b"Far.esp\r\n");
        assert_eq!(s.read("fallout.ini"), b"[General]\r\n");
    }

    #[test]
    fn an_mo2_stamp_the_profile_does_not_have_is_refused() {
        let s = scratch();
        let error = restore(&s.instance, "Default", "mo2-2023_11_14_22_13_20", T0).unwrap_err();
        assert!(matches!(&error, Error::Refused(why) if why.contains("no MO2 backup")));
    }

    #[test]
    fn the_snapshot_before_a_restore_has_the_saves_when_the_restored_one_has() {
        let s = scratch();
        let with = create(&s.instance, "Default", T0, true).unwrap();
        let report = restore(&s.instance, "Default", &with.id, T0 + 10).unwrap();
        let pre = crate::verify(&s.instance, "Default", &report.pre_restore).unwrap();
        assert!(pre.with_saves);
        let without = create(&s.instance, "Default", T0 + 20, false).unwrap();
        let report = restore(&s.instance, "Default", &without.id, T0 + 30).unwrap();
        assert!(
            !crate::verify(&s.instance, "Default", &report.pre_restore)
                .unwrap()
                .with_saves
        );
    }

    #[test]
    fn a_step_that_fails_puts_the_profile_back_as_it_was_and_says_so() {
        let s = scratch();
        // modlist.txt is written first (name order), then the second source cannot be read: it is a folder.
        s.put("modlist.txt.2023_11_14_22_13_20", b"+Old\r\n");
        fs::create_dir(s.profile().join("plugins.txt.2023_11_14_22_13_20")).unwrap();
        let error = restore(&s.instance, "Default", "mo2-2023_11_14_22_13_20", T0).unwrap_err();
        assert!(
            matches!(&error, Error::Failed(why) if why.contains("the profile was restored to how it was")),
            "{error:?}"
        );
        assert_eq!(s.read("modlist.txt"), b"+Far\r\n");
        assert_eq!(s.read("plugins.txt"), b"Far.esp\r\n");
        assert_eq!(journal(&s)["status"], "rolled-back");
    }

    #[test]
    fn a_profile_with_a_staging_folder_is_staged_again_after_the_restore() {
        let s = scratch();
        let snap = create(&s.instance, "Default", T0, false).unwrap();
        fs::create_dir_all(s.instance.staging_dir("Default")).unwrap();
        let report = restore(&s.instance, "Default", &snap.id, T0 + 10).unwrap();
        assert!(report.staged_files.is_some(), "{report:?}");
    }

    #[test]
    fn staged_is_true_for_a_staging_folder_or_a_staging_manifest_and_false_for_neither() {
        let s = scratch();
        assert!(!staged(&s.instance, "Default"));
        fs::create_dir_all(s.instance.root.join("staging")).unwrap();
        fs::write(s.instance.root.join("staging/Default.json"), b"{}").unwrap();
        assert!(staged(&s.instance, "Default"));
    }
}
