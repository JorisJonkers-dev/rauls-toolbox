// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-run
//! The Instance lock: `.nvmod/lock` holds the pid, start time and command of whoever may change the Instance,
//! so the Staging tree cannot be rebuilt while a program runs through it. A lock whose pid is gone is taken over.
//!
//! `nvmod run` hands the lock to the program it started: the file then names the program's pid and stays until
//! that process ends, which is how a detached run keeps the tree safe after `nvmod` itself has exited.

use nvbase_process::{HostProcesses, PidCheck, ProcessCheck, ProcessSource, find_named, find_pid};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The lock file, relative to the Instance folder.
pub const LOCK_FILE: &str = ".nvmod/lock";

/// Who holds the lock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holder {
    /// The process id.
    pub pid: u32,
    /// When the holder started, in seconds since the Unix epoch.
    pub started: u64,
    /// What it is doing, such as `run Fallout Launcher` or `stage`.
    pub command: String,
}

impl fmt::Display for Holder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "pid {} (`{}`, started at Unix time {})",
            self.pid, self.command, self.started
        )
    }
}

/// Why the lock was not taken.
#[derive(Debug, PartialEq, Eq)]
pub enum LockError {
    /// A live process holds it (exit code 2).
    Held(Holder),
    /// The lock file could not be handled.
    Io(String),
}

