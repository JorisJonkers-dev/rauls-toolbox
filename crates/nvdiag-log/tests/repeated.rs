// SPDX-License-Identifier: GPL-3.0-only
//! A line that comes again and again costs two lines. One test, because the subscriber is global to the process.

use nvdata_testkit::TempDir;
use nvdiag_contract::log::LogLine;
use nvdiag_log::{Config, LogReader, ReadItem, Redactor, Session};
use nvdiag_testkit::{covers, ids};
use tracing::level_filters::LevelFilter;

#[test]
fn a_line_of_every_tick_is_written_once_and_then_as_a_count() {
    covers(&[ids::log::run::RUN_LOG_REPEATED]);
    let state = TempDir::new("repeated-state");
    let session = Session::start(Config {
        op: "play".into(),
        version: "0.0.0".into(),
        state_dir: Some(state.path().to_owned()),
        redactor: Redactor::new(),
        stderr_level: LevelFilter::OFF,
        write_file: true,
    });
    for tick in 0_u64..100 {
        tracing::warn!(tick, r#mod = "doors", "over budget");
        tracing::warn!(tick, r#mod = "lamps", "over budget");
        if tick == 49 {
            tracing::error!("failed");
        }
    }
    let log = session.log_path().unwrap().to_owned();
    session.finish(0);

    let lines: Vec<String> = LogReader::open(&log)
        .unwrap()
        .filter_map(|item| match item.unwrap() {
            ReadItem::Line(LogLine::Record(record)) => Some(record),
            _ => None,
        })
        .map(|record| {
            let who = record.common.mod_id.as_deref().unwrap_or("-");
            format!("{who} {} {}", record.msg, record.count())
        })
        .collect();
    assert_eq!(
        lines,
        [
            "doors over budget 1",
            "lamps over budget 1",
            "doors over budget 49",
            "lamps over budget 49",
            "- failed 1",
            "doors over budget 50",
            "lamps over budget 50",
            "- command finished 1",
        ]
    );
}
