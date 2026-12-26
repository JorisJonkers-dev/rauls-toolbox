// SPDX-License-Identifier: GPL-3.0-only

//! The run log that the built program leaves, read as `raul logs` reads it.

use std::fs;
use std::path::Path;
use std::process::Command;

use nvdata_testkit::TempDir;
use nvdiag_contract::log::{Level, LogHeader, LogLine, LogRecord};
use nvdiag_log::{LogReader, ReadItem, logs_dir, runs};
use nvplay_contract::describe::Description;
use nvplay_contract::events::{Event, parse_line};
use nvplay_contract::invoke::Invocation;
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::ExitCode;

/// Runs the engine with its logs in this folder, and in the run of a launcher when there is one.
fn engine(state: &Path, run_id: Option<&str>, invocation: &Invocation) -> String {
    let mut program = Command::new(env!("CARGO_BIN_EXE_nvengine"));
    program
        .args(invocation.args())
        .env("NVMOD_STATE_DIR", state)
        .env("NVENGINE_NO_WINDOW", "1")
        .env_remove("NVMOD_LOG")
        .env_remove("NVMOD_RUN_ID");
    if let Some(id) = run_id {
        program.env("NVMOD_RUN_ID", id);
    }
    String::from_utf8(program.output().unwrap().stdout).unwrap()
}

/// The one log in this folder.
fn log(state: &Path) -> (LogHeader, Vec<LogRecord>) {
    let mut runs = runs(&logs_dir(state));
    assert_eq!(runs.len(), 1, "{runs:?}");
    let run = runs.remove(0);
    let [log] = &run.logs[..] else {
        panic!("one log: {run:?}")
    };
    let mut header = None;
    let mut records = Vec::new();
    for item in LogReader::open(&log.files[0]).unwrap() {
        match item.unwrap() {
            ReadItem::Line(LogLine::Header(line)) => header = Some(line),
            ReadItem::Line(LogLine::Record(record)) => records.push(*record),
            other => panic!("{other:?}"),
        }
    }
    (header.unwrap(), records)
}

/// A check of a plan whose data folder is not there.
fn check(folder: &Path) -> Invocation {
    let path = |name: &str| folder.join(name).to_str().unwrap().to_owned();
    let plan = LaunchPlan {
        data_folders: vec![path("game/Data")],
        saves_folder: path("Saves"),
        overwrite_folder: path("Overwrite"),
        ownership_record: path("record.json"),
        ..LaunchPlan::default()
    };
    let file = folder.join("plan.json");
    fs::write(&file, plan.sealed().to_json()).unwrap();
    Invocation::Check { plan: file }
}

#[test]
fn a_check_leaves_a_run_log_that_can_be_read() {
    let folder = TempDir::new("engine-check-log");
    let answer = engine(folder.path(), None, &check(folder.path()));
    let (header, records) = log(folder.path());
    assert_eq!(header.program, "nvengine");
    let reason = records.iter().find(|one| one.level == Level::Error);
    let reason = reason.unwrap().fields["reason"].as_str().unwrap();
    assert!(reason.starts_with("$GAME"), "{reason}");
    assert!(reason.ends_with("is not there any more"), "{reason}");
    let run = runs(&logs_dir(folder.path())).remove(0);
    let text = fs::read_to_string(&run.logs[0].files[0]).unwrap();
    assert!(
        !text.contains("engine-check-log"),
        "a path of this machine: {text}"
    );
    let end = records.last().unwrap().common.exit_code;
    assert_eq!(end, Some(ExitCode::StalePlan.code().into()));
    // The answer for the launcher is events only, and it is whole.
    let events: Vec<_> = answer
        .lines()
        .map(|line| parse_line(line).unwrap())
        .collect();
    let exit_code = ExitCode::StalePlan.code();
    assert_eq!(events.last(), Some(&Some(Event::Finished { exit_code })));
}

#[test]
fn the_run_id_of_the_launcher_is_kept() {
    let folder = TempDir::new("engine-joined-log");
    let id = "20260101T000000000-12";
    engine(folder.path(), Some(id), &check(folder.path()));
    assert_eq!(log(folder.path()).0.run_id, id);
}

#[test]
fn a_description_leaves_no_log() {
    let folder = TempDir::new("engine-no-log");
    let answer = engine(folder.path(), None, &Invocation::Describe);
    assert_eq!(Description::from_json(&answer).unwrap().engine, "nvengine");
    assert_eq!(runs(&logs_dir(folder.path())).len(), 0);
}
