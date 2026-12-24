// SPDX-License-Identifier: GPL-3.0-only

//! The run log of a program that starts it as the engine does. A log belongs to a whole process, so
//! each test starts this test program again with an order in its environment.

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use nvdata_testkit::TempDir;
use nvdiag_contract::log::{Level, LogHeader, LogLine, LogRecord};
use nvdiag_log::{LogReader, ReadItem, logs_dir, runs};
use nvengine_app::run_log;
use nvplay_contract::invoke::Invocation;

const ORDER: &str = "RUN_LOG_TEST_ORDER";
const RUN_ID: &str = "20260101T000000000-12";

/// What the other tests start: it does nothing unless it has an order. The order is the command
/// line, with `panic` at the end when the program is to panic.
#[test]
fn the_program_that_the_tests_start() {
    let Ok(order) = std::env::var(ORDER) else {
        return;
    };
    let words: Vec<&str> = order.split(' ').collect();
    let line = words.iter().filter(|word| **word != "panic");
    let invocation = Invocation::parse(line.map(OsString::from));
    let log = run_log::start(invocation.as_ref().ok());
    assert!(!words.contains(&"panic"), "a mistake in the engine");
    tracing::warn!(place = 7, "something happened");
    log.finish(4);
}

/// Starts the program with this order and returns the logs it left, each with its name.
fn logs(
    state: &Path,
    order: &str,
    run_id: Option<&str>,
) -> Vec<(String, LogHeader, Vec<LogRecord>)> {
    let mut program = Command::new(std::env::current_exe().unwrap());
    program
        .args(["--exact", "the_program_that_the_tests_start"])
        .env(ORDER, order)
        .env("NVMOD_STATE_DIR", state)
        .env_remove("NVMOD_LOG")
        .env_remove("NVMOD_RUN_ID");
    if let Some(id) = run_id {
        program.env("NVMOD_RUN_ID", id);
    }
    let output = program.output().unwrap();
    assert_eq!(output.status.success(), !order.contains("panic"));
    let all = runs(&logs_dir(state)).into_iter().flat_map(|run| run.logs);
    all.map(|log| {
        let mut header = None;
        let mut records = Vec::new();
        for item in LogReader::open(&log.files[0]).unwrap() {
            match item.unwrap() {
                ReadItem::Line(LogLine::Header(line)) => header = Some(line),
                ReadItem::Line(LogLine::Record(record)) => records.push(*record),
                other => panic!("{other:?}"),
            }
        }
        (log.name, header.unwrap(), records)
    })
    .collect()
}

#[test]
fn a_check_and_a_game_leave_a_log_with_what_happened_and_how_it_ended() {
    for verb in ["check", "play"] {
        let state = TempDir::new("engine-log");
        let logs = logs(state.path(), &format!("{verb} --plan gone.json"), None);
        let [(name, header, records)] = &logs[..] else {
            panic!("one log: {logs:?}")
        };
        assert_eq!(name, &header.run_id);
        let warning = records.iter().find(|one| one.level == Level::Warn).unwrap();
        assert_eq!(warning.msg, "something happened");
        assert_eq!(warning.fields["place"], 7);
        assert_eq!(warning.common.op.as_deref(), Some(verb));
        assert_eq!(records.last().unwrap().common.exit_code, Some(4));
    }
}

#[test]
fn the_engine_writes_into_the_run_of_its_launcher() {
    let state = TempDir::new("engine-log-joined");
    let logs = logs(state.path(), "play --plan gone.json", Some(RUN_ID));
    let [(name, header, records)] = &logs[..] else {
        panic!("one log: {logs:?}")
    };
    // The log beside the one of the launcher has the name of the program.
    assert!(
        name.starts_with(&format!("{RUN_ID}.{}-", header.program)),
        "{name}"
    );
    assert_eq!(header.run_id, RUN_ID);
    assert_eq!(records.last().unwrap().common.exit_code, Some(4));
}

#[test]
fn a_panic_ends_up_in_the_log() {
    let state = TempDir::new("engine-log-panic");
    let logs = logs(state.path(), "play --plan gone.json panic", None);
    let last = logs[0].2.last().unwrap();
    assert_eq!(last.level, Level::Error);
    let panic = last.fields["panic"].as_str().unwrap();
    assert!(panic.contains("a mistake in the engine"), "{panic}");
}

#[test]
fn a_question_and_a_wrong_command_line_leave_no_log() {
    let state = TempDir::new("engine-log-quiet");
    for order in ["describe", "start the game"] {
        assert!(logs(state.path(), order, None).is_empty(), "{order}");
    }
}
