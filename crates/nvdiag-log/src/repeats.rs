// SPDX-License-Identifier: GPL-3.0-only
//! Equal records in a short time become one that says how many there were.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use nvdiag_contract::log::{LogLine, LogRecord};

/// How long equal records are counted before the count is written.
pub const COUNT_FOR: Duration = Duration::from_secs(5);
/// The most different records that are watched.
const MAX_WATCHED: usize = 256;
/// A longer record is written every time: comparing it costs as much as writing it.
const MAX_COMPARED: usize = 4 * 1024;

struct Watched {
    since: Instant,
    /// How many came after the one that was written.
    more: u64,
    /// The latest of them.
    latest: LogRecord,
}

/// The records of the last seconds.
#[derive(Default)]
pub struct Repeats {
    watched: HashMap<String, Watched>,
}

/// The record without what differs between equal ones: when, which number and in which tick.
fn sameness(record: &LogRecord) -> Option<String> {
    let mut same = record.clone();
    same.ts = String::new();
    same.seq = None;
    same.common.tick = None;
    let text = LogLine::Record(Box::new(same)).to_json();
    (text.len() <= MAX_COMPARED).then_some(text)
}

impl Repeats {
    /// Whether to write this record now. A record that equals one of the last seconds is counted instead.
    pub fn is_new(&mut self, now: Instant, record: &LogRecord) -> bool {
        let Some(same) = sameness(record) else {
            return true;
        };
        if let Some(watched) = self.watched.get_mut(&same) {
            watched.more = watched.more.saturating_add(1);
            watched.latest = record.clone();
            return false;
        }
        if self.watched.len() < MAX_WATCHED {
            self.watched.insert(
                same,
                Watched {
                    since: now,
                    more: 0,
                    latest: record.clone(),
                },
            );
        }
        true
    }

    /// The records that stand for those counted in the time that is over, in the order of their numbers. A record that
    /// goes on coming is watched further, any other is forgotten.
    pub fn due(&mut self, now: Instant) -> Vec<LogRecord> {
        self.take(
            |watched| now.saturating_duration_since(watched.since) >= COUNT_FOR,
            now,
        )
    }

    /// The same for everything that was counted, whether its time is over or not.
    pub fn all(&mut self, now: Instant) -> Vec<LogRecord> {
        self.take(|_| true, now)
    }

    fn take(&mut self, over: impl Fn(&Watched) -> bool, now: Instant) -> Vec<LogRecord> {
        let mut records = Vec::new();
        self.watched.retain(|_, watched| {
            if !over(watched) {
                return true;
            }
            if watched.more == 0 {
                return false;
            }
            let mut record = watched.latest.clone();
            record.repeated = Some(watched.more);
            records.push(record);
            (watched.since, watched.more) = (now, 0);
            true
        });
        records.sort_by_key(|record| record.seq);
        records
    }

    /// When the count of a record has to be written, or its place becomes free.
    pub fn next_due(&self) -> Option<Instant> {
        let first = self.watched.values().map(|watched| watched.since).min()?;
        Some(first + COUNT_FOR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdiag_contract::log::Level;
    use nvdiag_testkit::{covers, ids};

    fn record(seq: u64, mod_id: &str, msg: &str) -> LogRecord {
        let mut record = LogRecord::new(&seq.to_string(), Level::Warn, "a", msg);
        record.seq = Some(seq);
        record.common.tick = Some(seq);
        record.common.mod_id = Some(mod_id.to_owned());
        record
    }

    #[test]
    fn equal_records_are_counted_and_the_latest_stands_for_them() {
        covers(&[ids::log::run::RUN_LOG_REPEATED]);
        let start = Instant::now();
        let mut repeats = Repeats::default();
        assert!(repeats.is_new(start, &record(0, "doors", "slow")));
        assert!(repeats.is_new(start, &record(1, "lamps", "slow")));
        for seq in 2..6 {
            assert!(!repeats.is_new(start, &record(seq, "doors", "slow")));
        }
        assert_eq!(repeats.due(start), []);
        assert_eq!(repeats.next_due(), Some(start + COUNT_FOR));

        let due = repeats.due(start + COUNT_FOR);
        let mut expected = record(5, "doors", "slow");
        expected.repeated = Some(4);
        assert_eq!(due, [expected]);
        // It is watched further, and forgotten when nothing more comes.
        let later = start + COUNT_FOR + COUNT_FOR;
        assert!(!repeats.is_new(later, &record(6, "doors", "slow")));
        assert_eq!(repeats.due(later)[0].repeated, Some(1));
        assert_eq!(repeats.due(later + COUNT_FOR), []);
        assert_eq!(repeats.next_due(), None);
        assert!(repeats.is_new(later, &record(7, "doors", "slow")));
    }

    #[test]
    fn at_the_end_every_count_is_given_in_order() {
        let now = Instant::now();
        let mut repeats = Repeats::default();
        for (seq, msg) in [(0, "a"), (1, "b"), (2, "c"), (3, "c"), (4, "b"), (5, "a")] {
            repeats.is_new(now, &record(seq, "m", msg));
        }
        let seqs: Vec<_> = repeats.all(now).iter().map(|r| r.seq).collect();
        assert_eq!(seqs, [Some(3), Some(4), Some(5)]);
        assert_eq!(repeats.all(now), []);
    }

    #[test]
    fn what_cannot_be_watched_is_written_every_time() {
        let now = Instant::now();
        let mut repeats = Repeats::default();
        let long = record(0, "m", &"x".repeat(MAX_COMPARED));
        assert!(repeats.is_new(now, &long) && repeats.is_new(now, &long));
        for n in 0..=MAX_WATCHED {
            assert!(repeats.is_new(now, &record(0, "m", &n.to_string())));
        }
        assert!(repeats.is_new(now, &record(0, "m", &MAX_WATCHED.to_string())));
        assert!(!repeats.is_new(now, &record(0, "m", "0")));
    }
}
