// SPDX-License-Identifier: GPL-3.0-only
//! What a program logs is read back with its types. One test, because the subscriber is global to the process.

use nvdata_testkit::TempDir;
use nvdiag_contract::log::{Level, LogLine, LogRecord};
use nvdiag_log::{Config, KEY_MASK, LogReader, ReadItem, Redactor, Session, runs};
use nvdiag_testkit::{covers, ids};
use serde_json::json;
use tracing::level_filters::LevelFilter;

fn log_values() {
    {
        let _span =
            tracing::info_span!("deliver", tick = 7_u64, "mod" = "doors", queue = 3).entered();
        tracing::warn!(
            spent_us = 412,
            ratio = 1.5,
            late = true,
            hook = "damage",
            "log.line" = "x",
            log_line = "y",
            nan = f64::NAN,
            long = "é".repeat(100_000),
            level = "loud",
            exit_code = "none",
            "over budget"
        );
    }
    tracing::info!(
        password = "hunter2",
        token = 1234,
        password_pin = 4321,
        "api.key" = "s3cr3t",
        has_token = true,
        session = 42,
        r#"signed in with password="correct horse staple" at `/srv/elsewhere/x`"#
    );
    let share = std::path::PathBuf::from(r"\\nas\games\private-share");
    tracing::info!(share = ?share, note = %format!("{share:?}"), "a share through Debug");
}

fn check_types(first: &LogRecord) {
    assert_eq!(
        (first.level, first.msg.as_str()),
        (Level::Warn, "over budget")
    );
    assert_eq!(first.target, "typed");
    assert_eq!(first.spans, ["run", "deliver"]);
    assert_eq!(first.common.tick, Some(7));
    assert_eq!(first.common.mod_id.as_deref(), Some("doors"));
    assert_eq!(first.common.op.as_deref(), Some("mods list"));
    let mut fields = first.fields.clone();
    let long = fields.remove("long").unwrap();
    let long = long.as_str().unwrap();
    assert!(long.len() < 70_000 && long.ends_with("é [cut]"));
    assert_eq!(
        serde_json::Value::Object(fields),
        json!({
            "queue": 3, "spent_us": 412, "ratio": 1.5, "late": true, "hook": "damage",
            "log_line": "x", "log_line_": "y", "nan": "NaN", "level_": "loud", "exit_code_": "none",
        })
    );
}

fn check_secrets(record: &LogRecord) {
    for name in ["password", "token", "password_pin", "api_key"] {
        assert_eq!(record.fields[name], KEY_MASK, "{name}");
    }
    assert_eq!(record.fields["has_token"], true);
    assert_eq!(record.common.session, None);
    assert_eq!(record.fields["session_"], 42);
    assert_eq!(
        record.msg,
        r#"signed in with password="[redacted]" at `<path>`"#
    );
}

#[test]
fn values_keep_their_type_and_secrets_are_masked_by_name() {
    covers(&[
        ids::log::run::RUN_LOG_TYPED,
        ids::log::run::RUN_LOG_SECRET_FIELDS,
    ]);
    let state = TempDir::new("typed-state");
    let session = Session::start(Config {
        op: "mods list".into(),
        version: "1.2.3".into(),
        state_dir: Some(state.path().to_owned()),
        redactor: Redactor::new(),
        stderr_level: LevelFilter::OFF,
        write_file: true,
    });
    log_values();
    let id = session.run_id().to_owned();
    std::thread::spawn(|| tracing::error!("from another thread"))
        .join()
        .unwrap();
    session.finish(0);

    let files = runs(&state.path().join("logs"));
    assert_eq!(files.len(), 1);
    let lines: Vec<LogLine> = LogReader::open(&files[0].logs[0].files[0])
        .unwrap()
        .map(|item| match item.unwrap() {
            ReadItem::Line(line) => line,
            bad @ ReadItem::Malformed { .. } => panic!("{bad:?}"),
        })
        .collect();
    let LogLine::Header(header) = &lines[0] else {
        panic!("the first line is no header");
    };
    assert_eq!((header.log_schema, header.version.as_str()), (2, "1.2.3"));
    assert_eq!(header.run_id, id);
    let records: Vec<&LogRecord> = lines[1..]
        .iter()
        .map(|line| match line {
            LogLine::Record(record) => record.as_ref(),
            other => panic!("{other:?}"),
        })
        .collect();

    check_types(records[0]);
    check_secrets(records[1]);
    let text = std::fs::read_to_string(&files[0].logs[0].files[0]).unwrap();
    assert!(!text.contains("private-share"), "{text}");

    // A thread outside the span of the run still says which run it belongs to, and the numbers rise.
    assert_eq!(records[3].msg, "from another thread");
    assert!(
        records
            .iter()
            .all(|r| r.run_id.as_deref() == Some(id.as_str()))
    );
    let numbers: Vec<_> = records.iter().filter_map(|r| r.seq).collect();
    assert_eq!(numbers, (0..5).collect::<Vec<_>>());
}
