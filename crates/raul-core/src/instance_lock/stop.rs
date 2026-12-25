// SPDX-License-Identifier: GPL-3.0-only

//! Asking the program that holds an Instance to stop, from another program.
//!
//! No process is ended from outside. Who asks leaves a file beside the lock that names the holder by its number and by
//! the mark of its start, and the holder looks for that file while it waits for the program that it started. So only a
//! program of Raul that is waiting for one can hear it, and it ends that one itself, as after Ctrl+C. A file for
//! another process, such as one that got the same number later, is for nobody.

use std::path::{Path, PathBuf};

use nvbase_files::{Atomic, OsFs};
use nvbase_process::{HostProcesses, PidCheck, ProcessSource};
use nvmod_plan::InstanceLock;
use serde::{Deserialize, Serialize};

/// The file that asks, in the folder of the Instance.
const REQUEST: [&str; 2] = [".nvmod", "stop"];

/// The process that holds an Instance, known for certain: the number and the mark of its start are those of the lock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holding {
    /// Its number.
    pub pid: u32,
    /// The mark of its start, which no later process has.
    pub mark: String,
    /// What it does, in the words of the lock.
    #[serde(skip)]
    pub command: String,
    /// When it took the lock, in seconds since the Unix epoch.
    #[serde(skip)]
    pub since: u64,
}

fn request_file(root: &Path) -> PathBuf {
    REQUEST
        .iter()
        .fold(root.to_owned(), |path, part| path.join(part))
}

/// Who holds the Instance at `root`, or None when nobody does.
///
/// # Errors
/// Somebody seems to, and this system does not say whether it is still the process that took the lock.
pub fn holding(root: &Path) -> Result<Option<Holding>, String> {
    holding_in(root, &HostProcesses)
}

/// [`holding`] with the processes of `source`.
fn holding_in(root: &Path, source: &dyn ProcessSource) -> Result<Option<Holding>, String> {
    let Some((holder, state)) = InstanceLock::holder(root, source) else {
        return Ok(None);
    };
    let pid = holder.pid;
    match (state, holder.mark, holder.doubt) {
        (PidCheck::Running, Some(mark), None) => Ok(Some(Holding {
            pid,
            mark,
            command: holder.command,
            since: holder.started,
        })),
        (_, _, Some(doubt)) => Err(format!("process {pid} took the lock; {doubt}")),
        _ => Err(format!(
            "process {pid} took the lock, and this system does not say whether that is still the same program"
        )),
    }
}

/// Asks `holding` to stop. It hears that while it waits for a program that it started.
///
/// # Errors
/// The file cannot be written.
pub fn ask(root: &Path, holding: &Holding) -> Result<(), String> {
    let file = request_file(root);
    let text = serde_json::to_string(holding).map_err(|error| error.to_string())?;
    Atomic::new()
        .write(&OsFs, &file, format!("{text}\n").as_bytes())
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Whether this process holds the Instance at `root` and was asked to stop.
#[must_use]
pub fn asked(root: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(request_file(root)) else {
        return false;
    };
    let Ok(asked) = serde_json::from_str::<Holding>(&text) else {
        return false;
    };
    // The lock has the mark that this process took it with.
    asked.pid == std::process::id()
        && InstanceLock::read(root)
            .is_some_and(|own| own.pid == asked.pid && own.mark.as_ref() == Some(&asked.mark))
}

/// Takes the request for `holding` away, once it is heard or the process is gone. Nothing else reads it, so one that
/// stays does no harm.
pub fn forget(root: &Path, holding: &Holding) {
    let file = request_file(root);
    let theirs = std::fs::read_to_string(&file)
        .ok()
        .and_then(|text| serde_json::from_str::<Holding>(&text).ok())
        .is_some_and(|asked| asked.pid == holding.pid && asked.mark == holding.mark);
    if theirs {
        let _ = std::fs::remove_file(file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance_lock::InstanceGuard;
    use nvbase_process::FakeProcesses;
    use nvdata_testkit::TempDir;
    use raul_testkit::{covers, ids};

    const GAME: &str = r#"{"pid":7,"started":100,"command":"play","mark":"early"}"#;

    /// A made-up Instance whose lock says `lock`.
    fn locked(lock: &str) -> TempDir {
        let dir = TempDir::new("raul-stop");
        std::fs::write(dir.path().join("nvmod-instance.json"), "{}\n").unwrap();
        std::fs::create_dir_all(dir.path().join(".nvmod")).unwrap();
        std::fs::write(dir.path().join(".nvmod").join("lock"), lock).unwrap();
        dir
    }

    fn raul(mark: &str) -> FakeProcesses {
        FakeProcesses::new()
            .running(7, "raul")
            .started(7, 100, mark)
    }

    #[test]
    fn the_holder_is_the_process_with_the_number_and_the_mark_of_the_lock() {
        let dir = locked(GAME);
        let holder = holding_in(dir.path(), &raul("early")).unwrap().unwrap();
        assert_eq!(
            (holder.pid, holder.command.as_str(), holder.since),
            (7, "play", 100)
        );
        // The same number, and another process: the one that took the lock is gone.
        assert_eq!(holding_in(dir.path(), &raul("late")), Ok(None));
        assert_eq!(holding_in(dir.path(), &FakeProcesses::new()), Ok(None));
    }

    #[test]
    fn a_process_that_nobody_can_be_sure_of_is_no_holder() {
        let without_mark = locked(r#"{"pid":7,"started":100,"command":"play"}"#);
        let why = holding_in(without_mark.path(), &raul("early")).unwrap_err();
        assert!(why.contains("does not say whether"), "{why}");
        // The system gives the number and not the start.
        let source = FakeProcesses::new().running(7, "raul");
        let why = holding_in(locked(GAME).path(), &source).unwrap_err();
        assert!(why.starts_with("process 7 took the lock; "), "{why}");
        assert!(holding_in(locked(GAME).path(), &FakeProcesses::blind()).is_err());
    }

    #[test]
    fn only_the_process_that_was_asked_hears_it() {
        covers(&[ids::play::launch::STOP]);
        let dir = locked(GAME);
        let game = holding_in(dir.path(), &raul("early")).unwrap().unwrap();
        ask(dir.path(), &game).unwrap();
        assert!(
            !asked(dir.path()),
            "this process is not the one of the lock"
        );

        // The lock of this process, and a request for an earlier process with its number.
        std::fs::remove_file(dir.path().join(".nvmod").join("lock")).unwrap();
        let _guard = InstanceGuard::acquire(dir.path(), "play").unwrap();
        let own = Holding {
            pid: std::process::id(),
            mark: InstanceLock::read(dir.path())
                .and_then(|own| own.mark)
                .unwrap_or_default(),
            ..game.clone()
        };
        let earlier = Holding {
            mark: "early".to_owned(),
            ..own.clone()
        };
        ask(dir.path(), &earlier).unwrap();
        assert!(!asked(dir.path()));
        forget(dir.path(), &own);
        assert!(
            request_file(dir.path()).is_file(),
            "it was for another process"
        );
        ask(dir.path(), &own).unwrap();
        assert_eq!(asked(dir.path()), !own.mark.is_empty());
        forget(dir.path(), &own);
        assert!(!request_file(dir.path()).exists());
        assert!(!asked(dir.path()));
    }
}