impl fmt::Display for LockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LockError::Held(h) => write!(f, "the Instance is in use by {h}"),
            LockError::Io(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for LockError {}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A held lock. Dropping it removes the file unless the lock was handed to another process.
#[derive(Debug)]
pub struct InstanceLock {
    path: PathBuf,
    owned: bool,
    made_dir: bool,
    /// The dead holder this lock replaced, for an info line.
    pub took_over: Option<Holder>,
}

fn write_new(path: &Path, holder: &Holder) -> std::io::Result<()> {
    let text = serde_json::to_string(holder).unwrap_or_default();
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(format!("{text}\n").as_bytes())
}

impl InstanceLock {
    /// The holder named in the lock file, when there is a readable one (alive or not).
    #[must_use]
    pub fn read(root: &Path) -> Option<Holder> {
        serde_json::from_str(&fs::read_to_string(root.join(LOCK_FILE)).ok()?).ok()
    }

    /// Take the lock of the Instance at `root` for `command`.
    ///
    /// # Errors
    /// `Held` when a live process holds it, or when the system cannot say whether the holder still runs (a lock is
    /// never taken over by guesswork); `Io` when the file cannot be written or an unreadable lock file stands in
    /// the way.
    pub fn acquire(root: &Path, command: &str) -> Result<InstanceLock, LockError> {
        InstanceLock::acquire_with(root, command, &HostProcesses)
    }

    /// [`InstanceLock::acquire`] with the process list `source` asked about the holder.
    ///
    /// # Errors
    /// As [`InstanceLock::acquire`].
    pub fn acquire_with(
        root: &Path,
        command: &str,
        source: &dyn ProcessSource,
    ) -> Result<InstanceLock, LockError> {
        let path = root.join(LOCK_FILE);
        let io = |e: std::io::Error| LockError::Io(format!("{}: {e}", path.display()));
        let dir = path.parent().unwrap_or(root);
        let made_dir = !dir.exists();
        fs::create_dir_all(dir).map_err(io)?;
        let me = Holder {
            pid: std::process::id(),
            started: now(),
            command: command.to_owned(),
        };
        let mut took_over = None;
        for _ in 0..3 {
            match write_new(&path, &me) {
                Ok(()) => {
                    return Ok(InstanceLock {
                        path,
                        owned: true,
                        made_dir,
                        took_over,
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let text = fs::read_to_string(&path).map_err(io)?;
                    let Ok(holder) = serde_json::from_str::<Holder>(&text) else {
                        return Err(LockError::Io(format!(
                            "{} is not a lock nvmod wrote; remove it if no program is running",
                            path.display()
                        )));
                    };
                    if find_pid(source, holder.pid) != PidCheck::NotRunning {
                        return Err(LockError::Held(holder));
                    }
                    fs::remove_file(&path).map_err(io)?;
                    took_over = Some(holder);
                }
                Err(e) => return Err(io(e)),
            }
        }
        Err(LockError::Io(format!(
            "{} keeps changing; try again",
            path.display()
        )))
    }

    /// Name `pid` (the program that was started) as the holder and stop owning the file: it stays until that
    /// process ends, then counts as stale.
    ///
    /// # Errors
    /// `Io` when the file cannot be rewritten; the lock is then still ours.
    pub fn hand_over(&mut self, pid: u32, command: &str) -> Result<(), LockError> {
        let io = |e: std::io::Error| LockError::Io(format!("{}: {e}", self.path.display()));
        let holder = Holder {
            pid,
            started: now(),
            command: command.to_owned(),
        };
        let temp = self.path.with_extension("tmp");
        fs::write(
            &temp,
            format!("{}\n", serde_json::to_string(&holder).unwrap_or_default()),
        )
        .map_err(io)?;
        fs::rename(&temp, &self.path).map_err(|e| {
            let _ = fs::remove_file(&temp);
            io(e)
        })?;
        self.owned = false;
        self.made_dir = false;
        Ok(())
    }
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        if self.owned {
            let _ = fs::remove_file(&self.path);
            if self.made_dir {
                // Only when empty: a command that wrote more into `.nvmod` keeps it.
                let _ = self.path.parent().map(fs::remove_dir);
            }
        }
    }
}

/// The environment variable that replaces the host's process list with a folder laid out like `/proc`, so a test can
/// name processes without starting any and without seeing the host's.
pub const PROC_DIR_VAR: &str = "NVMOD_PROC_DIR";

/// The processes nvmod looks at: this machine's, or the folder `NVMOD_PROC_DIR` names.
#[must_use]
pub fn host_processes() -> Box<dyn ProcessSource> {
    nvbase_process::source_from_env(PROC_DIR_VAR)
}

/// The Mod Organizer 2 check: `ModOrganizer.exe` plus the comma separated names in `NVMOD_MO2_PROCESSES`, looked up
/// in `source`. The answer can be [`ProcessCheck::Unknown`]; a caller that guards a write never takes it for
/// "not running".
#[must_use]
pub fn mo2_check(source: &dyn ProcessSource) -> ProcessCheck {
    let mut names = vec!["ModOrganizer.exe".to_owned()];
    if let Ok(extra) = std::env::var("NVMOD_MO2_PROCESSES") {
        names.extend(
            extra
                .split(',')
                .map(|n| n.trim().to_owned())
                .filter(|n| !n.is_empty()),
        );
    }
    find_named(source, &names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_process::FakeProcesses;
    use nvdata_testkit::TempDir;

    #[test]
    fn the_mo2_check_asks_for_the_manager_and_hands_the_answer_on() {
        let running = FakeProcesses::new().running(7, "ModOrganizer.exe");
        assert_eq!(
            mo2_check(&running),
            ProcessCheck::Running("modorganizer.exe".to_owned())
        );
        assert_eq!(
            mo2_check(&FakeProcesses::new().running(7, "bash")),
            ProcessCheck::NotRunning
        );
        assert_eq!(mo2_check(&FakeProcesses::blind()), ProcessCheck::Unknown);
    }

    #[test]
    fn a_named_process_folder_is_the_source_when_the_variable_is_set() {
        let dir = TempDir::new("proc-host");
        let entry = dir.path().join("11");
        fs::create_dir_all(&entry).unwrap();
        fs::write(entry.join("comm"), "ModOrganizer.exe\n").unwrap();
        fs::write(entry.join("stat"), "11 (ModOrganizer.exe) S 1 1 1").unwrap();
        let folder = nvbase_process::ProcFolder::new(dir.path());
        assert_eq!(
            mo2_check(&folder),
            ProcessCheck::Running("modorganizer.exe".to_owned())
        );
        let empty = TempDir::new("proc-host-empty");
        assert_eq!(
            mo2_check(&nvbase_process::ProcFolder::new(empty.path())),
            ProcessCheck::NotRunning
        );
    }

    #[test]
    fn a_second_acquire_names_the_holder_and_release_frees_it() {
        let dir = TempDir::new("lock");
        let first = InstanceLock::acquire(dir.path(), "stage").unwrap();
        match InstanceLock::acquire(dir.path(), "run x") {
            Err(LockError::Held(h)) => {
                assert_eq!((h.pid, h.command.as_str()), (std::process::id(), "stage"));
            }
            other => panic!("{other:?}"),
        }
        drop(first);
        assert!(!dir.path().join(".nvmod").exists());
        assert!(InstanceLock::acquire(dir.path(), "run x").is_ok());
    }

    #[test]
    fn a_dead_pid_is_taken_over() {
        let dir = TempDir::new("lock-dead");
        fs::create_dir_all(dir.path().join(".nvmod")).unwrap();
        // A pid above any pid_max has never been alive.
        fs::write(
            dir.path().join(LOCK_FILE),
            r#"{"pid":4294967290,"started":1,"command":"run gone"}"#,
        )
        .unwrap();
        let lock = InstanceLock::acquire(dir.path(), "stage").unwrap();
        assert_eq!(lock.took_over.as_ref().unwrap().command, "run gone");
        assert_eq!(InstanceLock::read(dir.path()).unwrap().command, "stage");
    }

    fn write_lock(dir: &TempDir, pid: u32) {
        fs::create_dir_all(dir.path().join(".nvmod")).unwrap();
        fs::write(
            dir.path().join(LOCK_FILE),
            format!(r#"{{"pid":{pid},"started":1,"command":"run other"}}"#),
        )
        .unwrap();
    }

    #[test]
    fn a_holder_that_the_source_lists_keeps_the_lock() {
        let dir = TempDir::new("lock-alive");
        write_lock(&dir, 4242);
        let source = FakeProcesses::new().running(4242, "game");
        match InstanceLock::acquire_with(dir.path(), "stage", &source) {
            Err(LockError::Held(h)) => assert_eq!(h.pid, 4242),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_holder_that_the_source_does_not_list_loses_the_lock() {
        let dir = TempDir::new("lock-gone");
        write_lock(&dir, 4242);
        let lock =
            InstanceLock::acquire_with(dir.path(), "stage", &FakeProcesses::new().running(1, "x"))
                .unwrap();
        assert_eq!(lock.took_over.as_ref().unwrap().pid, 4242);
    }

    // The system cannot say whether the holder runs: the lock is kept rather than taken over by guesswork.
    #[test]
    fn a_holder_the_system_cannot_judge_keeps_the_lock() {
        let dir = TempDir::new("lock-unknown");
        write_lock(&dir, 4242);
        assert!(matches!(
            InstanceLock::acquire_with(dir.path(), "stage", &FakeProcesses::blind()),
            Err(LockError::Held(_))
        ));
        assert_eq!(InstanceLock::read(dir.path()).unwrap().pid, 4242);
    }

    #[test]
    fn a_hand_over_keeps_the_file_and_names_the_new_pid() {
        let dir = TempDir::new("lock-hand");
        let mut lock = InstanceLock::acquire(dir.path(), "run x").unwrap();
        lock.hand_over(1, "run x (program)").unwrap();
        drop(lock);
        assert_eq!(InstanceLock::read(dir.path()).unwrap().pid, 1);
    }

    #[test]
    fn a_file_that_is_not_a_lock_is_not_overwritten() {
        let dir = TempDir::new("lock-junk");
        fs::create_dir_all(dir.path().join(".nvmod")).unwrap();
        fs::write(dir.path().join(LOCK_FILE), "junk").unwrap();
        assert!(matches!(
            InstanceLock::acquire(dir.path(), "stage"),
            Err(LockError::Io(_))
        ));
        assert_eq!(
            fs::read_to_string(dir.path().join(LOCK_FILE)).unwrap(),
            "junk"
        );
    }
}
