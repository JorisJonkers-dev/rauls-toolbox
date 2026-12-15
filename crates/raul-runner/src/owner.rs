// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-runner
//! Children that end with the window that started them (#989). The window records its own process id with
//! [`become_owner`]; every program the runner starts gets it in [`OWNER_ENV`], and the programs that are `raul`
//! itself call [`exit_with_owner`] first thing: a thread there checks once a second that the owner still runs and,
//! when it does not (it quit, crashed or was killed with `kill -9`), ends the process group of its own and exits. The
//! game and a job's helpers therefore never outlive the window, whatever way it went. The Toolbox forbids `unsafe`, so
//! this is a check of the owner and not `PR_SET_PDEATHSIG` or a Windows job object.

use nvbase_process::{HostProcesses, PidCheck, ProcessSource, find_pid};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

/// The environment variable that carries the owner's process id down a tree of programs.
pub const OWNER_ENV: &str = "RAUL_DIE_WITH";

/// How often a child checks that its owner runs.
const CHECK_EVERY: Duration = Duration::from_secs(1);

static OWNER: OnceLock<u32> = OnceLock::new();

/// The window calls this once at start: the programs it starts end when this process does.
pub fn become_owner() {
    let _ = OWNER.set(std::process::id());
}

/// The owner the programs started by this process are tied to: this process when it called [`become_owner`], else
/// the one it was started with.
fn owner() -> Option<u32> {
    OWNER.get().copied().or_else(inherited)
}

/// The owner this process was started with, if any.
fn inherited() -> Option<u32> {
    std::env::var(OWNER_ENV).ok()?.parse().ok()
}

/// Ties `command` to the owner, when there is one. The runner scrubs the environment, so it is set on purpose.
pub(crate) fn tie(command: &mut Command) {
    if let Some(owner) = owner() {
        command.env(OWNER_ENV, owner.to_string());
    }
}

/// Calls `gone` once `owner` does not run any more, checking every `every`. Returns the thread's handle. When the system
/// cannot say whether the owner runs, the owner counts as running: a child that ended itself on a guess would take the
/// game down with it.
pub(crate) fn watch<F>(owner: u32, every: Duration, gone: F) -> std::thread::JoinHandle<()>
where
    F: FnOnce() + Send + 'static,
{
    watch_with(HostProcesses, owner, every, gone)
}

/// [`watch`] asking `source` whether the owner runs.
fn watch_with<S, F>(source: S, owner: u32, every: Duration, gone: F) -> std::thread::JoinHandle<()>
where
    S: ProcessSource + Send + 'static,
    F: FnOnce() + Send + 'static,
{
    std::thread::spawn(move || {
        while find_pid(&source, owner) != PidCheck::NotRunning {
            std::thread::sleep(every);
        }
        gone();
    })
}

/// Ends this process and the process group it leads (the programs it started), asking first and forcing after a
/// moment.
fn end_everything() -> ! {
    let me = std::process::id();
    crate::stream::signal_group(me, false);
    std::thread::sleep(Duration::from_millis(300));
    crate::stream::signal_group(me, true);
    std::process::exit(143);
}

/// A program that is `raul` itself calls this first thing: when it was started by a window ([`OWNER_ENV`] is set), it
/// ends itself and its group when that window is gone. Does nothing otherwise.
pub fn exit_with_owner() {
    if let Some(owner) = inherited().filter(|o| *o != std::process::id()) {
        let _ = watch(owner, CHECK_EVERY, || end_everything());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Stdio;
    use std::sync::mpsc;

    #[test]
    fn the_watch_calls_back_once_the_owner_is_gone() {
        #[allow(clippy::disallowed_methods)]
        let mut owner = Command::new(if cfg!(windows) { "ping" } else { "sleep" })
            .args(if cfg!(windows) {
                vec!["-n", "60", "127.0.0.1"]
            } else {
                vec!["60"]
            })
            .stdout(Stdio::null())
            .spawn()
            .expect("an owner");
        let (tx, rx) = mpsc::channel();
        let _ = watch(owner.id(), Duration::from_millis(20), move || {
            let _ = tx.send(());
        });
        assert!(
            rx.recv_timeout(Duration::from_millis(300)).is_err(),
            "it does not call back while the owner runs"
        );
        owner.kill().expect("kill");
        owner.wait().expect("reap");
        assert!(
            rx.recv_timeout(Duration::from_secs(10)).is_ok(),
            "it calls back when the owner is gone"
        );
    }

    /// A source that answers from a script, one answer per question, and the last answer for every question after.
    struct Script(std::sync::Mutex<Vec<PidCheck>>);

    impl ProcessSource for Script {
        fn snapshot(&self) -> Option<Vec<nvbase_process::ProcessEntry>> {
            None
        }

        fn pid_state(&self, _: u32) -> PidCheck {
            let mut answers = self.0.lock().unwrap();
            if answers.len() > 1 {
                answers.remove(0)
            } else {
                answers[0]
            }
        }
    }

    #[test]
    fn an_owner_the_system_cannot_judge_counts_as_running_until_it_is_known_to_be_gone() {
        let script = Script(std::sync::Mutex::new(vec![
            PidCheck::Running,
            PidCheck::Unknown,
            PidCheck::Unknown,
            PidCheck::Running,
            PidCheck::NotRunning,
        ]));
        let (tx, rx) = mpsc::channel();
        let handle = watch_with(script, 1, Duration::from_millis(1), move || {
            let _ = tx.send(());
        });
        handle.join().unwrap();
        assert_eq!(
            rx.try_iter().count(),
            1,
            "called back once, after the last answer"
        );
    }

    #[test]
    fn a_blind_source_never_ends_the_child() {
        let (tx, rx) = mpsc::channel();
        let _ = watch_with(
            nvbase_process::FakeProcesses::blind(),
            1,
            Duration::from_millis(1),
            move || {
                let _ = tx.send(());
            },
        );
        assert!(rx.recv_timeout(Duration::from_millis(100)).is_err());
    }

    #[test]
    fn a_command_is_tied_to_the_owner_this_process_has() {
        let mut command = {
            #[allow(clippy::disallowed_methods)]
            Command::new("true")
        };
        tie(&mut command);
        let tied = command
            .get_envs()
            .find(|(k, _)| *k == OWNER_ENV)
            .and_then(|(_, v)| v)
            .map(|v| v.to_string_lossy().into_owned());
        assert_eq!(tied, owner().map(|o| o.to_string()));
    }
}
