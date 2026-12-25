// SPDX-License-Identifier: GPL-3.0-only
//! The processes of this machine. Linux reads `/proc`; macOS and Windows read the system's process list through
//! `sysinfo` (a safe API); on a platform with neither, every answer is "unknown". A single process id is asked of the
//! system itself where it can say: `/proc` and signal 0 on Linux, signal 0 on macOS, the process list on Windows.

use crate::check::{PidCheck, ProcessEntry, ProcessSource, Started};
use crate::folder::ProcFolder;

/// The running programs of this machine.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostProcesses;

impl ProcessSource for HostProcesses {
    fn snapshot(&self) -> Option<Vec<ProcessEntry>> {
        platform::snapshot()
    }

    fn pid_state(&self, pid: u32) -> PidCheck {
        // Pid 0 is never a program that was started. On Unix a pid above `i32::MAX` is none either: as an `i32` it
        // would be negative, which `kill(2)` reads as a process group.
        if pid == 0 || (cfg!(unix) && i32::try_from(pid).is_err()) {
            return PidCheck::NotRunning;
        }
        platform::pid_state(pid)
    }

    fn started(&self, pid: u32) -> Option<Started> {
        platform::started(pid)
    }
}

/// The source a program uses: the processes listed in the folder that the environment variable `var` names (laid out
/// like `/proc`, for tests that must not see the host's processes and need none started), else this machine's.
#[must_use]
pub fn source_from_env(var: &str) -> Box<dyn ProcessSource> {
    match std::env::var_os(var) {
        Some(folder) => Box::new(ProcFolder::new(folder)),
        None => Box::new(HostProcesses),
    }
}

/// A list that lacks this very process cannot be complete, and says nothing about the others.
fn complete(list: Vec<ProcessEntry>) -> Option<Vec<ProcessEntry>> {
    let me = std::process::id();
    list.iter().any(|e| e.pid == me).then_some(list)
}

