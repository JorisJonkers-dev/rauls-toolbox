// SPDX-License-Identifier: GPL-3.0-only
//! The built `raul` program as a person or script runs it: `game find` on a made-up install, `game find` from the
//! settings, `doctor` refused for want of an Instance, `mcp` listing its tools, the run log, Ctrl-C, whether the
//! development lab is in the build, and a sign-in that reads its answers from the input.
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

use raul_store_testkit::PASSWORD;

/// The program, with nothing of the machine's environment: a made-up home and its folders inside it.
fn program(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_raul"));
    command
        .env_clear()
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("RAUL_CONFIG_DIR", home.join("config"))
        .env("RAUL_DATA_DIR", home.join("data"))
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
    let line = format!("{root}\tnew-vegas\t1.0.0.1\tlacks DeadMoney.esm, ");
    assert!(
        text(&out.stdout).starts_with(&line),
        "{}",
        text(&out.stdout)
    );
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
    let line = format!("{root}\tnew-vegas\t1.0.0.1\tlacks DeadMoney.esm, ");
    assert!(
        text(&out.stdout).starts_with(&line),
        "{}",
        text(&out.stdout)
    );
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

/// The messages of a session with the tool server `args`, which starts, sends `calls` and ends. The program must end well
/// and print nothing but messages.
fn session(home: &Path, args: &[&str], calls: &[&str]) -> Vec<serde_json::Value> {
    let mut child = program(home)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("raul mcp starts");
    let mut stdin = child.stdin.take().expect("stdin");
    let hello = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    ];
    for line in hello.iter().chain(calls) {
        writeln!(stdin, "{line}").expect("write a request");
    }
    drop(stdin);
    let out = child
        .wait_with_output()
        .expect("raul mcp ends when its input ends");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    text(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("every line is a JSON-RPC message"))
        .collect()
}

/// The names of the tools that the tool server `args` lists.
fn tools(home: &Path, args: &[&str]) -> Vec<String> {
    let list = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
    let messages = session(home, args, &[list]);
    let listed = messages
        .iter()
        .find(|message| message["id"] == 2)
        .expect("a list of tools");
    listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| tool["name"].as_str().expect("a name").to_owned())
        .collect()
}

#[test]
fn mcp_lists_the_player_tools_on_standard_output_and_nothing_else() {
    let temp = tempfile::tempdir().expect("temp dir");
    let names = tools(temp.path(), &["mcp"]);
    // Which jobs are tools, and in what order, is tested in `raul-mcp`.
    for name in ["doctor", "game_find", "verify"] {
        let listed = names.iter().filter(|listed| **listed == name).count();
        assert_eq!(listed, 1, "{name} in {names:?}");
    }
}

/// The player's build: this one, unless somebody asks for the feature.
#[test]
#[cfg(not(feature = "lab"))]
fn without_the_feature_there_is_no_word_of_the_lab() {
    let temp = tempfile::tempdir().expect("temp dir");
    for args in [&["--help"][..], &["mcp", "--help"], &["schema"]] {
        let out = raul(temp.path(), args);
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        let shown = text(&out.stdout).to_lowercase();
        let mut words = shown.split(|c: char| !c.is_alphanumeric());
        assert!(!words.any(|word| word == "lab"), "{args:?}:\n{shown}");
    }
    for args in [&["lab", "status"][..], &["mcp", "--tools", "lab"]] {
        let out = raul(temp.path(), args);
        assert_eq!(out.status.code(), Some(5), "{args:?}");
        assert_eq!(out.stdout, Vec::<u8>::new(), "{args:?}");
    }
    let names = tools(temp.path(), &["mcp"]);
    assert!(!names.iter().any(|name| name.contains("lab")), "{names:?}");
}

/// Needs a build with the feature, which the nightly run makes: the lab as a person and an agent session start it.
#[test]
#[cfg(feature = "lab")]
fn with_the_feature_the_lab_answers_on_the_command_line_and_as_tools() {
    let temp = tempfile::tempdir().expect("temp dir");
    let store = temp.path().join("store");
    let store = store.to_str().expect("utf8");
    let out = raul(temp.path(), &["lab", "status", "--store", store]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!(
            "lab {}\nengine protocol: 2\nruns: 0\nengine configured: no\ngame data configured: no\n\
             requests: status, runs_list, fixture_generate, engine_check\n",
            include_str!("../version.txt").trim()
        )
    );

    // The words that `.mcp.json` gives to the program.
    let configured = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.mcp.json");
    let configured: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(configured).expect(".mcp.json"))
            .expect("json");
    let args: Vec<&str> = configured["mcpServers"]["lab"]["args"]
        .as_array()
        .expect("arguments")
        .iter()
        .map(|word| word.as_str().expect("a word"))
        .skip_while(|word| *word != "--")
        .skip(1)
        .collect();
    let four = [
        "lab_engine_check",
        "lab_fixture_generate",
        "lab_runs_list",
        "lab_status",
    ];
    assert_eq!(tools(temp.path(), &args), four);
    let messages = session(
        temp.path(),
        &args,
        &[
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"lab_status","arguments":{"store":"/made/up"}}}"#,
        ],
    );
    let refused = messages.iter().find(|message| message["id"] == 3);
    let refused = &refused.expect("an answer")["error"];
    assert_eq!(refused["code"], -32602);
    assert!(!refused.to_string().contains("made/up"), "{refused}");
    let names = tools(temp.path(), &["mcp"]);
    assert!(
        !names.iter().any(|name| name.starts_with("lab")),
        "{names:?}"
    );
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

