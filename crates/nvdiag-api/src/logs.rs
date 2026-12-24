// SPDX-License-Identifier: GPL-3.0-only

//! The job that shows the run logs.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path as FilePath;
use std::time::Duration;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvdiag_contract::log::{LogLine, LogRecord};
use nvdiag_core::query::{LogQuery, Moment, Path};
use nvdiag_log::{LogReader, ReadItem, Run};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How many records are shown when the request does not say.
pub const DEFAULT_LIMIT: u32 = 200;
/// The most records that one request can show.
pub const MAX_LIMIT: u32 = 100_000;
/// The most different counts that are kept in memory.
const MAX_GROUPS: usize = 100_000;
/// How many lines are read between two looks at the cancel token.
const LINES_PER_CHECK: u64 = 1024;

/// What `logs` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LogsRequest {
    /// The run to read: `last`, `all`, or a run id or the start of one. Without it, the last run.
    pub run: Option<String>,
    /// Which records to show, such as `level >= warn and mod = "better-doors"`. Without it, all of them.
    pub filter: Option<String>,
    /// Only what happened this long ago or less, such as `30s`, `10m`, `2h` or `3d`.
    pub since: Option<String>,
    /// Count the records by these keys instead of showing them, such as `mod` or `fields.hook`.
    pub count_by: Vec<String>,
    /// The most records or counts to show. The newest records and the highest counts stay.
    pub limit: Option<u32>,
}

/// How many events had the same values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct LogCount {
    /// The value of each key asked for, in that order. A record that lacks the key has none.
    pub values: Vec<Option<String>>,
    /// The number of events. A record that stands for several equal ones counts for all of them.
    pub count: u64,
}

/// Lines of one file that are not records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Unreadable {
    /// The name of the file. A run has more than one when it was long.
    pub file: String,
    /// How many lines were skipped. None when the file itself could not be read to its end.
    pub lines: Option<u64>,
    /// What was wrong with the first of them.
    pub reason: String,
}

/// What the logs say.
#[derive(Debug, Clone, Default, PartialEq, Serialize, JsonSchema)]
pub struct LogsOutcome {
    /// The runs that were read, the oldest first.
    pub runs: Vec<String>,
    /// How many records matched. More than are shown when there were too many.
    pub matched: u64,
    /// The keys that were counted by, when the request named any.
    pub count_by: Vec<String>,
    /// The records, the oldest first. Empty when they were counted.
    pub records: Vec<LogRecord>,
    /// The counts, the highest first.
    pub counts: Vec<LogCount>,
    /// How many different counts there are. More than are shown when there were too many.
    pub groups: u64,
    /// What could not be read.
    pub unreadable: Vec<Unreadable>,
}

/// A length of time such as `10m`.
fn duration(text: &str) -> Option<Duration> {
    let text = text.trim();
    let (number, unit) = text.split_at_checked(text.len().checked_sub(1)?)?;
    let seconds = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86_400,
        _ => return None,
    };
    let number: u64 = number.parse().ok()?;
    number.checked_mul(seconds).map(Duration::from_secs)
}

/// The runs that the request names, the oldest first. The last run is the last one before this very run.
fn choose(mut runs: Vec<Run>, run: &str) -> Result<Vec<Run>, Failure> {
    match run {
        "all" => Ok(runs),
        "last" => runs
            .into_iter()
            .rfind(|run| nvdiag_log::run_id() != Some(run.id.as_str()))
            .map(|run| vec![run])
            .ok_or_else(|| Failure::refused("there is no run log yet")),
        id => {
            if let Some(exact) = runs.iter().find(|run| run.id == id) {
                return Ok(vec![exact.clone()]);
            }
            runs.retain(|run| !id.is_empty() && run.id.starts_with(id));
            match runs.len() {
                0 => Err(Failure::refused(format!("there is no run log `{id}`"))),
                1 => Ok(runs),
                n => Err(Failure::refused(format!(
                    "`{id}` is the start of {n} run ids; give more of it"
                ))),
            }
        }
    }
}

/// A request whose texts were read.
struct Wanted {
    query: Option<LogQuery>,
    from: Option<Moment>,
    keys: Vec<Path>,
    limit: usize,
}

