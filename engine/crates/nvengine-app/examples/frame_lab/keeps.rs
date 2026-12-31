// SPDX-License-Identifier: GPL-3.0-only

//! Where the results of a run stay: so that a later run can be compared with it, and so that one that was killed says how far it
//! came.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::ops::RangeInclusive;
use std::panic;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use nvdiag_contract::benchmark::BenchmarkReport;
use nvdiag_contract::stability::{Outcome, StabilityReport};
use nvengine_app::frames::Stop;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

use crate::slow::Slow;

/// How often the report of a run that goes on is written again.
const WRITES: Duration = Duration::from_secs(2);
/// The files of a run.
const STABILITY: &str = "stability.json";
const BENCHMARK: &str = "benchmark.json";
const STUTTERS: &str = "stutters.txt";
const WARNINGS: &str = "warnings.txt";
const STOPS: &str = "stops.txt";
/// So many bytes of warnings are enough to see what is wrong.
const WORDS: usize = 100_000;

struct State {
    report: StabilityReport,
    began: Instant,
    /// Nothing changes any more.
    is_over: bool,
    /// How often each part of the engine warned, and how often it had an error.
    said: BTreeMap<String, [u32; 2]>,
    /// The words of the first ones.
    words: String,
}

/// The folder of a run.
#[derive(Clone)]
pub struct Keeps {
    run: PathBuf,
    baseline: PathBuf,
    state: Arc<Mutex<State>>,
    /// Whoever writes the report has this.
    pen: Arc<Mutex<()>>,
    /// The systems that were slow.
    pub slow: Arc<Slow>,
}

/// A text in a file, whole or not at all.
fn write(file: &Path, text: &str) -> Result<(), String> {
    let new = file.with_extension("new");
    let written = fs::write(&new, text).and_then(|()| fs::rename(&new, file));
    written.map_err(|error| format!("{}: {error}", file.display()))
}

