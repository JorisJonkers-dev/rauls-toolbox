// SPDX-License-Identifier: GPL-3.0-only

//! The job that shows the run logs.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path as FilePath;
use std::sync::Arc;
use std::time::Duration;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, Part, ProgressSink};
use nvdiag_contract::log::{LogLine, LogRecord};
use nvdiag_core::query::{LogQuery, Moment, Path};
use nvdiag_log::{ReadItem, Run, RunItem, RunReader};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How many records are shown when the request does not say.
pub const DEFAULT_LIMIT: u32 = 200;
/// The most records that one request can show.
pub const MAX_LIMIT: u32 = 100_000;
/// The most different counts that are kept in memory.
const MAX_GROUPS: usize = 100_000;
/// How long following waits before it looks for new records.
const LOOK_EVERY: Duration = Duration::from_millis(200);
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
    /// Show the records that are there, and then each new one as it comes, until the job is cancelled. The records come
    /// as parts of the result. Without `run`, runs that start later are shown too.
    pub follow: bool,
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
            .rfind(|run| nvdiag_log::run_id().is_none_or(|own| run.id.as_str() < own))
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

    /// Reads one run.
    fn read(&mut self, run: Run, wanted: &Wanted, cancel: &CancelToken) -> Result<(), Stop> {
        let mut faults: BTreeMap<Arc<FilePath>, Unreadable> = BTreeMap::new();
        for (at, RunItem { file, item }) in (0_u64..).zip(RunReader::new(run)) {
            if at % LINES_PER_CHECK == 0 && cancel.is_cancelled() {
                return Err(Stop::Cancelled);
            }
            let (line, reason) = match item {
                Ok(ReadItem::Line(LogLine::Record(record))) => {
                    if wanted.takes(&record) {
                        self.add(*record, wanted)?;
                    }
                    continue;
                }
                Ok(ReadItem::Line(LogLine::Header(_) | LogLine::Late(_))) => continue,
                Ok(ReadItem::Malformed { number, reason }) => {
                    (true, format!("line {number}: {reason}"))
                }
                Err(error) => (false, error.to_string()),
            };
            let fault = faults.entry(file.clone()).or_insert_with(|| Unreadable {
                file: name_of(&file),
                lines: Some(0),
                reason: reason.clone(),
            });
            if line {
                fault.lines = fault.lines.map(|lines| lines + 1);
            } else {
                // That the file could not be read to its end matters more than a bad line.
                (fault.lines, fault.reason) = (None, reason);
            }
        }
        self.unreadable.extend(faults.into_values());
        Ok(())
    }
}