impl Wanted {
    fn read(request: &LogsRequest, now: Moment) -> Result<Self, Failure> {
        let query = request
            .filter
            .as_deref()
            .map(LogQuery::parse)
            .transpose()
            .map_err(|error| Failure::invalid(format!("the filter is wrong {error}")))?;
        let from = match request.since.as_deref() {
            None => None,
            Some(text) => Some(now.earlier(duration(text).ok_or_else(|| {
                Failure::invalid(format!("`{text}` is not a time such as 30s, 10m, 2h or 3d"))
            })?)),
        };
        let keys = request
            .count_by
            .iter()
            .map(|key| {
                Path::parse(key)
                    .map_err(|error| Failure::invalid(format!("`{key}` is not a key {error}")))
            })
            .collect::<Result<_, _>>()?;
        let limit = request.limit.unwrap_or(DEFAULT_LIMIT);
        if limit == 0 || limit > MAX_LIMIT {
            return Err(Failure::invalid(format!(
                "the limit is a number from 1 to {MAX_LIMIT}"
            )));
        }
        Ok(Self {
            query,
            from,
            keys,
            limit: usize::try_from(limit).unwrap_or(usize::MAX),
        })
    }

    fn takes(&self, record: &LogRecord) -> bool {
        // A time that cannot be read is not known to be recent, as in the query language.
        let recent = self
            .from
            .is_none_or(|from| Moment::parse(&record.ts).is_some_and(|ts| ts >= from));
        recent
            && self
                .query
                .as_ref()
                .is_none_or(|query| query.matches(record))
    }
}

/// Why reading stopped before the end.
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Cancelled,
    TooManyGroups,
}

/// What was found so far.
#[derive(Default)]
struct Found {
    matched: u64,
    records: VecDeque<LogRecord>,
    counts: BTreeMap<Vec<Option<String>>, u64>,
    unreadable: Vec<Unreadable>,
}

impl Found {
    fn add(&mut self, record: LogRecord, wanted: &Wanted) -> Result<(), Stop> {
        self.matched += 1;
        if wanted.keys.is_empty() {
            if self.records.len() == wanted.limit {
                self.records.pop_front();
            }
            self.records.push_back(record);
        } else {
            let values = wanted.keys.iter().map(|key| key.text(&record)).collect();
            let count = self.counts.entry(values).or_default();
            *count = count.saturating_add(record.count());
            if self.counts.len() > MAX_GROUPS {
                return Err(Stop::TooManyGroups);
            }
        }
        Ok(())
    }

    /// Reads one file.
    fn read(&mut self, file: &FilePath, wanted: &Wanted, cancel: &CancelToken) -> Result<(), Stop> {
        let mut skipped = 0;
        let mut reason = None;
        let mut whole = true;
        match LogReader::open(file) {
            Ok(reader) => {
                for (at, item) in (0_u64..).zip(reader) {
                    if at % LINES_PER_CHECK == 0 && cancel.is_cancelled() {
                        return Err(Stop::Cancelled);
                    }
                    match item {
                        Ok(ReadItem::Line(LogLine::Record(record))) => {
                            if wanted.takes(&record) {
                                self.add(*record, wanted)?;
                            }
                        }
                        Ok(ReadItem::Line(LogLine::Header(_) | LogLine::Late(_))) => {}
                        Ok(ReadItem::Malformed {
                            number,
                            reason: why,
                        }) => {
                            skipped += 1;
                            reason.get_or_insert_with(|| format!("line {number}: {why}"));
                        }
                        Err(error) => {
                            whole = false;
                            reason = Some(error.to_string());
                        }
                    }
                }
            }
            Err(error) => {
                whole = false;
                reason = Some(error.to_string());
            }
        }
        if let Some(reason) = reason {
            self.unreadable.push(Unreadable {
                file: file
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                lines: whole.then_some(skipped),
                reason,
            });
        }
        Ok(())
    }
}

