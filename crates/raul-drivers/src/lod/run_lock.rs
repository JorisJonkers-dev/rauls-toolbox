// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-drivers
//! One LOD run per Profile at a time. The lock is the one that lodwright has for an output folder, and there is no other:
//! it also keeps out a run for files that names this folder, and another program that builds with lodwright.
//!
//! Raul takes it before it reads the settings, hands it to lodwright for the build, and gives it back when the Mod is in
//! place, because the output folder is still read while the Mod is made of it. The system gives it back when Raul stops
//! in the middle, by whatever way, so nobody has to remove a file. The `run.lock` that an earlier version of Raul had
//! beside it means nothing any more.
//!
//! Settings stay editable during a run: a run reads them once, when it builds its request, so a change applies to the
//! next run.

use std::path::Path;

use lodwright_api::{Error, RunLock};

use super::output_dir;

/// Takes the lock for a LOD run of `profile` in the Instance at `root`. Dropping it lets the next run in.
///
/// # Errors
///
/// `output_busy` when a run has it, with the process that does, and `output_failed` when it cannot be taken at all.
pub fn lock_run(root: &Path, profile: &str) -> Result<RunLock, Error> {
    RunLock::take(&output_dir(root, profile))
}

/// Whether a run of `profile` is going now. Makes no file.
#[must_use]
pub fn run_in_progress(root: &Path, profile: &str) -> bool {
    RunLock::is_held(&output_dir(root, profile))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;

    #[test]
    fn a_profile_is_locked_while_its_lock_is_held_and_free_after() {
        let dir = TempDir::new("raul-lod-run-lock");
        assert!(!run_in_progress(dir.path(), "Default"));
        let held = lock_run(dir.path(), "Default").unwrap();
        assert!(run_in_progress(dir.path(), "Default"));
        let refused = lock_run(dir.path(), "Default").unwrap_err();
        assert_eq!(refused.code, "output_busy");
        assert!(
            !run_in_progress(dir.path(), "Other"),
            "another Profile is free"
        );
        drop(held);
        assert!(!run_in_progress(dir.path(), "Default"));
        lock_run(dir.path(), "Default").unwrap();
    }

    /// The lock file of the versions before this one, also while one of them has it.
    #[test]
    fn the_old_lock_file_stops_nobody() {
        let dir = TempDir::new("raul-lod-old-lock");
        let old = output_dir(dir.path(), "Default").with_file_name("run.lock");
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        let old = std::fs::File::create(old).unwrap();
        old.try_lock().unwrap();
        assert!(!run_in_progress(dir.path(), "Default"));
        lock_run(dir.path(), "Default").unwrap();
    }
}
