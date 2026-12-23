// SPDX-License-Identifier: GPL-3.0-only
//! Many threads log at once: every record is in the file once, in the order of its number. One test, because the
//! subscriber is global to the process.

use nvdata_testkit::TempDir;
use nvdiag_contract::log::LogLine;
use nvdiag_log::{Config, LogReader, ReadItem, Redactor, Session, runs};
use nvdiag_testkit::{covers, ids};
use tracing::level_filters::LevelFilter;

#[test]
fn records_of_many_threads_are_numbered_in_order_and_losses_are_told() {
    const THREADS: u64 = 4;
    const EACH: u64 = 2_000;
    covers(&[ids::log::run::RUN_LOG_BOUNDED]);
    let state = TempDir::new("threads-state");
    let session = Session::start(Config {
        op: "play".into(),
        version: "0.0.0".into(),
        state_dir: Some(state.path().to_owned()),
        redactor: Redactor::new(),
        stderr_level: LevelFilter::OFF,
        write_file: true,
    });
    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            scope.spawn(move || {
                for n in 0..EACH {
                    tracing::info!(thread, n, "one of many");
                }
            });
        }
    });
    let logs = session.log_path().unwrap().parent().unwrap().to_owned();
    session.finish(0);

    let (mut seqs, mut lost, mut finished) = (Vec::new(), 0, 0);
    for file in runs(&logs)
        .iter()
        .flat_map(|run| &run.logs)
        .flat_map(|log| &log.files)
    {
        for item in LogReader::open(file).unwrap() {
            match item.unwrap() {
                ReadItem::Line(LogLine::Record(record)) => {
                    seqs.push(record.seq.unwrap());
                    if record.msg.starts_with("records were lost") {
                        lost += record.fields["info"].as_u64().unwrap();
                    }
                    finished += u32::from(record.msg == "command finished");
                }
                ReadItem::Line(_) => {}
                bad @ ReadItem::Malformed { .. } => panic!("{bad:?}"),
            }
        }
    }
    assert!(seqs.is_sorted_by(|a, b| a < b));
    assert_eq!(finished, 1);
    // A machine that is slow today may lose some, but it says how many.
    let notices = seqs.last().unwrap() + 1 - THREADS * EACH - 1;
    assert_eq!(seqs.len() as u64 + lost, THREADS * EACH + 1 + notices);
}
