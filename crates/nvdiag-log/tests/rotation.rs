// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-runlog
//! Rotation: the 21st run removes the oldest log.

use nvdata_testkit::TempDir;
use nvdiag_log::{Config, Redactor, Session};
use nvdiag_testkit::{covers, ids};
use tracing::level_filters::LevelFilter;

fn start(state: &TempDir) -> Session {
    Session::start(Config {
        op: "doctor".into(),
        version: "0.0.0".into(),
        state_dir: Some(state.path().to_owned()),
        redactor: Redactor::new(),
        stderr_level: LevelFilter::OFF,
        write_file: true,
    })
}

#[test]
fn the_twenty_first_run_removes_the_oldest() {
    covers(&[ids::log::run::RUN_LOG_ROTATION]);
    let state = TempDir::new("rotation");
    let first = start(&state).log_path().unwrap().to_owned();
    assert!(first.exists());
    // A run is named after the millisecond it starts in. If all 21 fell into one, the last could take the name that
    // the removal of the first has just freed.
    std::thread::sleep(std::time::Duration::from_millis(5));
    let mut paths = vec![first.clone()];
    for _ in 0..19 {
        paths.push(start(&state).log_path().unwrap().to_owned());
    }
    assert!(paths.iter().all(|p| p.exists()), "twenty runs are kept");
    let newest = start(&state).log_path().unwrap().to_owned();
    assert!(!first.exists(), "the 21st run removes the oldest");
    assert!(paths[1..].iter().all(|p| p.exists()) && newest.exists());
    assert_eq!(
        std::fs::read_dir(state.path().join("logs"))
            .unwrap()
            .count(),
        20
    );
}
