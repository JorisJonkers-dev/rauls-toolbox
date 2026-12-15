// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The `raul` program as a person or script runs it.
// These tests start the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use raul_testkit::{covers, ids};
use std::process::{Command, Output};

fn raul(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
        .args(args)
        .output()
        .expect("raul runs")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn version_as_json_names_the_toolbox_version() {
    covers(&[ids::cli::commands::VERSION_JSON]);
    let out = raul(&["version", "--json"]);
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["raul"], env!("CARGO_PKG_VERSION"));
    assert_eq!(v["development"], true, "a build from the source tree");
    assert!(v["commit"].as_str().is_some_and(|c| !c.is_empty()), "{v}");
    assert!(v.get("known_good_set").is_none(), "{v}");
}

#[test]
fn version_as_text_is_one_line_with_the_toolbox_version() {
    covers(&[ids::cli::commands::VERSION_TEXT]);
    let out = raul(&["version"]);
    assert!(out.status.success());
    assert_eq!(
        stdout(&out),
        format!("raul {}\n", raul_core::build_info::label())
    );
}

#[test]
fn version_takes_nothing_but_json() {
    let out = raul(&["version", "--verbose"]);
    assert!(!out.status.success());
}

#[test]
fn a_command_raul_does_not_own_is_run_by_nvmod() {
    covers(&[ids::cli::commands::NVMOD_COMMANDS]);
    let out = raul(&["catalog", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v.is_object() || v.is_array());
}

// What no lower level could show: the built program exits 0 for `--help` after each of its own commands, as a
// person types it, with the page on stdout and nothing on stderr.
#[test]
fn help_after_a_command_succeeds_for_the_built_program() {
    for command in [
        "detect", "space", "config", "setup", "lod", "update", "bench",
    ] {
        let out = raul(&[command, "--help"]);
        assert_eq!(out.status.code(), Some(0), "{command}");
        assert!(stdout(&out).starts_with("raul: "), "{command}");
        assert!(out.stderr.is_empty(), "{command}");
    }
}

#[test]
fn an_unknown_command_exits_with_the_usage_code() {
    covers(&[ids::cli::commands::UNKNOWN_COMMAND]);
    let out = raul(&["no-such-command"]);
    assert_eq!(out.status.code(), Some(5));
}

#[test]
fn detect_on_a_picked_folder_reports_the_copy_as_json() {
    covers(&[ids::detect::games::PICKED_FOLDER]);
    let dir = nvdata_testkit::TempDir::new("raul-cli-detect");
    nvmod_testkit::BaseBuilder::steam()
        .exe_version([1, 4, 0, 525])
        .write(dir.path());
    let out = raul(&["detect", "--folder", dir.path().to_str().unwrap(), "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v[0]["game"], "new-vegas");
    assert_eq!(v[0]["version"], "1.4.0.525");
}

#[test]
fn detect_on_a_folder_without_the_game_exits_with_found() {
    let dir = nvdata_testkit::TempDir::new("raul-cli-nogame");
    let out = raul(&["detect", "--folder", dir.path().to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn space_reports_the_free_space_of_a_synthetic_folder_as_json() {
    covers(&[ids::detect::config::FREE_SPACE]);
    let dir = nvdata_testkit::TempDir::new("raul-cli-space");
    let missing = dir.path().join("not/yet");
    let out = raul(&["space", "--folder", missing.to_str().unwrap(), "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v["total_bytes"].as_u64().unwrap() > 0);
    assert!(v["free_bytes"].as_u64().unwrap() <= v["total_bytes"].as_u64().unwrap());
    assert_eq!(v["folder"], missing.to_str().unwrap());
}

#[test]
fn space_on_an_unreadable_folder_exits_with_found_and_without_a_folder_with_usage() {
    assert_eq!(raul(&["space", "--folder", ""]).status.code(), Some(1));
    assert_eq!(raul(&["space"]).status.code(), Some(5));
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

#[test]
fn turning_update_checks_on_is_remembered() {
    covers(&[ids::update::check::REMEMBERED]);
    let home = nvdata_testkit::TempDir::new("raul-cli-update");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
            .args(args)
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path().join(".config"))
            .env("APPDATA", home.path().join("AppData"))
            .output()
            .unwrap()
    };
    assert!(stdout(&run(&["update", "auto"])).contains("off"));
    assert!(run(&["update", "auto", "on"]).status.success());
    assert!(stdout(&run(&["update", "auto"])).contains("on"));
    assert!(stdout(&run(&["update", "auto", "--json"])).contains("\"check_for_updates\":true"));
}

#[test]
fn a_development_build_offers_no_release_and_does_not_ask_curl() {
    // The test program is a build from the source tree (version 0.0.0): it is not compared with the releases, so curl
    // is never started. The `curl` on the PATH leaves a marker when it runs.
    let home = nvdata_testkit::TempDir::new("raul-cli-update-check");
    let bin = home.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let marker = home.path().join("curl-ran");
    let releases = r#"[{"tag_name": "v999.0.0", "prerelease": false, "draft": false, "html_url": "https://example.invalid/999"}]"#;
    nvmod_testkit::write_script(
        &bin,
        "curl",
        &format!("touch '{}'\necho '{releases}'", marker.display()),
    );
    let out = Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
        .args(["update", "check", "--json"])
        .env("PATH", &bin)
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join(".config"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["newer"], serde_json::Value::Null, "{v}");
    assert_eq!(v["stamped"], false, "{v}");
    assert_eq!(v["current"], env!("CARGO_PKG_VERSION"));
    assert!(
        !marker.exists(),
        "curl must not run for a development build"
    );
}
