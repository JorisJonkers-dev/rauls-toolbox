// SPDX-License-Identifier: GPL-3.0-only

//! The job over a folder of logs made by the test.

use std::path::Path;

use nvbase_jobs::{CancelToken, Failure, FailureKind, NoProgress, Outcome};
use nvdata_testkit::TempDir;
use nvdiag_api::{LogsOutcome, LogsRequest, logs};
use nvdiag_contract::log::{Level, LogLine, LogRecord};
use nvdiag_core::query::Moment;
use nvdiag_testkit::{covers, ids};

const NOW: &str = "2026-01-01T12:00:00Z";

fn record(minute: u32, level: Level, mod_id: &str, msg: &str) -> LogRecord {
    let mut record = LogRecord::new(&format!("2026-01-01T11:{minute:02}:00Z"), level, "a", msg);
    record.common.mod_id = (!mod_id.is_empty()).then(|| mod_id.to_owned());
    record
}

fn write(folder: &Path, run: &str, records: &[LogRecord], rest: &str) {
    let mut text: String = records
        .iter()
        .map(|record| LogLine::Record(Box::new(record.clone())).to_json() + "\n")
        .collect();
    text.push_str(rest);
    std::fs::write(folder.join(format!("{run}.ndjson")), text).unwrap();
}

/// Two runs: an older one, and one with a line that was cut off.
fn folder() -> TempDir {
    let dir = TempDir::new("logs-job");
    write(
        dir.path(),
        "20260101T110000000-1",
        &[record(1, Level::Info, "", "old")],
        "",
    );
    let mut many = record(20, Level::Warn, "doors", "slow");
    many.repeated = Some(40);
    write(
        dir.path(),
        "20260101T111000000-2",
        &[
            record(10, Level::Info, "", "start"),
            many,
            record(30, Level::Warn, "doors", "slow"),
            record(50, Level::Error, "lamps", "failed"),
        ],
        r#"{"ts":"2026-01-01T11:5"#,
    );
    dir
}

fn ask(folder: &TempDir, request: &LogsRequest) -> Result<LogsOutcome, Failure> {
    let now = Moment::parse(NOW).unwrap();
    match logs(
        request,
        folder.path(),
        now,
        &mut NoProgress,
        &CancelToken::new(),
    ) {
        Outcome::Completed(outcome) => Ok(outcome),
        Outcome::Failed(failure) => Err(failure),
        Outcome::Cancelled => panic!("cancelled"),
    }
}

fn messages(outcome: &LogsOutcome) -> Vec<&str> {
    outcome.records.iter().map(|r| r.msg.as_str()).collect()
}

#[test]
fn the_last_run_is_shown_and_a_cut_line_is_reported() {
    covers(&[ids::log::show::SHOWN]);
    let outcome = ask(&folder(), &LogsRequest::default()).unwrap();
    assert_eq!(outcome.runs, ["20260101T111000000-2"]);
    assert_eq!(messages(&outcome), ["start", "slow", "slow", "failed"]);
    assert_eq!(outcome.unreadable.len(), 1);
    assert_eq!(outcome.unreadable[0].lines, Some(1));
    assert!(outcome.unreadable[0].reason.starts_with("line 5:"));
}

#[test]
fn a_filter_a_time_and_a_limit_narrow_what_is_shown() {
    covers(&[ids::log::show::FILTERED]);
    let dir = folder();
    let request = LogsRequest {
        filter: Some("level >= warn".to_owned()),
        since: Some("45m".to_owned()),
        ..LogsRequest::default()
    };
    let outcome = ask(&dir, &request).unwrap();
    assert_eq!(messages(&outcome), ["slow", "slow", "failed"]);
    let request = LogsRequest {
        since: Some("30m".to_owned()),
        limit: Some(1),
        ..request
    };
    let outcome = ask(&dir, &request).unwrap();
    assert_eq!((messages(&outcome), outcome.matched), (vec!["failed"], 2));
}

#[test]
fn records_are_counted_by_key_with_their_repeats() {
    covers(&[ids::log::show::COUNTED]);
    let request = LogsRequest {
        run: Some("all".to_owned()),
        count_by: vec!["mod".to_owned(), "level".to_owned()],
        ..LogsRequest::default()
    };
    let outcome = ask(&folder(), &request).unwrap();
    assert_eq!(outcome.records, []);
    let counts: Vec<(Option<&str>, u64)> = outcome
        .counts
        .iter()
        .map(|c| (c.values[0].as_deref(), c.count))
        .collect();
    assert_eq!(counts, [(Some("doors"), 41), (None, 2), (Some("lamps"), 1)]);
}