/// `kill(pid, 0)`: no such process is gone; success, or a process that may not be signalled, is running; any other
/// answer says nothing.
#[cfg(unix)]
fn signal_state(pid: u32) -> PidCheck {
    use nix::errno::Errno;
    use nix::sys::signal::kill;
    use nix::unistd::Pid;
    let Ok(raw) = i32::try_from(pid) else {
        return PidCheck::NotRunning;
    };
    match kill(Pid::from_raw(raw), None) {
        Ok(()) | Err(Errno::EPERM) => PidCheck::Running,
        Err(Errno::ESRCH) => PidCheck::NotRunning,
        Err(_) => PidCheck::Unknown,
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{PidCheck, ProcFolder, ProcessEntry, Started, complete, signal_state};
    use crate::check::{ProcessSource, status_state};

    pub(super) fn snapshot() -> Option<Vec<ProcessEntry>> {
        complete(ProcFolder::new("/proc").snapshot()?)
    }

    /// `/proc/<pid>/status` names the state, and a zombie counts as gone. No readable entry means gone, or hidden because
    /// `/proc` is mounted with `hidepid` (which also reads as not found): the kernel tells the two apart.
    pub(super) fn pid_state(pid: u32) -> PidCheck {
        // As bytes, because the file holds the name of the program, which need not be text.
        match std::fs::read(format!("/proc/{pid}/status")) {
            Ok(status) => status_state(&String::from_utf8_lossy(&status), pid),
            Err(_) => signal_state(pid),
        }
    }

    pub(super) fn started(pid: u32) -> Option<Started> {
        ProcFolder::new("/proc").started(pid)
    }
}

#[cfg(target_os = "macos")]
mod platform {
    pub(super) use super::listed::started;
    use super::{PidCheck, ProcessEntry, signal_state};

    pub(super) fn snapshot() -> Option<Vec<ProcessEntry>> {
        super::listed::snapshot()
    }

    /// Signal 0: a process that exists is running, also when it belongs to another user or is a zombie that its parent
    /// has not reaped yet.
    pub(super) fn pid_state(pid: u32) -> PidCheck {
        signal_state(pid)
    }
}

#[cfg(windows)]
mod platform {
    pub(super) use super::listed::started;
    use super::{PidCheck, ProcessEntry, listed_state};
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

    pub(super) fn snapshot() -> Option<Vec<ProcessEntry>> {
        super::listed::snapshot()
    }

    /// The process list names every process, also one this user may not open. This process is asked for too: a list
    /// without it could not be read, and says nothing.
    pub(super) fn pid_state(pid: u32) -> PidCheck {
        let (asked, me) = (Pid::from_u32(pid), Pid::from_u32(std::process::id()));
        let Ok(mut system) = System::new() else {
            return PidCheck::Unknown;
        };
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[asked, me]),
            true,
            ProcessRefreshKind::nothing(),
        );
        listed_state(
            system.process(asked).is_some(),
            system.process(me).is_some(),
        )
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod platform {
    use super::{PidCheck, ProcessEntry, Started};

    pub(super) fn snapshot() -> Option<Vec<ProcessEntry>> {
        None
    }

    pub(super) fn started(_: u32) -> Option<Started> {
        None
    }

    pub(super) fn pid_state(_: u32) -> PidCheck {
        PidCheck::Unknown
    }
}

/// What a process list says about a pid, from whether it holds the pid and whether it holds this process.
#[cfg(any(windows, test))]
fn listed_state(asked: bool, me: bool) -> PidCheck {
    match (asked, me) {
        (true, _) => PidCheck::Running,
        (false, true) => PidCheck::NotRunning,
        (false, false) => PidCheck::Unknown,
    }
}

/// The process list of `sysinfo`, for the platforms without `/proc`.
#[cfg(any(target_os = "macos", windows))]
mod listed {
    use super::{ProcessEntry, Started, complete};
    use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System};

    /// The system keeps the time that its clock showed when the process started, so the time is a mark too. It is zero
    /// for a process that this user may not ask about.
    pub(super) fn started(pid: u32) -> Option<Started> {
        let asked = Pid::from_u32(pid);
        let mut system = System::new().ok()?;
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[asked]),
            true,
            ProcessRefreshKind::nothing(),
        );
        let at = system.process(asked)?.start_time();
        (at != 0).then(|| Started {
            at,
            mark: at.to_string(),
        })
    }

    pub(super) fn snapshot() -> Option<Vec<ProcessEntry>> {
        let mut system = System::new().ok()?;
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        complete(
            system
                .processes()
                .iter()
                .map(|(pid, process)| ProcessEntry {
                    pid: pid.as_u32(),
                    name: process.name().to_string_lossy().into_owned(),
                    program: None,
                    zombie: process.status() == ProcessStatus::Zombie,
                    truncated: false,
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::{ProcessCheck, find_named, find_pid};

    #[test]
    fn a_list_without_this_process_is_not_a_list() {
        let entry = |pid| ProcessEntry {
            pid,
            name: "x".to_owned(),
            program: None,
            zombie: false,
            truncated: false,
        };
        assert_eq!(complete(vec![entry(1)]), None);
        assert_eq!(complete(Vec::new()), None);
        let with_me = vec![entry(1), entry(std::process::id())];
        assert_eq!(complete(with_me.clone()), Some(with_me));
    }

    #[test]
    fn a_process_list_that_lacks_this_process_never_says_a_pid_is_gone() {
        assert_eq!(listed_state(true, true), PidCheck::Running);
        assert_eq!(listed_state(true, false), PidCheck::Running);
        assert_eq!(listed_state(false, true), PidCheck::NotRunning);
        assert_eq!(listed_state(false, false), PidCheck::Unknown);
    }

    #[test]
    fn this_process_runs_and_impossible_pids_do_not() {
        let host = HostProcesses;
        assert_eq!(host.pid_state(std::process::id()), PidCheck::Running);
        assert_eq!(host.pid_state(0), PidCheck::NotRunning);
        // As an i32 this would be -6, which kill(2) reads as a process group.
        assert_eq!(host.pid_state(4_294_967_290), PidCheck::NotRunning);
        assert_eq!(host.pid_state(u32::MAX), PidCheck::NotRunning);
    }

    #[test]
    #[cfg(unix)]
    fn the_signal_check_finds_this_process_and_not_a_pid_beyond_any_limit() {
        assert_eq!(signal_state(std::process::id()), PidCheck::Running);
        // No system hands out a pid this high (Linux stops at 2^22).
        assert_eq!(signal_state(2_147_483_000), PidCheck::NotRunning);
    }

    #[test]
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn the_host_lists_this_process_and_a_program_no_one_runs_is_not_running() {
        let list = HostProcesses
            .snapshot()
            .expect("this platform lists its processes");
        assert!(list.iter().any(|e| e.pid == std::process::id()));
        assert_eq!(
            find_named(&HostProcesses, &["nvbase-no-such-program-name".to_owned()]),
            ProcessCheck::NotRunning
        );
        assert_eq!(
            find_pid(&HostProcesses, std::process::id()),
            PidCheck::Running
        );
    }

    #[test]
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    fn a_platform_without_a_process_list_says_unknown() {
        assert_eq!(HostProcesses.snapshot(), None);
        assert_eq!(
            find_named(&HostProcesses, &["x".to_owned()]),
            ProcessCheck::Unknown
        );
        assert_eq!(HostProcesses.pid_state(5), PidCheck::Unknown);
    }

    #[test]
    fn a_variable_that_names_a_folder_replaces_the_host() {
        // The variable is read by name; this one is never set, so the host answers.
        let source = source_from_env("NVBASE_PROCESS_TEST_VARIABLE_THAT_IS_NEVER_SET");
        assert_eq!(source.pid_state(0), PidCheck::NotRunning);
    }
}
