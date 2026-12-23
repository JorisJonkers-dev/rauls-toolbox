// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-run
//! The host's answer about a process id, against real child processes: one that runs, and one that has ended and been
//! reaped.

use nvbase_process::{HostProcesses, PidCheck, ProcessCheck, find_named, find_pid};
use std::process::Command;
use std::time::{Duration, Instant};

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

/// Whether the system says within ten seconds that `pid` is gone. Windows can list a process for a moment after its end,
/// while another program still has a handle to it.
fn is_gone(pid: u32) -> bool {
    let start = Instant::now();
    while find_pid(&HostProcesses, pid) != PidCheck::NotRunning {
        if start.elapsed() > Duration::from_secs(10) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

#[test]
fn a_running_process_runs_and_a_reaped_one_is_gone() {
    let mut sleeping = long().spawn().unwrap();
    let pid = sleeping.id();
    assert_eq!(find_pid(&HostProcesses, pid), PidCheck::Running);
    sleeping.kill().unwrap();
    sleeping.wait().unwrap();
    drop(sleeping);
    assert!(is_gone(pid));

    let mut done = short().spawn().unwrap();
    let pid = done.id();
    done.wait().unwrap();
    assert!(is_gone(pid));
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
