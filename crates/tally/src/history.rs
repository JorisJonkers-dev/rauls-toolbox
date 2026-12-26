// SPDX-License-Identifier: GPL-3.0-only
//! The series of the progress site: how many features of each track were in each stage, for each day the site was
//! made. It stores counts and never shares, because the total they are a share of changes.

use crate::catalogue::Error;
use crate::date::Date;
use crate::progress::Progress;
use crate::stage::{Stage, StageCounts};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const SCHEMA: &str = "tally-history.v1";

/// The days, the oldest first, each at most once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct History {
    schema: String,
    days: Vec<Day>,
}

/// The counts of one day.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Day {
    pub date: Date,
    /// Whether there were test results; without them nothing is proven.
    pub results: bool,
    /// By track id.
    pub tracks: BTreeMap<String, DayCounts>,
}

/// The features of a track in each stage. The total is their sum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DayCounts {
    pub not_built: usize,
    pub built: usize,
    pub tested: usize,
    pub proven: usize,
}

impl DayCounts {
    fn of(c: &StageCounts) -> Self {
        DayCounts {
            not_built: c.of(Stage::NotBuilt),
            built: c.of(Stage::Built),
            tested: c.of(Stage::Tested),
            proven: c.of(Stage::Proven),
        }
    }

    /// How many features are in this stage or further.
    #[must_use]
    pub fn from(&self, stage: Stage) -> usize {
        let further = [
            (Stage::NotBuilt, self.not_built),
            (Stage::Built, self.built),
            (Stage::Tested, self.tested),
            (Stage::Proven, self.proven),
        ];
        further
            .iter()
            .filter(|(s, _)| *s >= stage)
            .map(|(_, n)| n)
            .sum()
    }
}

impl Default for History {
    fn default() -> Self {
        History {
            schema: SCHEMA.into(),
            days: Vec::new(),
        }
    }
}

impl History {
    #[must_use]
    pub fn days(&self) -> &[Day] {
        &self.days
    }

    /// Adds the counts of a day. A later run of the last day replaces its counts.
    ///
    /// # Errors
    /// When the day is before the last one: its counts would be of another state than the day says.
    pub fn record(&mut self, date: Date, p: &Progress) -> Result<(), String> {
        if let Some(last) = self.days.last().map(|d| d.date) {
            if date < last {
                return Err(format!(
                    "the history already goes up to {last}, so {date} cannot be added"
                ));
            }
            self.days.retain(|d| d.date != date);
        }
        self.days.push(Day {
            date,
            results: p.results,
            tracks: p
                .tracks
                .iter()
                .map(|t| (t.id.clone(), DayCounts::of(&t.counts)))
                .collect(),
        });
        Ok(())
    }
}

/// Parses the text of a history file.
///
/// # Errors
/// When it is of another schema or has another form, or its days are not in order.
pub fn parse(text: &str) -> Result<History, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if value.get("schema").and_then(serde_json::Value::as_str) != Some(SCHEMA) {
        return Err(format!("not a {SCHEMA} document"));
    }
    let history: History = serde_json::from_value(value).map_err(|e| e.to_string())?;
    for pair in history.days.windows(2) {
        if pair[0].date >= pair[1].date {
            return Err(format!(
                "{} comes after {}; the days go from the oldest to the newest, each once",
                pair[1].date, pair[0].date
            ));
        }
    }
    Ok(history)
}