/// Two programs share the lock of an Instance and the file that asks: the `raul` that waits for a game ends it because
/// another one was told to, and what the game printed is in its log. Proton is a script that never ends by itself.
#[test]
#[cfg(unix)]
fn a_game_is_ended_from_another_terminal_and_its_output_is_in_the_log() {
    use std::io::{BufRead, BufReader};
    let temp = tempfile::tempdir().expect("temp dir");
    let home = temp.path().canonicalize().expect("a real folder");
    let (game, root) = (home.join("game"), home.join("storage").join("instance"));
    nvmod_testkit::BaseBuilder::steam().write(&game);
    let instance = nvmod_instance::NvmodInstance::create(&root, &game).expect("an Instance");
    if !instance.profile_dir("Default").is_dir() {
        instance.create_profile("Default").expect("a Profile");
    }
    std::fs::create_dir_all(home.join("config")).expect("config folder");
    let storage = home.join("storage").to_str().expect("utf8").to_owned();
    std::fs::write(
        home.join("config").join("config.toml"),
        format!(
            "schema_version = 1\n[storage]\nroot = {}\n",
            serde_json::to_string(&storage).expect("json")
        ),
    )
    .expect("config file");
    let proton = nvmod_testkit::write_script(
        &home,
        "proton",
        "echo a made-up line of the game; touch \"$HOME/plays\"; while :; do sleep 0.05; done",
    );
    let run = |args: &[&str]| {
        let mut command = program(&home);
        command.args(args).env("NVMOD_PROC_DIR", home.join("none"));
        command.env("PATH", std::env::var_os("PATH").unwrap_or_default());
        command
    };

    let nothing = run(&["play", "--stop", "--yes"])
        .output()
        .expect("raul runs");
    assert_eq!(text(&nothing.stdout), "no game that Raul started runs\n");

    let mut playing = run(&["play", "--yes", "--proton", proton.to_str().expect("utf8")])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("raul starts");
    // The game runs once its file is there. A start that fails ends the program, so the wait ends too.
    while !home.join("plays").exists() && playing.try_wait().expect("a state").is_none() {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let stopped = run(&["play", "--stop", "--yes"])
        .output()
        .expect("raul runs");
    let played = playing.wait_with_output().expect("raul ends");
    let said = format!("{}{}", text(&played.stdout), text(&played.stderr));
    assert_eq!(
        stopped.status.code(),
        Some(0),
        "{}\n{said}",
        text(&stopped.stderr)
    );
    assert!(text(&stopped.stdout).starts_with("the game of the Instance `"));
    assert!(said.contains("the game was stopped as asked"), "{said}");
    assert_eq!(played.status.code(), Some(0), "{said}");

    let found = raul(
        &home,
        &[
            "logs",
            "--run",
            "all",
            "--filter",
            "tool = \"the game\" and target: output",
        ],
    );
    let line = BufReader::new(&found.stdout[..])
        .lines()
        .next()
        .expect("a line")
        .expect("utf8");
    assert!(line.contains("a made-up line of the game"), "{line}");
}

/// The built program knows no other stores than the real ones, so this gives it nothing with which it would ask one: GOG is
/// asked only once an address with a code is pasted. The program also has no `PATH`, so there is no `curl` for it.
#[test]
fn a_sign_in_reads_the_answers_from_the_input_and_shows_none_of_them() {
    let temp = tempfile::tempdir().expect("temp dir");
    let mut child = program(temp.path())
        .args(["account", "login", "--gog"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("raul starts");
    let mut input = child.stdin.take().expect("its input");
    // A made-up password in place of the address, three times.
    for _ in 0..3 {
        writeln!(input, "{PASSWORD}").expect("raul reads");
    }
    drop(input);
    let out = child.wait_with_output().expect("raul ends");
    let said = text(&out.stdout) + &text(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{said}");
    assert!(said.contains("https://auth.gog.com/"), "{said}");
    assert!(said.contains("Try once more"), "{said}");
    assert!(!said.contains(PASSWORD), "{said}");
    let mut found = Vec::new();
    holding(PASSWORD, temp.path(), &mut found);
    assert_eq!(found, Vec::<std::path::PathBuf>::new());
    assert!(temp.path().join("state").is_dir(), "the run has a log");
}

/// The files under `folder` that hold `secret`.
fn holding(secret: &str, folder: &Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            holding(secret, &path, found);
        } else if text(&std::fs::read(&path).expect("a file")).contains(secret) {
            found.push(path);
        }
    }
}

#[test]
fn the_program_says_the_version_of_its_product() {
    let temp = tempfile::tempdir().expect("temp");
    let out = raul(temp.path(), &["--version"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let version = include_str!("../version.txt").trim();
    assert_eq!(text(&out.stdout), format!("raul {version}\n"));
}
