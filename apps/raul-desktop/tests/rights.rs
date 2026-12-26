// SPDX-License-Identifier: GPL-3.0-only

//! What the page of the window may do, as the files say that Tauri builds into the program. `tests/window.rs` shows in a
//! real window that it holds.

use serde_json::{Value, json};

fn read(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn the_page_may_call_the_commands_of_the_window_and_nothing_that_tauri_ships() {
    let rights = read(include_str!("../capabilities/page.json"));
    assert_eq!(
        rights["permissions"],
        json!([
            "allow-describe",
            "allow-start",
            "allow-save-nexus-key",
            "allow-sign-in",
            "allow-answer",
            "allow-cancel",
            "allow-choose-folder"
        ])
    );
    assert!(
        rights.get("remote").is_none(),
        "no page from outside has them"
    );
    let settings = read(include_str!("../tauri.conf.json"));
    assert_eq!(settings["app"]["security"]["capabilities"], json!(["page"]));
    let build = include_str!("../build.rs");
    let (_, list) = build.split_once("COMMANDS: &[&str] = &[").unwrap();
    let (list, _) = list.split_once(']').unwrap();
    let commands: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
    assert_eq!(
        commands,
        [
            "describe",
            "start",
            "save_nexus_key",
            "sign_in",
            "answer",
            "cancel",
            "choose_folder"
        ]
    );
}

#[test]
fn the_page_loads_nothing_from_outside_and_runs_no_text_as_a_program() {
    let settings = read(include_str!("../tauri.conf.json"));
    let policy = settings["app"]["security"]["csp"].as_object().unwrap();
    assert_eq!(policy["default-src"], "'none'");
    assert_eq!(policy["script-src"], "'self'");
    for (what, from) in policy {
        for source in from.as_str().unwrap().split(' ') {
            // The last is how the page calls the program on Windows. It leaves the machine nowhere.
            let known = ["'none'", "'self'", "data:", "ipc:", "http://ipc.localhost"];
            assert!(known.contains(&source), "{what} {source}");
        }
    }
    assert!(settings["build"].get("devUrl").is_none());
}

#[test]
fn there_are_no_developer_tools_and_no_plugin_of_tauri() {
    assert!(include_str!("../src/main.rs").contains(".devtools(false)"));
    let manifest = include_str!("../Cargo.toml");
    assert!(!manifest.contains("devtools") && !manifest.contains("tauri-plugin"));
    assert!(manifest.contains("default-features = false"));
    // With the feature `tracing`, Tauri would write what a page sends into the log, and some have a key or a password.
    let tauri = manifest.lines().find(|line| line.starts_with("tauri = "));
    assert!(!tauri.unwrap().contains("tracing"), "{tauri:?}");
}
