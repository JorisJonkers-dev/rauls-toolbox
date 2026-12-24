// SPDX-License-Identifier: GPL-3.0-only
//! The built `raul` program as a person or script runs it: `game find` on a made-up install, `game find` from the
//! settings, `doctor` refused for want of an Instance, `mcp` listing its tools, the run log, and Ctrl-C.
//!
//! Every run gets a made-up home and configuration folder, so no run looks at the machine's own folders.
//!
//! What no lower level could show: the process exit code survives `main`, the standard streams are the right ones,
//! the tool server speaks the protocol on standard output and nothing else, a run leaves its log, and a signal stops a
//! command at a safe point instead of ending the program. Parsing, help, printing and the exit
//! mapping are tested in process in `raul-job` and `raul-cli`.
// These tests start the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// The program, with nothing of the machine's environment: a made-up home and a configuration folder inside it.
fn program(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_raul"));
    command
        .env_clear()
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("RAUL_CONFIG_DIR", home.join("config"))
        .env("NVMOD_STATE_DIR", home.join("state"));
    command
}

fn raul(home: &Path, args: &[&str]) -> Output {
    program(home).args(args).output().expect("raul runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn game_find_prints_the_install_of_a_made_up_game_and_exits_0() {
    let temp = tempfile::tempdir().expect("temp dir");
    let install = nvplay_testkit::InstallTree::new(temp.path().join("game")).write();
    let root = install.root.to_str().expect("utf8");
    let out = raul(temp.path(), &["game", "find", "--path", root]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout), format!("{root}\tnew-vegas\t1.0.0.1\n"));
    assert_eq!(out.stderr, Vec::<u8>::new());
}

#[test]
fn game_find_without_a_path_looks_at_the_game_folders_of_the_settings() {
    let temp = tempfile::tempdir().expect("temp dir");
    let install = nvplay_testkit::InstallTree::new(temp.path().join("game")).write();
    let root = install.root.to_str().expect("utf8");
    std::fs::create_dir_all(temp.path().join("config")).expect("config folder");
    std::fs::write(
        temp.path().join("config/config.toml"),
        format!(
            "schema_version = 1\n[game]\nnewvegas = {}\n",
            serde_json::to_string(root).expect("json")
        ),
    )
    .expect("config file");
    let out = raul(temp.path(), &["game", "find"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout), format!("{root}\tnew-vegas\t1.0.0.1\n"));
    let empty = tempfile::tempdir().expect("temp dir");
    let out = raul(empty.path(), &["game", "find"]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "nothing known and nothing in the places"
    );
}

#[test]
fn doctor_without_an_instance_is_refused_with_exit_2_and_says_what_to_do() {
    let temp = tempfile::tempdir().expect("temp dir");
    let out = raul(temp.path(), &["doctor"]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert_eq!(out.stdout, Vec::<u8>::new());
    assert!(
        text(&out.stderr).starts_with("raul doctor: refused: no Instance is set up"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn mcp_lists_the_player_tools_on_standard_output_and_nothing_else() {
    let temp = tempfile::tempdir().expect("temp dir");
    let mut child = program(temp.path())
        .args(["mcp"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("raul mcp starts");
    let mut stdin = child.stdin.take().expect("stdin");
    for line in [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
    ] {
        writeln!(stdin, "{line}").expect("write a request");
    }
    drop(stdin);
    let out = child
        .wait_with_output()
        .expect("raul mcp ends when its input ends");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let lines: Vec<serde_json::Value> = text(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("every line is a JSON-RPC message"))
        .collect();
    let listed = lines
        .iter()
        .find(|message| message["id"] == 2)
        .expect("a list of tools");
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| tool["name"].as_str().expect("a name"))
        .collect();
    // Which jobs are tools, and in what order, is tested in `raul-mcp`.
    for name in ["doctor", "game_find", "verify"] {
        let listed = names.iter().filter(|listed| **listed == name).count();
        assert_eq!(listed, 1, "{name} in {names:?}");
    }
}

/// The names of the run logs.
fn logs(home: &Path) -> Vec<String> {
    let Ok(folder) = std::fs::read_dir(home.join("state/logs")) else {
        return Vec::new();
    };
    folder
        .map(|file| {
            file.expect("a file")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

#[test]
fn a_command_leaves_a_run_log_and_looking_at_it_leaves_none() {
    let temp = tempfile::tempdir().expect("temp dir");
    raul(temp.path(), &["doctor", "--help"]);
    assert!(logs(temp.path()).is_empty(), "help is no run");
    raul(temp.path(), &["doctor"]);
    let written = logs(temp.path());
    assert_eq!(written.len(), 1, "{written:?}");
    // Twice, because the second look would show the first one if that had left a log.
    for _ in 0..2 {
        let out = raul(temp.path(), &["logs", "--json"]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let shown = text(&out.stdout);
        assert!(shown.contains("command finished"), "{shown}");
        assert!(shown.contains("doctor"), "{shown}");
    }
    assert_eq!(logs(temp.path()), written);
}

#[test]
fn the_log_goes_to_standard_error_by_the_option_or_else_by_the_variable() {
    let temp = tempfile::tempdir().expect("temp dir");
    let seen = |args: &[&str], variable: &str| {
        let out = program(temp.path())
            .args(args)
            .env("NVMOD_LOG", variable)
            .output()
            .expect("raul runs");
        text(&out.stderr).contains("command finished")
    };
    assert!(seen(&["--log-level", "info", "doctor"], "off"));
    assert!(seen(&["doctor"], "info"));
    assert!(!seen(&["doctor", "--log-level", "warn"], "info"));
}

/// Starts `args`, reads the first line of its output, sends the signal, and gives the exit code and standard error.
#[cfg(unix)]
fn signalled(home: &Path, args: &[&str], input: &str, signal: &str) -> (Option<i32>, String) {
    use std::io::{BufRead, BufReader, Read};
    let mut child = program(home)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("raul starts");
    // The input stays open, so the program does not end because of that.
    let mut stdin = child.stdin.take().expect("stdin");
    stdin.write_all(input.as_bytes()).expect("write the input");
    let mut first = String::new();
    BufReader::new(child.stdout.take().expect("stdout"))
        .read_line(&mut first)
        .expect("a line");
    assert!(!first.is_empty(), "it printed nothing");
    let sent = Command::new("kill")
        .args([signal, &child.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(sent.success());
    let status = child.wait().expect("raul ends");
    let mut err = String::new();
    child
        .stderr
        .take()
        .expect("stderr")
        .read_to_string(&mut err)
        .expect("standard error");
    drop(stdin);
    (status.code(), err)
}

#[test]
#[cfg(unix)]
fn a_signal_stops_a_command_and_the_tool_server_at_a_safe_point() {
    let temp = tempfile::tempdir().expect("temp dir");
    raul(temp.path(), &["doctor"]);
    let (code, err) = signalled(temp.path(), &["logs", "--follow"], "", "-INT");
    assert_eq!((code, err.as_str()), (Some(4), "raul logs: cancelled\n"));
    let hello = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{},\"clientInfo\":{\"name\":\"test\",\"version\":\"0\"}}}\n";
    let (code, err) = signalled(temp.path(), &["mcp"], hello, "-TERM");
    assert_eq!((code, err.as_str()), (Some(0), ""));
}