impl Keeps {
    /// Begins a run of this scenario in the folder of all results. Its report says from now on that somebody killed it, until
    /// something else is known.
    pub fn begins(folder: &Path, scenario: &str) -> Result<Self, String> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.unwrap_or_default().as_secs();
        let id = format!("{now}-{}", std::process::id());
        let run = folder.join("runs").join(&id);
        let baselines = folder.join("baselines");
        for folder in [&run, &baselines] {
            let made = fs::create_dir_all(folder);
            made.map_err(|error| format!("{}: {error}", folder.display()))?;
        }
        let report = StabilityReport::new(&id, scenario, 0, Outcome::Crash);
        let keeps = Self {
            run,
            baseline: baselines.join(format!("{scenario}.json")),
            state: Arc::new(Mutex::new(State {
                report,
                began: Instant::now(),
                is_over: false,
                said: BTreeMap::new(),
                words: String::new(),
            })),
            pen: Arc::default(),
            slow: Arc::default(),
        };
        keeps.is_at("the start");
        keeps.writes()?;
        let writes = keeps.clone();
        std::thread::spawn(move || {
            while !writes.open().is_over {
                // The next time may be better, and nothing else can be done here.
                let _ = writes.writes();
                std::thread::sleep(WRITES);
            }
        });
        Ok(keeps)
    }

    fn open(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The report of now. Only one thread writes at a time.
    fn writes(&self) -> Result<(), String> {
        self.writes_by(|text| write(&self.run.join(STABILITY), text))
    }

    /// A file can wait for seconds while other programs keep the disk busy. A frame in which the engine warns would wait with it if
    /// the report were not free meanwhile.
    fn writes_by(&self, write: impl FnOnce(&str) -> Result<(), String>) -> Result<(), String> {
        let _pen = self.pen.lock().unwrap_or_else(PoisonError::into_inner);
        let mut state = self.open();
        let took = state.began.elapsed().as_millis();
        state.report.duration_ms = u64::try_from(took).unwrap_or(u64::MAX);
        let text = state.report.to_json();
        drop(state);
        write(&text)
    }

    /// The folder of the run, for whoever wants to look there.
    pub fn folder(&self) -> &Path {
        &self.run
    }

    /// The number of the run.
    pub fn id(&self) -> String {
        self.open().report.run_id.clone()
    }

    /// The program is here now.
    pub fn is_at(&self, place: &str) {
        let mut state = self.open();
        if !state.is_over {
            let text = format!("somebody ended the program at: {place}");
            state.report.crash_summary = Some(text);
        }
    }

    /// The run is over like this, and what comes after that does not count.
    pub fn is_over(&self, outcome: Outcome, why: Option<String>) {
        let mut state = self.open();
        if state.is_over {
            return;
        }
        state.is_over = true;
        state.report.outcome = outcome;
        state.report.crash_summary = why;
        let words = std::mem::take(&mut state.words);
        drop(state);
        let words = write(&self.run.join(WARNINGS), &words);
        if let Err(why) = self.writes().and(words) {
            eprintln!("{why}");
        }
    }

    /// Notes from now on when the program panics, and how often the engine warns.
    pub fn listens(&self) {
        let says = panic::take_hook();
        let keeps = self.clone();
        panic::set_hook(Box::new(move |why| {
            says(why);
            let at = keeps.open().report.crash_summary.clone();
            let text = format!("{why}; {}", at.unwrap_or_default());
            keeps.is_over(Outcome::Crash, Some(text));
        }));
        // Somebody else may listen already, and then nothing is counted.
        let _ = tracing::subscriber::set_global_default(Counts(self.clone()));
    }

    fn counts(&self, target: &str, is_error: bool, words: &str) {
        let mut state = self.open();
        let count = if is_error {
            &mut state.report.errors
        } else {
            &mut state.report.warnings
        };
        *count = count.saturating_add(1);
        let said = state.said.entry(target.to_owned()).or_default();
        said[usize::from(is_error)] += 1;
        if state.words.len() < WORDS {
            state.words.push_str(target);
            state.words.push_str(words);
            state.words.push('\n');
        }
    }

    /// What the engine warned of, by its parts. The words themselves can have a name from a game in them, so they are only in the
    /// folder of the run.
    pub fn warnings(&self) -> String {
        let state = self.open();
        let said = state.said.iter().map(|(target, [warnings, errors])| {
            format!("{target}: {warnings} warnings, {errors} errors")
        });
        said.collect::<Vec<_>>().join("; ")
    }

    /// Writes down what the program did in those of these frames that stood still. A place is over then, and the run may not come
    /// to its end.
    pub fn stands(&self, stops: &[Stop], frames: RangeInclusive<u64>) -> Result<(), String> {
        let mut text = String::new();
        for stop in stops.iter().filter(|stop| frames.contains(&stop.frame)) {
            // Writing to a text never fails.
            let _ = writeln!(text, "{stop}");
        }
        if text.is_empty() {
            return Ok(());
        }
        let file = self.run.join(STOPS);
        let written = OpenOptions::new().create(true).append(true).open(&file);
        let written = written.and_then(|mut file| file.write_all(text.as_bytes()));
        written.map_err(|error| format!("{}: {error}", file.display()))?;
        println!(
            "A frame stood still. What every thread did then is in {}",
            file.display()
        );
        Ok(())
    }

    /// Writes what a run measured: its benchmark and every stutter. It does not say how the run ended, because a step after this
    /// one can still fail: [`Keeps::is_over`] says it, from the exit code the run will have.
    pub fn ends(
        &self,
        report: &BenchmarkReport,
        stutters: &str,
    ) -> Result<StabilityReport, String> {
        write(&self.run.join(BENCHMARK), &report.to_json())?;
        write(&self.run.join(STUTTERS), stutters)?;
        Ok(self.open().report.clone())
    }

    /// The run with which others of this scenario are compared. Nothing when nobody kept one.
    pub fn baseline(&self) -> Result<Option<BenchmarkReport>, String> {
        if !self.baseline.exists() {
            return Ok(None);
        }
        let text = fs::read_to_string(&self.baseline);
        let text = text.map_err(|error| format!("{}: {error}", self.baseline.display()))?;
        let report = BenchmarkReport::from_json(&text);
        report
            .map(Some)
            .map_err(|error| format!("{}: {error}", self.baseline.display()))
    }

    /// From now on others are compared with this one.
    pub fn is_baseline(&self, report: &BenchmarkReport) -> Result<(), String> {
        write(&self.baseline, &report.to_json())
    }
}

/// Counts what the engine warns of, and hears of its systems.
struct Counts(Keeps);

/// The words of an event. Bevy ends some spans with one that has none.
struct Words(String);

impl Visit for Words {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        // Writing to a text never fails.
        let _ = write!(self.0, " {field}={value:?}");
    }
}