/// Reads a history file.
///
/// # Errors
/// When it cannot be read, or as [`parse`]. A missing file is an error too, since a new series in its place would lose
/// every day before.
pub fn load(path: &Path) -> Result<History, Error> {
    let at = |e: String| format!("{}: {e}", path.display());
    let text = fs::read_to_string(path).map_err(|e| Error::Run(at(e.to_string())))?;
    parse(&text).map_err(|e| Error::Data(at(e)))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::own::{covers, ids};
    use crate::progress::TrackRow;
    use crate::stage::counts;

    pub(crate) fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    fn progress(results: bool, c: StageCounts) -> Progress {
        Progress {
            schema: crate::progress::SCHEMA,
            tool: "tally test".into(),
            date: None,
            results,
            sources: Vec::new(),
            tooling: Vec::new(),
            apart: Vec::new(),
            tracks: vec![TrackRow {
                id: "raul".into(),
                title: "Raul".into(),
                summary: None,
                counts: c,
                catalogues: Vec::new(),
                empty_catalogues: Vec::new(),
                capabilities: Vec::new(),
            }],
            without_track: Vec::new(),
            broken: Vec::new(),
        }
    }

    #[test]
    fn each_day_keeps_the_counts_of_each_stage_and_no_share() {
        covers(&[ids::history::series::COUNTS]);
        let mut h = History::default();
        h.record(day("2026-12-24"), &progress(false, counts(4, 3, 2, 0)))
            .unwrap();
        h.record(day("2027-01-02"), &progress(true, counts(1, 3, 2, 5)))
            .unwrap();
        let want = r#"{"schema":"tally-history.v1","days":[{"date":"2026-12-24","results":false,"tracks":{"raul":{"not_built":4,"built":3,"tested":2,"proven":0}}},{"date":"2027-01-02","results":true,"tracks":{"raul":{"not_built":1,"built":3,"tested":2,"proven":5}}}]}"#;
        let text = serde_json::to_string(&h).unwrap();
        assert_eq!(text, want);
        assert_eq!(parse(&text), Ok(h));
    }

    #[test]
    fn a_later_run_of_a_day_replaces_it_and_an_earlier_day_is_refused() {
        covers(&[ids::history::series::DAY]);
        let mut h = History::default();
        for d in ["2026-12-23", "2026-12-24"] {
            h.record(day(d), &progress(false, counts(1, 0, 0, 0)))
                .unwrap();
        }
        h.record(day("2026-12-24"), &progress(false, counts(0, 1, 0, 0)))
            .unwrap();
        assert_eq!(h.days().len(), 2);
        assert_eq!(h.days()[0].tracks["raul"].not_built, 1);
        assert_eq!(h.days()[1].tracks["raul"].built, 1);
        let before = h.clone();
        let e = h
            .record(day("2026-12-23"), &progress(false, counts(0, 0, 0, 1)))
            .unwrap_err();
        assert!(e.contains("goes up to 2026-12-24, so 2026-12-23"), "{e}");
        assert_eq!(h, before);
    }

    #[test]
    fn a_file_that_is_no_history_is_refused_and_loses_no_key() {
        covers(&[ids::history::series::FILE]);
        let one = |day: &str| format!(r#"{{"date":"{day}","results":false,"tracks":{{}}}}"#);
        let file = |days: &str| format!(r#"{{"schema":"{SCHEMA}","days":[{days}]}}"#);
        assert!(parse(&file(&one("2026-12-24"))).is_ok());
        for (text, says) in [
            (String::new(), "EOF"),
            ("[]".into(), "not a tally-history.v1"),
            (file("").replace("v1", "v2"), "not a tally-history.v1"),
            (file(&one("2026-02-30")), "is not a day"),
            (
                file(&(one("2026-12-24") + "," + &one("2026-12-24"))),
                "each once",
            ),
            (
                file(&(one("2026-12-24") + "," + &one("2026-12-01"))),
                "2026-12-01 comes after",
            ),
            (file("").replace("days", "weeks"), "unknown field `weeks`"),
            (
                file(&one("2026-12-24").replace("results", "tests")),
                "unknown field `tests`",
            ),
        ] {
            let e = parse(&text).unwrap_err();
            assert!(e.contains(says), "{text}: {e}");
        }
    }

    #[test]
    fn a_stage_and_further_adds_up() {
        covers(&[ids::history::series::COUNTS]);
        let c = DayCounts::of(&counts(8, 4, 2, 1));
        assert_eq!(Stage::ALL.map(|s| c.from(s)), [15, 7, 3, 1]);
    }
}
