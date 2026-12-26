// SPDX-License-Identifier: GPL-3.0-only
//! One run at a time on one output folder.
//!
//! A run holds a lock of the system on `<output>.lodwright-lock` until it returns. The system gives the lock back when
//! the program ends, by whatever way, so a run that was killed stops nobody and no process id has to be judged. The
//! lock itself says nothing about who has it. That is in a second small file, which is for the message only: it decides
//! nothing.
//!
//! A program that does more with the folder than one run takes the lock itself and hands it to the run
//! ([`crate::generate_holding`]), so that there is one lock and not two.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nvbase_files::{Atomic, OsFs, SystemLock};
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::generate::resolve;
use crate::staging::{sibling, target_of};

/// How long a run waits for the lock. Whoever asks whether a run goes ([`RunLock::is_held`]) has it for a moment, and that
/// is no other run.
const A_MOMENT: Duration = Duration::from_millis(60);

/// What the name of the lock ends with, after the name of the output folder.
const LOCK: &str = ".lodwright-lock";
/// The same for the file that says who has it.
const HOLDER: &str = ".lodwright-holder";

/// Who holds the lock, for the message to the next one.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Holder {
    /// The process id.
    pid: u32,
    /// When the run started, in seconds since the Unix epoch.
    started: u64,
}

/// The lock of an output folder. Dropping it lets the next run in.
#[derive(Debug)]
pub struct RunLock {
    /// The output folder that it is for, with every link followed.
    of: PathBuf,
    holder: PathBuf,
    _lock: SystemLock,
}

impl RunLock {
    /// Takes the lock of the output folder `out`, which need not be there yet. The folder above it is made.
    ///
    /// # Errors
    /// `output_busy` when another run has it, and `output_failed` when the lock cannot be taken at all.
    pub fn take(out: &Path) -> Result<RunLock, Error> {
        RunLock::take_at(&target_of(out))
    }

    /// Whether a run has the lock of the output folder `out` now. It makes no file.
    #[must_use]
    pub fn is_held(out: &Path) -> bool {
        let lock = sibling(&target_of(out), LOCK);
        // the file is there while the lock is held, and after a crash
        lock.is_file() && matches!(SystemLock::take_within(&lock, A_MOMENT), Ok(None))
    }

    /// [`RunLock::take`], for a folder whose links are resolved.
    pub(crate) fn take_at(out: &Path) -> Result<RunLock, Error> {
        let failed = |e: &std::io::Error| {
            Error::new(
                "output_failed",
                "cannot take the lock of the output folder, which keeps a second run out of it",
            )
            .with_detail(e.to_string())
        };
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| failed(&e))?;
        }
        let holder = sibling(out, HOLDER);
        let lock =
            SystemLock::take_within(&sibling(out, LOCK), A_MOMENT).map_err(|e| failed(&e))?;
        let Some(lock) = lock else {
            let who = std::fs::read(&holder)
                .ok()
                .and_then(|text| serde_json::from_slice(&text).ok());
            return Err(busy(who.as_ref(), now()));
        };
        let me = Holder {
            pid: std::process::id(),
            started: now(),
        };
        // The lock counts, not this file. What is left of an earlier holder goes, so that it is never named.
        let _ = std::fs::remove_file(&holder);
        if let Ok(text) = serde_json::to_vec(&me) {
            let _ = Atomic::new().unsynced().write(&OsFs, &holder, &text);
        }
        Ok(RunLock {
            of: resolve(out),
            holder,
            _lock: lock,
        })
    }

    /// Refuses this lock when it is not the one of the output folder `out`, whose links are resolved.
    ///
    /// # Errors
    /// `lock_elsewhere`.
    pub(crate) fn check(&self, out: &Path) -> Result<(), Error> {
        if resolve(out) == self.of {
            return Ok(());
        }
        Err(Error::new(
            "lock_elsewhere",
            "the lock that was handed to this run is the one of another output folder",
        )
        .with_detail(format!(
            "it is for {}, and the run writes to {}",
            self.of.display(),
            out.display()
        )))
    }
}

