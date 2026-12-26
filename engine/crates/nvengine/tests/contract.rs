// SPDX-License-Identifier: GPL-3.0-only

//! The built program against the contract.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use nvplay_conformance::{EngineAnswer, assert_engine_conforms};
use nvplay_contract::invoke::Invocation;
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::ExitCode;

fn engine(args: &[OsString]) -> EngineAnswer {
    let output = Command::new(env!("CARGO_BIN_EXE_nvengine"))
        .args(args)
        // The logs of these runs are not for the person whose machine this is.
        .env("NVMOD_STATE_DIR", env!("CARGO_TARGET_TMPDIR"))
        .env("NVENGINE_NO_WINDOW", "1")
        .output()
        .unwrap();
    EngineAnswer {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).unwrap(),
    }
}

/// An empty folder of this test run.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn the_program_follows_the_contract() {
    assert_engine_conforms(&folder("contract"), engine);
}

#[test]
fn a_game_that_is_there_is_refused_without_an_ownership_check() {
    let folder = folder("play");
    let path = |name: &str| folder.join(name).to_str().unwrap().to_owned();
    let document = LaunchPlan {
        data_folders: vec![path("Data")],
        saves_folder: path("Saves"),
        overwrite_folder: path("Overwrite"),
        ownership_record: path("record.json"),
        ..LaunchPlan::default()
    };
    let file = folder.join("plan.json");
    fs::write(&file, document.sealed().to_json()).unwrap();
    let start = Invocation::Play {
        plan: file,
        stop_file: None,
    }
    .args();

    let answer = engine(&start);
    assert_eq!(answer.code, Some(i32::from(ExitCode::StalePlan.code())));
    assert!(
        answer.stdout.contains("is not there any more"),
        "{answer:?}"
    );

    fs::create_dir(folder.join("Data")).unwrap();
    let answer = engine(&start);
    assert_eq!(answer.code, Some(i32::from(ExitCode::NotOwned.code())));
    assert!(
        answer.stdout.contains("nobody has checked yet"),
        "{answer:?}"
    );
}
