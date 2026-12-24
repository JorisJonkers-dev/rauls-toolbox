// SPDX-License-Identifier: GPL-3.0-only
//! Debug records come into the log with an error, and the filter can change. One test, because the subscriber is
//! global to the process.

use nvdata_testkit::TempDir;
use nvdiag_contract::log::LogLine;
use nvdiag_log::{Config, LogReader, ReadItem, Redactor, Session};
use nvdiag_testkit::{covers, ids};
use tracing::level_filters::LevelFilter;

#[test]
fn debug_records_come_with_an_error_and_the_filter_can_change() {
    covers(&[ids::log::run::RUN_LOG_RECENT, ids::log::run::RUN_LOG_FILTER]);
    let state = TempDir::new("recent-state");
    let session = Session::start(Config {
        op: "play".into(),
        version: "0.0.0".into(),
        state_dir: Some(state.path().to_owned()),
        redactor: Redactor::new(),
        stderr_level: LevelFilter::OFF,
        write_file: true,
    });
    tracing::debug!("kept one");
    tracing::trace!("too detailed");
    tracing::info!("written");
    tracing::debug!("kept two");
    tracing::error!("failed");
    tracing::debug!("needed later");
    session.set_filter("off,recent=trace".parse().unwrap());
    tracing::trace!("now written");
    session.set_filter("info,noisy=off".parse().unwrap());
    tracing::debug!(target: "noisy", "off is off");
    tracing::debug!("kept three");
    tracing::error!("failed again");
    session.set_filter("off".parse().unwrap());
    tracing::info!("not written");
    let log = session.log_path().unwrap().to_owned();
    session.finish(0);

    let lines: Vec<String> = LogReader::open(&log)
        .unwrap()
        .map(|item| match item.unwrap() {
            ReadItem::Line(LogLine::Record(record)) => {
                format!("{} {}", record.seq.unwrap(), record.msg)
            }
            ReadItem::Line(LogLine::Late(mark)) => format!("late {}", mark.records),
            ReadItem::Line(LogLine::Header(_)) => "header".to_owned(),
            bad @ ReadItem::Malformed { .. } => panic!("{bad:?}"),
        })
        .collect();
    assert_eq!(
        lines,
        [
            "header",
            "1 written",
            "late 2",
            "0 kept one",
            "2 kept two",
            "3 failed",
            "5 now written",
            "late 2",
            "4 needed later",
            "6 kept three",
            "7 failed again",
        ]
    );
    assert_eq!(std::fs::read_dir(log.parent().unwrap()).unwrap().count(), 1);
}