impl Drop for RunLock {
    fn drop(&mut self) {
        // While the lock is still held, so that it is not the file of the next holder.
        let _ = std::fs::remove_file(&self.holder);
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The refusal at the time `now`, with what is known of the run that has the lock.
fn busy(who: Option<&Holder>, now: u64) -> Error {
    let known = who.map_or_else(String::new, |who| {
        let since = match now.saturating_sub(who.started) / 60 {
            0 => "less than a minute ago".to_owned(),
            1 => "1 minute ago".to_owned(),
            minutes => format!("{minutes} minutes ago"),
        };
        format!(" (process {}, started {since})", who.pid)
    });
    Error::new(
        "output_busy",
        format!(
            "another run is making the LOD of this output folder{known}: let it finish or stop it, then run again"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::{Holder, RunLock, busy};
    use crate::staging::sibling;
    use lodwright_testkit::{covers, ids};
    use std::path::PathBuf;

    fn out(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("lodwright-lock-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("new").join("out")
    }

    #[test]
    fn a_second_run_is_refused_with_the_process_that_holds_the_folder() {
        covers(&[ids::generate::staging::RUN_LOCK]);
        let out = out("held");
        let first = RunLock::take(&out).unwrap();
        let refused = RunLock::take(&out).unwrap_err();
        assert_eq!(refused.code, "output_busy");
        let me = format!(
            "(process {}, started less than a minute ago)",
            std::process::id()
        );
        assert!(refused.summary.contains(&me), "{}", refused.summary);
        drop(first);
        let next = RunLock::take(&out).unwrap();
        drop(next);
        let left: Vec<_> = std::fs::read_dir(out.parent().unwrap()).unwrap().collect();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn two_output_folders_do_not_keep_each_other_out() {
        let (a, b) = (out("a"), out("b"));
        let held = RunLock::take(&a).unwrap();
        assert!(RunLock::take(&b).is_ok());
        drop(held);
    }

    #[test]
    fn whoever_asks_is_told_whether_a_run_goes_and_leaves_no_file() {
        covers(&[ids::generate::staging::RUN_LOCK]);
        let out = out("asked");
        assert!(!RunLock::is_held(&out));
        assert!(!out.parent().unwrap().exists(), "asking made a folder");
        let held = RunLock::take(&out).unwrap();
        assert!(RunLock::is_held(&out));
        assert!(!RunLock::is_held(&out.with_file_name("other")));
        drop(held);
        assert!(!RunLock::is_held(&out));
        // what a crash leaves
        std::fs::write(sibling(&out, ".lodwright-lock"), b"").unwrap();
        assert!(!RunLock::is_held(&out));
    }

    #[test]
    fn the_files_of_a_run_that_was_killed_stop_nobody() {
        covers(&[ids::generate::staging::RUN_LOCK]);
        let out = out("killed");
        std::fs::create_dir_all(out.parent().unwrap()).unwrap();
        std::fs::write(sibling(&out, ".lodwright-lock"), b"").unwrap();
        // the number of a process that runs: this one. It does not hold the lock, so it does not count
        let dead = format!(r#"{{"pid":{},"started":1}}"#, std::process::id());
        std::fs::write(sibling(&out, ".lodwright-holder"), dead).unwrap();
        let held = RunLock::take(&out).unwrap();
        let refused = RunLock::take(&out).unwrap_err();
        assert!(refused.summary.contains("less than a minute"));
        drop(held);
    }

    #[test]
    fn a_folder_that_cannot_be_locked_is_an_error_of_its_own() {
        let out = out("no-folder");
        std::fs::create_dir_all(out.parent().unwrap().parent().unwrap()).unwrap();
        // a file stands where the folder of the output should be
        std::fs::write(out.parent().unwrap(), b"").unwrap();
        assert_eq!(RunLock::take(&out).unwrap_err().code, "output_failed");
    }

    #[test]
    fn the_refusal_says_how_long_the_other_run_goes_and_nothing_when_nobody_knows() {
        let who = Holder {
            pid: 42,
            started: 1000,
        };
        let text = |now| busy(Some(&who), now).summary;
        assert!(text(1059).contains("(process 42, started less than a minute ago)"));
        assert!(text(1060).contains("started 1 minute ago"));
        assert!(text(1000 + 7200).contains("started 120 minutes ago"));
        // the clock was set back
        assert!(text(10).contains("less than a minute"));
        assert_eq!(
            busy(None, 0).summary,
            "another run is making the LOD of this output folder: let it finish or stop it, then run again"
        );
    }
}