#[test]
fn a_run_is_found_by_its_id_or_the_start_of_it() {
    let dir = folder();
    let ask = |run: &str| {
        ask(
            &dir,
            &LogsRequest {
                run: Some(run.to_owned()),
                ..LogsRequest::default()
            },
        )
    };
    assert_eq!(messages(&ask("20260101T1100").unwrap()), ["old"]);
    assert_eq!(messages(&ask("20260101T110000000-1").unwrap()), ["old"]);
    for bad in ["20260101", "2025", ""] {
        assert_eq!(ask(bad).unwrap_err().kind, FailureKind::Refused, "{bad}");
    }
}

#[test]
fn a_request_that_cannot_be_read_is_refused_with_the_reason() {
    let dir = folder();
    for (request, reason) in [
        (
            LogsRequest {
                filter: Some("level >= loud".to_owned()),
                ..LogsRequest::default()
            },
            "at position 10",
        ),
        (
            LogsRequest {
                since: Some("yesterday".to_owned()),
                ..LogsRequest::default()
            },
            "not a time",
        ),
        (
            LogsRequest {
                count_by: vec!["colour".to_owned()],
                ..LogsRequest::default()
            },
            "`colour` is not a key",
        ),
        (
            LogsRequest {
                limit: Some(0),
                ..LogsRequest::default()
            },
            "from 1 to",
        ),
    ] {
        let failure = ask(&dir, &request).unwrap_err();
        assert_eq!(failure.kind, FailureKind::Invalid);
        assert!(failure.summary.contains(reason), "{failure}");
    }
}

#[test]
fn an_empty_folder_has_no_last_run() {
    let dir = TempDir::new("logs-empty");
    let failure = ask(&dir, &LogsRequest::default()).unwrap_err();
    assert_eq!(failure.kind, FailureKind::Refused);
}

#[test]
fn a_cancelled_job_stops() {
    let dir = folder();
    let cancel = CancelToken::new();
    cancel.cancel();
    let outcome = logs(
        &LogsRequest::default(),
        dir.path(),
        Moment::parse(NOW).unwrap(),
        &mut NoProgress,
        &cancel,
    );
    assert_eq!(outcome, Outcome::Cancelled);
}

#[test]
fn every_file_of_a_long_run_is_read_in_order() {
    covers(&[ids::log::show::SHOWN]);
    let dir = folder();
    let id = "20260101T112000000-3";
    let one = |n: u32, msg: &str| record(n, Level::Info, "", msg);
    write(dir.path(), &format!("{id}.0002"), &[one(3, "third")], "x");
    write(dir.path(), id, &[one(1, "first")], "");
    write(dir.path(), &format!("{id}.0001"), &[one(2, "second")], "");
    let outcome = ask(&dir, &LogsRequest::default()).unwrap();
    assert_eq!(outcome.runs, [id]);
    assert_eq!(messages(&outcome), ["first", "second", "third"]);
    assert_eq!(outcome.unreadable[0].file, format!("{id}.0002.ndjson"));
}

#[test]
fn the_programs_of_a_run_are_read_as_one_log() {
    covers(&[ids::log::show::SHOWN]);
    let dir = folder();
    let id = "20260101T112000000-3";
    let one = |n: u32, msg: &str| record(n, Level::Info, "", msg);
    write(dir.path(), id, &[one(1, "start"), one(4, "end")], "");
    write(
        dir.path(),
        &format!("{id}.game-7"),
        &[one(2, "loading"), one(3, "loaded")],
        "x\ny",
    );
    let outcome = ask(&dir, &LogsRequest::default()).unwrap();
    assert_eq!(outcome.runs, [id]);
    assert_eq!(messages(&outcome), ["start", "loading", "loaded", "end"]);
    assert_eq!(outcome.unreadable.len(), 1);
    assert_eq!(outcome.unreadable[0].file, format!("{id}.game-7.ndjson"));
    assert_eq!(outcome.unreadable[0].lines, Some(2));
}
