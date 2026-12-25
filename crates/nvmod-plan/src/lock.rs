// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-run
//! The Instance lock: `.nvmod/lock` holds the pid, start time and command of whoever may change the Instance,
//! so the Staging tree cannot be rebuilt while a program runs through it. A lock whose pid is gone is taken over.
//!
//! The system gives a pid to another program after a while, and a program that got the number of a dead holder does not
//! hold its lock. So the file also has the mark of the holder's process ([`nvbase_process::Started`]), which no later
//! process has. A lock of an older version has no mark: there a process that started well after the lock was written is
//! another one. Where the system does not say when a process started, the lock stays, and the message says what to do.
//!
//! `raul run` hands the lock to the program it started: the file then names the program's pid and stays until
//! that process ends, which is how a detached run keeps the tree safe after `nvmod` itself has exited.

use nvbase_files::SystemLock;
use nvbase_process::{
    HostProcesses, PidCheck, ProcessCheck, ProcessSource, find_named, find_pid, name_of_pid,
};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How many seconds a process may seem to have started after it took the lock: both times are rounded, and the clock may
/// have been set in between.
const SLACK: u64 = 60;

/// How long one program waits for another that is taking the lock at the same moment. That takes a moment only.
const PATIENCE: Duration = Duration::from_secs(5);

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
    /// The mark of its process; a lock of an older version has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<String>,
    /// Why nobody can say whether this is still the holder, and what to do then; not in the file.
    #[serde(skip)]
    pub doubt: Option<String>,
}

/// What to say when a process has the number of the holder and the system does not say since when: it may be another
/// program.
fn doubt(program: Option<String>, file: &Path) -> String {
    let now = match program {
        Some(program) => format!("its number belongs to `{program}` now"),
        None => "a program has its number now".to_owned(),
    };
    format!(
        "{now}, and this system does not say whether that is still the same one; when neither the game nor a program that \
         changes this Instance runs, it is safe to delete {}",
        file.display()
    )
}

impl Holder {
    /// The process `pid`, which does `command` from now on.
    fn new(pid: u32, command: &str, source: &dyn ProcessSource) -> Holder {
        Holder {
            pid,
            started: now(),
            command: command.to_owned(),
            mark: source.started(pid).map(|started| started.mark),
            doubt: None,
        }
    }

    /// Whether the holder still runs, as `source` says. A process that has its number and is not it does not count.
    fn state(&self, source: &dyn ProcessSource) -> PidCheck {
        let state = find_pid(source, self.pid);
        let another = |now: nvbase_process::Started| match &self.mark {
            Some(mark) => *mark != now.mark,
            None => now.at > self.started.saturating_add(SLACK),
        };
        if state == PidCheck::Running && source.started(self.pid).is_some_and(another) {
            return PidCheck::NotRunning;
        }
        state
    }
}

impl fmt::Display for Holder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "pid {} (`{}`, started at Unix time {})",
            self.pid, self.command, self.started
        )?;
        match &self.doubt {
            Some(doubt) => write!(f, "; {doubt}"),
            None => Ok(()),
        }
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

