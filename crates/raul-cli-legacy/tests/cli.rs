// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The `raul-legacy` program as a person or script runs it.
// These tests start the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use raul_testkit::{covers, ids};
use std::process::{Command, Output};

fn raul(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
        .args(args)
        .output()
        .expect("raul-legacy runs")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn version_is_one_line_with_the_version_of_raul() {
    let out = raul(&["version"]);
    assert!(out.status.success());
    assert_eq!(
        stdout(&out),
        format!("raul-legacy {}\n", raul_core::build_info::label())
    );
}

#[test]
fn a_word_that_no_program_ever_had_is_not_understood() {
    let out = raul(&["no-such-command"]);
    assert_eq!(out.status.code(), Some(5));
}

#[test]
fn bench_writes_a_json_and_a_markdown_report() {
    let out_dir = nvdata_testkit::TempDir::new("raul-cli-bench");
    let out = raul(&[
        "bench",
        "--quick",
        "--out",
        out_dir.path().to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(out_dir.path().join("bench.json")).unwrap()).unwrap();
    assert!(json["results"].as_array().is_some_and(|r| !r.is_empty()));
    assert!(
        std::fs::read_to_string(out_dir.path().join("bench.md"))
            .unwrap()
            .contains("| sort/small |")
    );
}

#[test]
fn bench_compare_warns_but_succeeds_on_a_regression() {
    covers(&[ids::bench::suite::WARNS_NOT_FAILS]);
    let dir = nvdata_testkit::TempDir::new("raul-cli-compare");
    let report = |ms: f64| {
        serde_json::json!({"schema_version":1,"raul":"0.0.0","os":"linux","arch":"x86_64","skipped":[],
        "results":[{"name":"sort/small","iterations":3,"median_ms":ms,"mean_ms":ms,"min_ms":ms,"max_ms":ms,"unit_per_s":null}]})
    };
    std::fs::write(dir.path().join("base.json"), report(10.0).to_string()).unwrap();
    std::fs::write(dir.path().join("head.json"), report(20.0).to_string()).unwrap();
    let out = raul(&[
        "bench",
        "compare",
        dir.path().join("base.json").to_str().unwrap(),
        dir.path().join("head.json").to_str().unwrap(),
    ]);
    assert!(out.status.success());
    assert!(
        stdout(&out).contains("Warning: sort/small"),
        "{}",
        stdout(&out)
    );
}
