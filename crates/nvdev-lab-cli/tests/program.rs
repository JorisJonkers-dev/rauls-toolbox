// SPDX-License-Identifier: GPL-3.0-only
//! The built `lab` program as a person or script runs it: help, version, one request on a made-up store,
//! and the refusals with their exit codes.
//!
//! What no lower level could show: the exit code and the stream (stdout or stderr) of each outcome, and that the
//! store refusal survives the trip through `main`. The library tests in `src/lib.rs` call `run` directly.
// These tests start the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use std::process::{Command, Output};

fn lab(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lab"))
        .args(args)
        .env_remove("RAUL_LAB_STORE")
        .env_remove("RAUL_LAB_ENGINE")
        .output()
        .expect("lab runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn help_and_version_succeed_on_stdout() {
    for flag in ["--help", "-h"] {
        let out = lab(&[flag]);
        assert_eq!(out.status.code(), Some(0), "{flag}");
        assert!(text(&out.stdout).contains("Usage: lab"), "{flag}");
        assert!(out.stderr.is_empty(), "{flag}");
    }
    let out = lab(&["--version"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        text(&out.stdout),
        format!("lab {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn status_on_a_fresh_store_reports_no_runs_and_no_engine() {
    let store = tempfile::tempdir().expect("temp dir");
    let out = lab(&["--store", store.path().to_str().expect("utf8"), "status"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    assert!(stdout.contains("runs: 0"), "{stdout}");
    assert!(stdout.contains("engine configured: no"), "{stdout}");
}

#[test]
fn status_as_json_is_an_object_without_this_machine_s_paths() {
    let store = tempfile::tempdir().expect("temp dir");
    let out = lab(&[
        "--json",
        "--store",
        store.path().to_str().expect("utf8"),
        "status",
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert!(value.is_object(), "{value}");
    assert!(
        !text(&out.stdout).contains(store.path().to_str().expect("utf8")),
        "the store path must not be echoed"
    );
}

#[test]
fn a_store_inside_a_git_repository_is_refused_with_exit_1() {
    // The source tree of this crate is inside the repository's git working tree.
    let inside = concat!(env!("CARGO_MANIFEST_DIR"), "/store-that-must-not-be-made");
    let out = lab(&["--store", inside, "status"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, Vec::<u8>::new());
    assert_eq!(
        text(&out.stderr),
        "lab: the lab store must be outside every git repository\n"
    );
    assert!(!std::path::Path::new(inside).exists());
}

#[test]
fn an_unknown_subcommand_is_a_usage_error_with_exit_2() {
    let out = lab(&["frobnicate"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, Vec::<u8>::new());
    assert!(text(&out.stderr).contains("unrecognized subcommand"));
}