/// Reads the run logs in the folder `folder` and gives the records that `request` asks for, or their counts. `now` is
/// the present time, for `since`.
///
/// A line that is not a record is skipped and reported, and so is a file that cannot be read.
///
/// # Errors
///
/// The outcome is an invalid request when a text of the request cannot be read, a refusal when the run is not there,
/// and a failure when there are too many different counts to keep.
pub fn logs(
    request: &LogsRequest,
    folder: &FilePath,
    now: Moment,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<LogsOutcome, Failure> {
    let run = request.run.as_deref().unwrap_or("last");
    let (wanted, runs) = match Wanted::read(request, now)
        .and_then(|wanted| Ok((wanted, choose(nvdiag_log::runs(folder), run)?)))
    {
        Ok(read) => read,
        Err(failure) => return Outcome::Failed(failure),
    };
    let total = u64::try_from(runs.len()).unwrap_or(u64::MAX);
    let mut found = Found::default();
    for (done, run) in (0_u64..).zip(&runs) {
        progress.report(&Event::new(run.id.clone(), done, total));
        match run
            .files
            .iter()
            .try_for_each(|file| found.read(file, &wanted, cancel))
        {
            Ok(()) => {}
            Err(Stop::Cancelled) => return Outcome::Cancelled,
            Err(Stop::TooManyGroups) => {
                return Outcome::Failed(Failure::failed(format!(
                    "there are more than {MAX_GROUPS} different counts; narrow the records or count by fewer keys"
                )));
            }
        }
    }
    let mut counts: Vec<LogCount> = found
        .counts
        .into_iter()
        .map(|(values, count)| LogCount { values, count })
        .collect();
    counts.sort_by_key(|count| std::cmp::Reverse(count.count));
    let groups = u64::try_from(counts.len()).unwrap_or(u64::MAX);
    counts.truncate(wanted.limit);
    Outcome::Completed(LogsOutcome {
        runs: runs.into_iter().map(|run| run.id).collect(),
        matched: found.matched,
        count_by: request.count_by.clone(),
        records: found.records.into(),
        counts,
        groups,
        unreadable: found.unreadable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use std::path::PathBuf;

    fn file(lines: usize) -> (TempDir, PathBuf) {
        let dir = TempDir::new("logs-unit");
        let path = dir.path().join("run.ndjson");
        let lines: Vec<String> = (0..lines)
            .map(|n| format!(r#"{{"ts":"t","level":"info","msg":"{n}"}}"#))
            .collect();
        std::fs::write(&path, lines.join("\n")).unwrap();
        (dir, path)
    }

    fn wanted(keys: &[&str]) -> Wanted {
        let request = LogsRequest {
            count_by: keys.iter().map(|&key| key.to_owned()).collect(),
            ..LogsRequest::default()
        };
        Wanted::read(&request, Moment::from_unix(0)).unwrap()
    }

    #[test]
    fn a_cancel_is_seen_inside_a_file() {
        let (_dir, path) = file(3);
        let cancel = CancelToken::new();
        cancel.cancel();
        let mut found = Found::default();
        let read = found.read(&path, &wanted(&[]), &cancel);
        assert_eq!((read, found.matched), (Err(Stop::Cancelled), 0));
    }

    #[test]
    fn too_many_different_counts_end_the_job() {
        let mut found = Found::default();
        let (_dir, path) = file(MAX_GROUPS);
        let (wanted, token) = (wanted(&["msg"]), CancelToken::new());
        assert_eq!(found.read(&path, &wanted, &token), Ok(()));
        let (_other, path) = file(MAX_GROUPS + 1);
        assert_eq!(found.read(&path, &wanted, &token), Err(Stop::TooManyGroups));
    }

    #[test]
    fn a_length_of_time_is_a_number_and_a_unit() {
        for (text, seconds) in [("30s", 30), ("10m", 600), (" 2h", 7200), ("3d", 259_200)] {
            assert_eq!(duration(text), Some(Duration::from_secs(seconds)), "{text}");
        }
        for bad in [
            "",
            "m",
            "10",
            "10 m",
            "-1m",
            "1w",
            "5é",
            "99999999999999999999d",
        ] {
            assert_eq!(duration(bad), None, "{bad}");
        }
    }
}
