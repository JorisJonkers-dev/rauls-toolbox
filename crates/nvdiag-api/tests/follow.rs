// SPDX-License-Identifier: GPL-3.0-only

//! Following shows what is there and then what comes, until it is cancelled.

use std::io::Write as _;

use nvbase_jobs::{CancelToken, Event, FailureKind, Outcome, Part, ProgressSink};
use nvdata_testkit::TempDir;
use nvdiag_api::{LogsRequest, Moment, logs};
use nvdiag_testkit::{covers, ids};

fn append(dir: &TempDir, file: &str, level: &str, msg: &str) {
    let path = dir.path().join(file);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    let line = format!(r#"{{"ts":"2026-01-01T00:00:00Z","level":"{level}","msg":"{msg}"}}"#);
    file.write_all((line + "\n").as_bytes()).unwrap();
}

/// Does the next step each time a part comes, and cancels after the last.
struct Script<'a> {
    seen: Vec<String>,
    steps: Vec<Box<dyn FnOnce() + 'a>>,
    cancel: CancelToken,
}

impl ProgressSink for Script<'_> {
    fn report(&mut self, _: &Event) {}

    fn part(&mut self, part: Part<'_>) {
        let value: serde_json::Value = serde_json::from_str(part.json).unwrap();
        assert!(!part.json.contains('\n') && !part.text.contains('\n'));
        let msg = value["msg"].as_str().unwrap_or(part.text);
        assert!(part.text.contains(msg));
        self.seen.push(msg.to_owned());
        if self.steps.is_empty() {
            self.cancel.cancel();
        } else {
            self.steps.remove(0)();
        }
    }
}

fn follow(dir: &TempDir, request: LogsRequest, steps: Vec<Box<dyn FnOnce() + '_>>) -> Vec<String> {
    let cancel = CancelToken::new();
    let mut script = Script {
        seen: Vec::new(),
        steps,
        cancel: cancel.clone(),
    };
    let request = LogsRequest {
        follow: true,
        ..request
    };
    let now = Moment::from_unix(0);
    let outcome = logs(&request, dir.path(), now, &mut script, &cancel);
    assert_eq!(outcome, Outcome::Cancelled);
    script.seen
}

#[test]
fn the_last_records_come_first_and_then_each_new_one() {
    covers(&[ids::log::run::RUN_LOG_FOLLOWED]);
    let dir = TempDir::new("follow");
    append(&dir, "run-1.ndjson", "warn", "of an older run");
    for msg in ["one", "two", "three"] {
        append(&dir, "run-2.ndjson", "warn", msg);
    }
    let request = LogsRequest {
        filter: Some("level >= warn".to_owned()),
        limit: Some(2),
        ..LogsRequest::default()
    };
    let steps: Vec<Box<dyn FnOnce()>> = vec![
        Box::new(|| {}),
        Box::new(|| {
            append(&dir, "run-2.ndjson", "info", "not asked for");
            append(&dir, "run-2.game-7.ndjson", "error", "joined");
        }),
        Box::new(|| append(&dir, "run-3.ndjson", "warn", "the next run")),
        Box::new(|| {
            std::fs::write(dir.path().join("run-4.ndjson"), "not a record\n").unwrap();
        }),
    ];
    let seen = follow(&dir, request, steps);
    assert_eq!(seen[..4], ["two", "three", "joined", "the next run"]);
    assert!(
        seen[4].starts_with("1 line of run-4.ndjson was skipped: "),
        "{seen:?}"
    );
}

#[test]
fn one_run_is_followed_alone() {
    let dir = TempDir::new("follow-one");
    append(&dir, "run-1.ndjson", "info", "one");
    let request = LogsRequest {
        run: Some("run-1".to_owned()),
        ..LogsRequest::default()
    };
    let steps: Vec<Box<dyn FnOnce()>> = vec![Box::new(|| {
        append(&dir, "run-2.ndjson", "info", "of another run");
        append(&dir, "run-1.ndjson", "info", "two");
    })];
    assert_eq!(follow(&dir, request, steps), ["one", "two"]);
}

#[test]
fn a_wrong_request_does_not_wait() {
    let dir = TempDir::new("follow-wrong");
    let now = Moment::from_unix(0);
    let fail = |request: LogsRequest| {
        let request = LogsRequest {
            follow: true,
            ..request
        };
        let cancel = CancelToken::new();
        let outcome = logs(&request, dir.path(), now, &mut |_: &Event| {}, &cancel);
        let Outcome::Failed(failure) = outcome else {
            panic!("{outcome:?}");
        };
        failure.kind
    };
    let count = LogsRequest {
        count_by: vec!["mod".to_owned()],
        ..LogsRequest::default()
    };
    assert_eq!(fail(count), FailureKind::Invalid);
    let missing = LogsRequest {
        run: Some("none".to_owned()),
        ..LogsRequest::default()
    };
    assert_eq!(fail(missing), FailureKind::Refused);
}
