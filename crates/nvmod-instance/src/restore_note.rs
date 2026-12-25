// SPDX-License-Identifier: GPL-3.0-only
//! The note that a restore of a snapshot writes beside the snapshots of a Profile: that it began, and how it ended.
//! While it says that a restore did not finish, the lists of the Profile are partly old and partly new, so whatever
//! works on them asks [`check_finished`] first.

use crate::NvmodInstance;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The status while a restore writes the lists.
pub const IN_PROGRESS: &str = "in-progress";
/// The status when a restore failed and putting the lists back failed too.
pub const FAILED: &str = "failed";

/// The note, in `restore.journal.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreNote {
    /// 1.
    pub schema_version: u32,
    /// [`IN_PROGRESS`], [`FAILED`], `complete` or `rolled-back`.
    pub status: String,
    /// The snapshot that was being restored.
    pub restoring: String,
    /// The snapshot of the lists as they were before.
    pub pre_restore: String,
}

/// The folder of the snapshots of `profile`.
#[must_use]
pub fn snapshots_dir(instance: &NvmodInstance, profile: &str) -> PathBuf {
    instance.root.join(".nvmod").join("backups").join(profile)
}

/// Where the note of `profile` is.
#[must_use]
pub fn path(instance: &NvmodInstance, profile: &str) -> PathBuf {
    snapshots_dir(instance, profile).join("restore.journal.json")
}

/// The note of a restore that did not finish, `None` when the last one did or there was none.
///
/// # Errors
/// The note is there and cannot be read, so nobody knows whether the restore finished.
pub fn unfinished(instance: &NvmodInstance, profile: &str) -> Result<Option<RestoreNote>, String> {
    let path = path(instance, profile);
    let read = match std::fs::read(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => Err(e.to_string()),
        Ok(bytes) => serde_json::from_slice::<RestoreNote>(&bytes).map_err(|e| e.to_string()),
    };
    match read {
        Ok(note) => Ok(Some(note).filter(|n| n.status == IN_PROGRESS || n.status == FAILED)),
        Err(why) => Err(format!(
            "{}: {why}; a restore of profile `{profile}` may have been cut off. Restore a snapshot to be sure of its lists, or delete that file when they are as you want them",
            path.display()
        )),
    }
}

/// Refuses work on the lists of `profile` while a restore of it did not finish: they are then partly old and partly new.
/// A restore does not ask this, because it is the way out.
///
/// # Errors
/// What happened, the snapshot that puts the lists back, and how to keep them as they are.
pub fn check_finished(instance: &NvmodInstance, profile: &str) -> Result<(), String> {
    let Some(note) = unfinished(instance, profile)? else {
        return Ok(());
    };
    Err(format!(
        "the restore of snapshot `{from}` into profile `{profile}` did not finish, so its lists may be partly old and partly new. Restore `{pre}` to have them as they were before it, or `{from}` to finish it (`backup restore {pre}`); to keep them as they are now, delete {file}",
        from = note.restoring,
        pre = note.pre_restore,
        file = path(instance, profile).display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;

    #[test]
    fn a_note_that_cannot_be_read_does_not_count_as_no_note() {
        let dir = TempDir::new("restore-note");
        let instance = NvmodInstance {
            root: dir.path().to_path_buf(),
            config: nvmod_core::Instance::new("/x".into(), nvmod_core::Storefront::Gog),
        };
        assert!(matches!(unfinished(&instance, "Default"), Ok(None)));
        // A folder in the place of the note: it is there, and nobody can read it.
        std::fs::create_dir_all(path(&instance, "Default")).unwrap();
        let why = unfinished(&instance, "Default").unwrap_err();
        assert!(why.contains("may have been cut off"), "{why}");
    }
}
