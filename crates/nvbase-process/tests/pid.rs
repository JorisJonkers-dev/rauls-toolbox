// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-run
//! The host's answer about a process id, against real child processes: one that runs, and one that has ended and been
//! reaped.

use nvbase_process::{HostProcesses, PidCheck, ProcessCheck, ProcessSource, find_named, find_pid};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// A program of the system that runs for half a minute.
fn long() -> Command {
    let mut c;
    if cfg!(windows) {
        c = Command::new("ping");
        c.args(["-n", "30", "127.0.0.1"]);
    } else {
        c = Command::new("sleep");
        c.arg("30");
    }
    c.stdout(std::process::Stdio::null());
    c
}

/// A program of the system that ends at once.
fn short() -> Command {
    if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/C", "exit"]);
        c
    } else {
        Command::new("true")
    }
}

/// What the system says about a process that has ended. The process list of Windows was seen to hold one right after its
/// end, so there it gets ten seconds to go.
fn after_its_end(pid: u32) -> PidCheck {
    let start = Instant::now();
    loop {
        let state = find_pid(&HostProcesses, pid);
        let late = start.elapsed() > Duration::from_secs(10);
        if !cfg!(windows) || state != PidCheck::Running || late {
            return state;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_running_process_runs_and_a_reaped_one_is_gone() {
    let mut sleeping = long().spawn().unwrap();
    let pid = sleeping.id();
    assert_eq!(find_pid(&HostProcesses, pid), PidCheck::Running);
    sleeping.kill().unwrap();
    sleeping.wait().unwrap();
    drop(sleeping);
    assert_eq!(after_its_end(pid), PidCheck::NotRunning);

    let mut done = short().spawn().unwrap();
    let pid = done.id();
    done.wait().unwrap();
    drop(done);
    assert_eq!(after_its_end(pid), PidCheck::NotRunning);
}

#[test]
fn a_process_started_when_it_was_started_and_keeps_its_mark() {
    let now = || {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        since.unwrap().as_secs()
    };
    let before = now();
    let mut sleeping = long().spawn().unwrap();
    let after = now();
    let pid = sleeping.id();
    let first = HostProcesses.started(pid);
    let again = HostProcesses.started(pid);
    let me = HostProcesses.started(std::process::id());
    sleeping.kill().unwrap();
    sleeping.wait().unwrap();
    let first = first.expect("the system says when its own program started");
    // The answer is a second or two off, however long the start took.
    let started = before - 2..=after + 2;
    assert!(started.contains(&first.at), "{first:?} {started:?}");
    assert_eq!(again.unwrap().mark, first.mark);
    assert!(me.is_some());
}

#[test]
fn a_running_program_is_found_by_its_name() {
    let mut sleeping = long().spawn().unwrap();
    let name = if cfg!(windows) { "ping.exe" } else { "sleep" };
    let found = find_named(&HostProcesses, &[name.to_owned()]);
    sleeping.kill().unwrap();
    sleeping.wait().unwrap();
    assert!(
        matches!(&found, ProcessCheck::Running(n) if n.starts_with(name)),
        "{found:?}"
    );
}
