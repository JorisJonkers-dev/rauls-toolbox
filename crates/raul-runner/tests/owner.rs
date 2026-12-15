// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-runner
//! A program started by a window ends when the window is gone (#989): the test starts a program tied to an owner
//! process, kills the owner, and waits for the program to go. The program is this test binary, run as its own helper.
#![cfg(unix)]
#![allow(clippy::disallowed_methods)]

use raul_testkit as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The helper: when it was started by the test below it follows its owner and otherwise waits to be killed. Run on
/// its own (no `RAUL_OWNER_HELPER`), it returns at once.
#[test]
fn owner_helper() {
    if std::env::var_os("RAUL_OWNER_HELPER").is_none() {
        return;
    }
    raul_runner::exit_with_owner();
    std::thread::sleep(Duration::from_secs(120));
}

#[test]
fn a_child_ends_when_its_owner_is_killed() {
    let mut owner = Command::new("sleep")
        .arg("120")
        .stdout(Stdio::null())
        .spawn()
        .expect("owner");
    let mut child = Command::new(std::env::current_exe().expect("test binary"))
        .args(["--exact", "owner_helper", "--nocapture"])
        .env("RAUL_OWNER_HELPER", "1")
        .env(raul_runner::OWNER_ENV, owner.id().to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("child");
    std::thread::sleep(Duration::from_millis(1500));
    assert!(
        child.try_wait().expect("poll").is_none(),
        "the child runs while its owner does"
    );
    owner.kill().expect("kill the owner");
    owner.wait().expect("reap");
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll") {
            break status;
        }
        assert!(Instant::now() < deadline, "the child outlived its owner");
        std::thread::sleep(Duration::from_millis(100));
    };
    assert!(!status.success(), "it was ended, not finished: {status:?}");
}