/// Whether the file is not there: its holder let go a moment ago.
fn is_gone(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::NotFound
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

    /// The holder of the lock at `root`, as far as it may still run: `None` when nobody holds it, or its process is gone.
    /// The check is [`PidCheck::Unknown`] when the system cannot say; a guard of a write takes that for running.
    #[must_use]
    pub fn holder(root: &Path, source: &dyn ProcessSource) -> Option<(Holder, PidCheck)> {
        let mut holder = InstanceLock::read(root)?;
        let state = holder.state(source);
        if state == PidCheck::Running
            && holder.pid != std::process::id()
            && source.started(holder.pid).is_none()
        {
            let program = name_of_pid(source, holder.pid);
            holder.doubt = Some(doubt(program, &root.join(LOCK_FILE)));
        }
        (state != PidCheck::NotRunning).then_some((holder, state))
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
        let me = Holder::new(std::process::id(), command, source);
        // One program at a time judges a lock and takes it: of two that find the same dead lock, the second would remove
        // the one that the first has just taken. A holder that lets go removes the folder, as long as this is not in it.
        let turn = path.with_extension("turn");
        let mut tries = 0..100;
        let turn = loop {
            fs::create_dir_all(dir).map_err(io)?;
            match SystemLock::take_within(&turn, PATIENCE) {
                Err(e) if is_gone(&e) && tries.next().is_some() => {}
                turn => break turn.map_err(io)?,
            }
        };
        if turn.is_none() {
            return Err(LockError::Io(format!(
                "another program is taking {} for {} seconds now; try again",
                path.display(),
                PATIENCE.as_secs()
            )));
        }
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
                    let text = match fs::read_to_string(&path) {
                        Err(e) if is_gone(&e) => continue,
                        text => text.map_err(io)?,
                    };
                    let Ok(holder) = serde_json::from_str::<Holder>(&text) else {
                        return Err(LockError::Io(format!(
                            "{} is not a lock nvmod wrote; remove it if no program is running",
                            path.display()
                        )));
                    };
                    if let Some((holder, _)) = InstanceLock::holder(root, source) {
                        return Err(LockError::Held(holder));
                    }
                    match fs::remove_file(&path) {
                        Err(e) if is_gone(&e) => continue,
                        removed => removed.map_err(io)?,
                    }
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
        let holder = Holder::new(pid, command, &HostProcesses);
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

    #[cfg(unix)]
    #[test]
    fn a_dead_lock_that_cannot_be_removed_is_reported_with_the_reason_of_the_system() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new("lock-stuck");
        write_lock(&dir, 4242);
        let folder = dir.path().join(".nvmod");
        fs::write(folder.join("lock.turn"), "").unwrap();
        let may = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
        may(0o555);
        let refused = InstanceLock::acquire_with(dir.path(), "stage", &FakeProcesses::new());
        may(0o755);
        // For an administrator the folder is not closed, and the lock is then taken.
        if let Err(refused) = refused {
            let why = refused.to_string();
            let file = dir.path().join(LOCK_FILE).display().to_string();
            assert!(why.contains(&file) && why.contains("os error"), "{why}");
        }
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

    #[test]
    fn a_stranger_with_the_number_of_a_dead_holder_does_not_hold_the_lock() {
        // The lock of an older version: it was written in second 1, and the process of now started an hour later.
        let dir = TempDir::new("lock-stranger");
        write_lock(&dir, 4242);
        let later = FakeProcesses::new()
            .running(4242, "browser")
            .started(4242, 3600, "x");
        assert_eq!(InstanceLock::holder(dir.path(), &later), None);
        let lock = InstanceLock::acquire_with(dir.path(), "stage", &later).unwrap();
        assert_eq!(lock.took_over.as_ref().unwrap().pid, 4242);
        // The holder itself started before it wrote the lock, or a moment later by a clock that was set.
        for at in [0, 1, 30] {
            let dir = TempDir::new("lock-itself");
            write_lock(&dir, 4242);
            let itself = FakeProcesses::new()
                .running(4242, "game")
                .started(4242, at, "x");
            let refused = InstanceLock::acquire_with(dir.path(), "stage", &itself);
            assert!(matches!(refused, Err(LockError::Held(_))), "{at}");
        }
    }

    #[test]
    fn a_lock_knows_its_process_by_the_mark_whatever_the_clock_says() {
        let dir = TempDir::new("lock-mark");
        let mut lock = InstanceLock::acquire(dir.path(), "run x").unwrap();
        lock.hand_over(std::process::id(), "run x (program)")
            .unwrap();
        drop(lock);
        let held = InstanceLock::read(dir.path()).unwrap();
        let mark = held.mark.expect("this system says when a process started");
        let me = |at, mark: &str| {
            FakeProcesses::new()
                .running(held.pid, "game")
                .started(held.pid, at, mark)
        };
        assert!(InstanceLock::holder(dir.path(), &me(u64::MAX, &mark)).is_some());
        assert_eq!(InstanceLock::holder(dir.path(), &me(0, "another")), None);
    }

    #[test]
    fn a_holder_that_may_be_a_stranger_is_named_with_the_lock_file() {
        let dir = TempDir::new("lock-doubt");
        write_lock(&dir, 4242);
        let source = FakeProcesses::new().running(4242, "service.exe");
        let refused = InstanceLock::acquire_with(dir.path(), "stage", &source).unwrap_err();
        let said = refused.to_string();
        let file = dir.path().join(LOCK_FILE).display().to_string();
        assert!(
            said.contains("`service.exe`") && said.contains(&file),
            "{said}"
        );
        assert!(said.contains("safe to delete"), "{said}");
    }

    #[test]
    fn two_programs_that_find_the_same_dead_lock_do_not_both_take_it() {
        /// Says that the holder is gone, and lets a second program take the lock while the first one asks.
        struct Meanwhile<'a>(&'a Path, std::cell::Cell<bool>);
        impl ProcessSource for Meanwhile<'_> {
            fn snapshot(&self) -> Option<Vec<nvbase_process::ProcessEntry>> {
                Some(Vec::new())
            }

            fn pid_state(&self, _: u32) -> PidCheck {
                let turn = self.0.join(LOCK_FILE).with_extension("turn");
                self.1.set(SystemLock::try_take(&turn).unwrap().is_none());
                PidCheck::NotRunning
            }
        }
        let dir = TempDir::new("lock-two");
        write_lock(&dir, 4242);
        let source = Meanwhile(dir.path(), false.into());
        let _lock = InstanceLock::acquire_with(dir.path(), "stage", &source).unwrap();
        assert!(source.1.get(), "the second one cannot take its turn");
    }

    /// Lets the holder let go when something is asked: its file goes, and the folder when it is empty then.
    struct LetsGo<'a> {
        root: &'a Path,
        /// When this process is asked about, before it takes its turn. Else when the holder is.
        before_the_turn: bool,
    }

    impl LetsGo<'_> {
        fn let_go(&self) {
            let file = self.root.join(LOCK_FILE);
            let _ = fs::remove_file(&file);
            let _ = fs::remove_dir(file.parent().unwrap());
        }
    }

    impl ProcessSource for LetsGo<'_> {
        fn snapshot(&self) -> Option<Vec<nvbase_process::ProcessEntry>> {
            if !self.before_the_turn {
                self.let_go();
            }
            Some(Vec::new())
        }

        fn started(&self, _: u32) -> Option<nvbase_process::Started> {
            if self.before_the_turn {
                self.let_go();
            }
            None
        }
    }

    #[test]
    fn a_holder_that_lets_go_at_that_moment_is_no_error() {
        for before_the_turn in [true, false] {
            let dir = TempDir::new("lock-let-go");
            write_lock(&dir, 4242);
            let source = LetsGo {
                root: dir.path(),
                before_the_turn,
            };
            let mine = InstanceLock::acquire_with(dir.path(), "stage", &source).unwrap();
            assert_eq!(mine.took_over, None, "nobody held it any more");
            assert_eq!(InstanceLock::read(dir.path()).unwrap().command, "stage");
        }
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
