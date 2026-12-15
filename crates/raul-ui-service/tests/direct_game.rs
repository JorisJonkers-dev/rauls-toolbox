// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The Game settings page's commands as direct jobs on a synthetic Instance: `game show` reads the options of the
//! Profile's game files and `game set` writes them, both in process, with no command line run. No game data is used.

#![cfg(unix)]

use raul_testkit as _;

mod common;

use common::{Instance, s};
use raul_ui_model::job::JobId;
use raul_ui_service::registry::Action;
use raul_ui_service::{CancelHandle, JobSpec, direct, run_direct};

fn my_games(inst: &Instance) -> std::path::PathBuf {
    inst.root()
        .join("run/Default/userdata/Documents/My Games/FalloutNV")
}

#[test]
fn game_show_and_set_run_in_process_and_write_the_game_files() {
    let inst = Instance::new();
    let dir = my_games(&inst);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("FalloutPrefs.ini"),
        "[Display]\r\niSize W=1920\r\n",
    )
    .unwrap();
    std::fs::write(dir.join("Fallout.ini"), "[Display]\r\n").unwrap();

    let words = ["--instance".to_owned(), s(&inst.root())];
    let job = direct::for_command("game-show", &words).expect("game show is a direct job");
    let spec = JobSpec::new(JobId(8), Action::Game, Vec::new());
    let out = run_direct(&spec, job, &mut |_| {}, &CancelHandle::new());
    assert_eq!(out.code, Some(0), "{out:?}");
    let doc: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(doc["settings"]["width"], 1920);

    let values = r#"{"width":1280,"height":720}"#.to_owned();
    let words = [
        "--values".to_owned(),
        values,
        "--all-profiles".to_owned(),
        "--instance".to_owned(),
        s(&inst.root()),
    ];
    let job = direct::for_command("game-set", &words).expect("game set is a direct job");
    let spec = JobSpec::new(JobId(9), Action::Game, Vec::new()).writing();
    let out = run_direct(&spec, job, &mut |_| {}, &CancelHandle::new());
    assert_eq!(out.code, Some(0), "{out:?}");
    let prefs = std::fs::read_to_string(dir.join("FalloutPrefs.ini")).unwrap();
    assert!(prefs.contains("iSize W=1280"), "{prefs}");
}