impl Subscriber for Counts {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        (metadata.is_event() && *metadata.level() <= Level::WARN) || Slow::hears(metadata)
    }

    fn new_span(&self, span: &Attributes<'_>) -> Id {
        self.0.slow.knows(span)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut words = Words(String::new());
        event.record(&mut words);
        if !words.0.is_empty() {
            let of = event.metadata();
            let is_error = *of.level() == Level::ERROR;
            self.0.counts(of.target(), is_error, &words.0);
        }
    }

    fn enter(&self, id: &Id) {
        self.0.slow.begins(id);
    }

    fn exit(&self, id: &Id) {
        self.0.slow.ends(id);
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;

    use super::*;

    fn report(keeps: &Keeps) -> StabilityReport {
        let text = fs::read_to_string(keeps.folder().join(STABILITY)).unwrap();
        StabilityReport::from_json(&text).unwrap()
    }

    #[test]
    fn a_run_that_somebody_kills_has_left_a_report_with_its_place() {
        let folder = TempDir::new("killed");
        let keeps = Keeps::begins(folder.path(), "quick").unwrap();
        // Nothing more is known after a kill than what was written while the run went on.
        assert_eq!(report(&keeps).outcome, Outcome::Crash);
        keeps.is_at("a walk");
        keeps.writes().unwrap();
        let killed = report(&keeps);
        assert_eq!(
            killed.crash_summary.as_deref(),
            Some("somebody ended the program at: a walk")
        );
        keeps.is_over(Outcome::Hang, Some("a walk: nothing".to_owned()));
        // The first end counts.
        keeps.is_over(Outcome::CleanExit, None);
        keeps.is_at("later");
        assert_eq!(report(&keeps).outcome, Outcome::Hang);
        assert_eq!(
            report(&keeps).crash_summary.as_deref(),
            Some("a walk: nothing")
        );
    }

    #[test]
    fn a_warning_does_not_wait_for_a_disk_that_is_busy() {
        let folder = TempDir::new("busy");
        let keeps = Keeps::begins(folder.path(), "quick").unwrap();
        let written = keeps.writes_by(|_| {
            let (says, hears) = std::sync::mpsc::channel();
            let warned = keeps.clone();
            std::thread::spawn(move || {
                warned.counts("nvengine_places::far", false, " a file is left out");
                says.send(())
            });
            let is_there = hears.recv_timeout(Duration::from_secs(10));
            is_there.map_err(|_| "the warning waits".to_owned())
        });
        assert_eq!(written, Ok(()));
        assert_eq!(keeps.open().report.warnings, 1);
    }

    #[test]
    fn a_baseline_is_there_after_somebody_kept_it() {
        let folder = TempDir::new("baseline");
        let keeps = Keeps::begins(folder.path(), "quick").unwrap();
        assert_eq!(keeps.baseline(), Ok(None));
        let run = BenchmarkReport::new(&keeps.id(), "quick", "nvengine", "0");
        keeps.is_baseline(&run).unwrap();
        assert_eq!(keeps.baseline(), Ok(Some(run.clone())));
        let ended = keeps.ends(&run, "").unwrap();
        // Writing what was measured does not end the run: a step after it can still fail.
        assert_eq!(ended.outcome, Outcome::Crash);
        assert!(keeps.folder().join(BENCHMARK).exists());
        keeps.is_over(Outcome::CleanExit, None);
        assert_eq!(report(&keeps).outcome, Outcome::CleanExit);
    }

    #[test]
    fn a_run_that_fails_after_its_files_are_written_is_not_a_clean_exit() {
        let folder = TempDir::new("fails-after");
        let keeps = Keeps::begins(folder.path(), "quick").unwrap();
        let run = BenchmarkReport::new(&keeps.id(), "quick", "nvengine", "0");
        keeps.ends(&run, "").unwrap();
        // A step after the files fails, and the report says how the run really ended.
        keeps.is_over(
            Outcome::Crash,
            Some("the baseline could not be read".to_owned()),
        );
        let ended = report(&keeps);
        assert_eq!(ended.outcome, Outcome::Crash);
        assert_eq!(
            ended.crash_summary.as_deref(),
            Some("the baseline could not be read")
        );
    }

    #[test]
    fn warnings_and_errors_are_counted_by_the_part_that_says_them() {
        let folder = TempDir::new("counts");
        let keeps = Keeps::begins(folder.path(), "quick").unwrap();
        tracing::subscriber::with_default(Counts(keeps.clone()), || {
            tracing::warn!(target: "files", "one is missing");
            tracing::warn!(target: "files", "another one is");
            tracing::error!(target: "card", "it is gone");
            tracing::info!("nobody counts this");
        });
        assert_eq!(
            keeps.warnings(),
            "card: 0 warnings, 1 errors; files: 2 warnings, 0 errors"
        );
        keeps.is_over(Outcome::CleanExit, None);
        assert_eq!((report(&keeps).warnings, report(&keeps).errors), (2, 1));
        let words = fs::read_to_string(keeps.folder().join(WARNINGS)).unwrap();
        assert!(
            words.starts_with("files message=one is missing\n"),
            "{words}"
        );
    }
}