fn name_of(file: &FilePath) -> String {
    file.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Something to show while a log is followed.
enum Shown {
    Record(Box<LogRecord>),
    Fault(Unreadable),
}

impl Shown {
    /// What a line of a log gives to show, if anything.
    fn of(RunItem { file, item }: RunItem, wanted: &Wanted) -> Option<Self> {
        let (lines, reason) = match item {
            Ok(ReadItem::Line(LogLine::Record(record))) => {
                return wanted.takes(&record).then_some(Self::Record(record));
            }
            Ok(ReadItem::Line(LogLine::Header(_) | LogLine::Late(_))) => return None,
            Ok(ReadItem::Malformed { number, reason }) => {
                (Some(1), format!("line {number}: {reason}"))
            }
            Err(error) => (None, error.to_string()),
        };
        Some(Self::Fault(Unreadable {
            file: name_of(&file),
            lines,
            reason,
        }))
    }

    fn show(&self, progress: &mut dyn ProgressSink) {
        let (text, json) = match self {
            Self::Record(record) => (crate::text::line(record), serde_json::to_value(record)),
            Self::Fault(fault) => (
                crate::text::fault(fault),
                Ok(serde_json::json!({ "unreadable": fault })),
            ),
        };
        // A record is plain data and always becomes JSON.
        let json = json.unwrap_or_default().to_string();
        progress.part(Part {
            text: &text,
            json: &json,
        });
    }
}

/// Which runs are followed.
enum Followed {
    /// This one.
    Only(String),
    /// Those from this one on. Without one, all that will come.
    From(Option<String>),
}

impl Followed {
    fn read(folder: &FilePath, run: Option<&str>) -> Result<Self, Failure> {
        let runs = nvdiag_log::runs(folder);
        Ok(match run {
            Some("all") => Self::From(None),
            // Before the first run there is nothing to show, but there will be.
            None | Some("last") => {
                Self::From(choose(runs, "last").ok().map(|runs| runs[0].id.clone()))
            }
            Some(id) => Self::Only(choose(runs, id)?[0].id.clone()),
        })
    }

    fn takes(&self, run: &Run) -> bool {
        match self {
            Self::Only(id) => run.id == *id,
            // What this very program logs is not what the person waits for.
            Self::From(first) => {
                nvdiag_log::run_id() != Some(&run.id)
                    && first.as_ref().is_none_or(|first| run.id >= *first)
            }
        }
    }
}

/// Shows the last records and then each new one, until it is cancelled.
fn follow(
    followed: &Followed,
    folder: &FilePath,
    wanted: &Wanted,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) {
    let mut readers: BTreeMap<String, RunReader> = BTreeMap::new();
    // What was there already is held back until all of it is read, because only the newest of it is shown.
    let mut before = Some(VecDeque::new());
    let mut lines = 0_u64;
    loop {
        let mut there = BTreeSet::new();
        for run in nvdiag_log::runs(folder) {
            if followed.takes(&run) {
                there.insert(run.id.clone());
                match readers.get_mut(&run.id) {
                    Some(reader) => reader.update(run),
                    None => {
                        readers.insert(run.id.clone(), RunReader::follow(run));
                    }
                }
            }
        }
        for reader in readers.values_mut() {
            for item in reader {
                lines += 1;
                if lines.is_multiple_of(LINES_PER_CHECK) && cancel.is_cancelled() {
                    return;
                }
                let Some(shown) = Shown::of(item, wanted) else {
                    continue;
                };
                if let Some(before) = &mut before {
                    if before.len() == wanted.limit {
                        before.pop_front();
                    }
                    before.push_back(shown);
                } else {
                    shown.show(progress);
                }
            }
        }
        // A run whose files were removed has nothing more to say. Its files are closed.
        readers.retain(|id, _| there.contains(id));
        for shown in before.take().into_iter().flatten() {
            shown.show(progress);
        }
        if cancel.is_cancelled() {
            return;
        }
        std::thread::sleep(LOOK_EVERY);
    }
}

/// Reads the run logs in the folder `folder` and gives the records that `request` asks for, or their counts. `now` is
/// the present time, for `since`.
///
/// A line that is not a record is skipped and reported, and so is a file that cannot be read.
///
/// A request to follow never completes: it gives its records as parts to `progress` and ends when `cancel` is set.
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
    if request.follow {
        return match Wanted::read(request, now).and_then(|wanted| {
            if !wanted.keys.is_empty() {
                return Err(Failure::invalid(
                    "following shows records as they come and cannot count them",
                ));
            }
            Ok((wanted, Followed::read(folder, request.run.as_deref())?))
        }) {
            Ok((wanted, followed)) => {
                follow(&followed, folder, &wanted, progress, cancel);
                Outcome::Cancelled
            }
            Err(failure) => Outcome::Failed(failure),
        };
    }
    let run = request.run.as_deref().unwrap_or("last");
    let (wanted, runs) = match Wanted::read(request, now)
        .and_then(|wanted| Ok((wanted, choose(nvdiag_log::runs(folder), run)?)))
    {
        Ok(read) => read,
        Err(failure) => return Outcome::Failed(failure),
    };
    let total = u64::try_from(runs.len()).unwrap_or(u64::MAX);
    let ids = runs.iter().map(|run| run.id.clone()).collect();
    let mut found = Found::default();
    for (done, run) in (0_u64..).zip(runs) {
        progress.report(&Event::new(run.id.clone(), done, total));
        match found.read(run, &wanted, cancel) {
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
        runs: ids,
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

    fn run(lines: usize) -> (TempDir, Run) {
        let dir = TempDir::new("logs-unit");
        let path = dir.path().join("run.ndjson");
        let lines: Vec<String> = (0..lines)
            .map(|n| format!(r#"{{"ts":"t","level":"info","msg":"{n}"}}"#))
            .collect();
        std::fs::write(&path, lines.join("\n")).unwrap();
        let run = nvdiag_log::runs(dir.path()).remove(0);
        (dir, run)
    }

    fn wanted(keys: &[&str]) -> Wanted {
        let request = LogsRequest {
            count_by: keys.iter().map(|&key| key.to_owned()).collect(),
            ..LogsRequest::default()
        };
        Wanted::read(&request, Moment::from_unix(0)).unwrap()
    }

    #[test]
    fn a_cancel_is_seen_inside_a_run() {
        let (_dir, run) = run(3);
        let cancel = CancelToken::new();
        cancel.cancel();
        let mut found = Found::default();
        let read = found.read(run, &wanted(&[]), &cancel);
        assert_eq!((read, found.matched), (Err(Stop::Cancelled), 0));
    }

    #[test]
    fn too_many_different_counts_end_the_job() {
        let mut found = Found::default();
        let (_dir, most) = run(MAX_GROUPS);
        let (wanted, token) = (wanted(&["msg"]), CancelToken::new());
        assert_eq!(found.read(most, &wanted, &token), Ok(()));
        let (_other, more) = run(MAX_GROUPS + 1);
        assert_eq!(found.read(more, &wanted, &token), Err(Stop::TooManyGroups));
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
