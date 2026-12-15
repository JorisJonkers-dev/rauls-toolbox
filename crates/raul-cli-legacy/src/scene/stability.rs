// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The stability sweeps as a call the window makes: `raul stability` (also `raul scene sweep`) over the place lists nv-rs keeps, with the
//! place it is at reported while it runs, and a stop that reaches the game start.
//!
//! The engine's sweep library tells an observer which place it is loading (`fork_scene::tool::sweep_observed`), so the
//! place is exact, and asks it between places whether to stop. The stop also ends the running game start at once.

use super::stream::{StreamLevel, StreamLine, Tailer};
use super::{Flags, Halt, SWEEP_PLACES, SceneLauncher, profile_start, setup, sweep_soak};
use fork_scene::tool;
use raul_core::context::Context;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The game stopping the same way in this many places in a row ends the sweep: the setup is at fault, not the places.
const SAME_STOP: usize = 3;

/// How often the report is read and a stop is looked for.
const TICK: Duration = Duration::from_millis(200);

/// One of the sweeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepList {
    /// The Mojave places.
    Mojave,
    /// The Capital Wasteland places, which Tale of Two Wastelands adds.
    CapitalWasteland,
    /// The Rapid test: ten places of the Mojave list most likely to crash a modded game.
    Rapid,
}

impl SweepList {
    /// The name `--places` takes for it.
    #[must_use]
    pub fn places_name(self) -> &'static str {
        match self {
            SweepList::Mojave => "sweep-mojave",
            SweepList::CapitalWasteland => "sweep-capital",
            SweepList::Rapid => "sweep-rapid",
        }
    }

    fn text(self) -> &'static str {
        SWEEP_PLACES
            .iter()
            .find(|(n, _)| *n == self.places_name())
            .map_or("", |(_, t)| *t)
    }

    /// The names of its places, in the order the sweep loads them.
    #[must_use]
    pub fn places(self) -> Vec<String> {
        fork_scene::PlaceFile::parse(self.text()).map_or_else(
            |_| Vec::new(),
            |f| f.places.into_iter().map(|p| p.name).collect(),
        )
    }
}

/// Where a sweep is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepWhere {
    /// The place being loaded, from 1.
    pub place: usize,
    /// The places of the list.
    pub of: usize,
    /// Its name.
    pub name: String,
}

/// A warning or an error the engine logged while a sweep ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineLine {
    /// When the engine wrote the line: Unix seconds (UTC) of its `ts`; 0 when the line has none. Never a count from
    /// the sweep's first line: lines of different sources must be set on the same clock.
    pub at_secs: u64,
    /// An error (or fatal) line; otherwise a warning.
    pub error: bool,
    /// What the engine said.
    pub text: String,
    /// The place the engine was at when it said it; empty before the first place.
    pub place: String,
}

/// One place of a sweep, as the engine's log tells it: the line the test's log keeps for the place.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlaceLine {
    /// The place's name.
    pub name: String,
    /// When the engine sent the player there: Unix seconds (UTC) of the line's `ts`; 0 when it has none.
    pub at_secs: u64,
    /// Seconds the place took to load; `None` when it never finished loading (or the engine does not say).
    pub load_secs: Option<f64>,
    /// Frames that were hitches while the player looked around; `None` when the engine does not count them.
    pub hitches: Option<u32>,
    /// The place loaded, was looked at and the engine went on.
    pub passed: bool,
    /// The last thing the engine did there: `loading`, `looking`, `turning`, `walking` or `done`.
    pub last_action: String,
}

/// How many engine lines a sweep keeps: the first ones, since a place that goes wrong tends to repeat itself.
pub const ENGINE_LINES_MAX: usize = 400;

/// How a sweep ended.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SweepEnd {
    /// The places of the list.
    pub places: usize,
    /// The places that loaded and held their frames.
    pub passed: usize,
    /// The places that stopped the game, hung it or were put back, each with why: one line, the log's path, the last lines.
    pub failed: Vec<(String, String)>,
    /// Hitches the game logged.
    pub hitches: u32,
    /// The report, `sweep.md`.
    pub report: PathBuf,
    /// The folder of the sweep: the report and a folder for each start of the engine, with its logs.
    pub out: PathBuf,
    /// The sweep was stopped before it ended.
    pub stopped: bool,
    /// The game stopped the same way in this many places in a row, and the sweep was ended for it: the reason they share.
    pub repeated: Option<String>,
    /// The warnings and errors the engine logged, oldest first (at most [`ENGINE_LINES_MAX`]).
    pub engine_log: Vec<EngineLine>,
    /// Each place the engine went to, in order, with its load time, hitches and result.
    pub places_log: Vec<PlaceLine>,
}

/// Runs the sweep `list` over the Profile of the Instance (the game's own data without one), handing the place it is at to
/// `on_place` whenever it moves on. `stop` is asked about every fifth of a second; when it says yes the game start is ended
/// and the sweep ends with [`SweepEnd::stopped`]. `on_line` hears the engine's log as it is written, curated (see
/// [`Tailer`]).
///
/// # Errors
/// Why the sweep could not be started or could not go on: no game folder, no engine in this build, the Instance is in use.
#[allow(clippy::too_many_lines)] // one pass: start, watch, read the logs, end
pub fn sweep_built_in(
    ctx: &Context,
    instance: Option<&Path>,
    profile: Option<&str>,
    list: SweepList,
    stop: &(dyn Fn() -> bool + Sync),
    on_place: &mut dyn FnMut(&SweepWhere),
    on_line: &mut dyn FnMut(&StreamLine),
) -> Result<SweepEnd, String> {
    let flags = Flags {
        instance: instance.map(Path::to_path_buf),
        profile: profile.map(str::to_owned),
        places: Some(list.places_name().to_owned()),
        ..Flags::default()
    };
    let s = setup(ctx, "sweep", &flags)?;
    let start = profile_start(&s)?;
    let halt = Arc::new(Halt::default());
    let mut launcher = SceneLauncher::new(&start);
    launcher.halt = Some(Arc::clone(&halt));
    let request = tool::SweepRequest {
        soak: sweep_soak(&start),
    };
    let names = list.places();
    let out = start.out.clone();
    let report = out.join("sweep.md");
    let say = |_: &str| {};
    let watcher = Watcher::new(&names, stop);
    let mut shown: Option<SweepWhere> = None;
    let mut tail = Tailer::new(names.len());
    let ended = std::thread::scope(|scope| {
        let worker = scope.spawn(|| tool::sweep_observed(&request, &launcher, &say, &watcher));
        let mut asked = false;
        let mut repeated: Option<String> = None;
        let mut crashed_seen: Vec<(String, String)> = Vec::new();
        loop {
            let finished = worker.is_finished();
            if !asked && stop() {
                asked = true;
                halt.stopped.store(true, Ordering::SeqCst);
                end_start(halt.pid.load(Ordering::SeqCst));
            }
            if let Some(at) = watcher.at()
                && shown.as_ref() != Some(&at)
            {
                on_place(&at);
                shown = Some(at);
            }
            // The engine's log, read as it is written; one more read after the end takes what came last.
            for line in tail.poll(&out) {
                on_line(&line);
            }
            // The same stop in a row of places is the setup's, not the places': end the sweep instead of failing every place.
            if repeated.is_none()
                && !asked
                && let Some(reason) = tail.repeated_stop(SAME_STOP)
            {
                repeated = Some(reason.to_owned());
                asked = true;
                halt.stopped.store(true, Ordering::SeqCst);
                end_start(halt.pid.load(Ordering::SeqCst));
            }
            // A place that failed is said when the sweep finds it, not when the run ends.
            for (name, log) in watcher.take_crashed() {
                crashed_seen.push((name.clone(), format!("log {}", log.display())));
                on_line(&StreamLine {
                    at_secs: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs()),
                    level: StreamLevel::Error,
                    text: format!("Game stopped in {name} (engine log: {})", log.display()),
                });
            }
            if finished {
                break;
            }
            std::thread::sleep(TICK);
        }
        (worker.join(), repeated, crashed_seen)
    });
    let (ended, repeated, crashed_seen) = ended;
    let stopped = halt.stopped.load(Ordering::SeqCst) && repeated.is_none();
    let Ok(result) = ended else {
        return Err("the sweep stopped unexpectedly".to_owned());
    };
    match result {
        Ok(r) => {
            let logs = read_logs(&out);
            let mut places_log = logs.places;
            for (name, _) in &r.failed {
                if name.starts_with('(') {
                    continue;
                }
                // A place the engine never reported has no line of its own (it would have no time): the failure is told once,
                // in the result, when the sweep finds it.
                if let Some(p) = places_log.iter_mut().rev().find(|p| &p.name == name) {
                    p.passed = false;
                }
            }
            Ok(SweepEnd {
                places: r.places,
                passed: r.passed.len(),
                failed: if r.failed.is_empty() && repeated.is_some() {
                    crashed_seen.clone()
                } else {
                    r.failed
                },
                hitches: hitches_under(&out),
                engine_log: logs.engine,
                places_log,
                report: r.report,
                out,
                stopped: stopped || (r.cancelled && repeated.is_none()),
                repeated,
            })
        }
        Err(_) if repeated.is_some() => Ok(SweepEnd {
            places: names.len(),
            failed: crashed_seen,
            report,
            out,
            repeated,
            ..SweepEnd::default()
        }),
        Err(_) if stopped => Ok(SweepEnd {
            places: names.len(),
            report,
            out,
            stopped,
            ..SweepEnd::default()
        }),
        Err(e) => Err(e),
    }
}

/// Hears the engine's sweep: keeps the place it is at, and answers its stop question from the caller's.
struct Watcher<'a> {
    at: Mutex<Option<usize>>,
    /// Places that stopped the game, hung it or were put back, not yet told to the live log.
    crashed: Mutex<Vec<(String, PathBuf)>>,
    names: &'a [String],
    stop: &'a (dyn Fn() -> bool + Sync),
}

impl<'a> Watcher<'a> {
    fn new(names: &'a [String], stop: &'a (dyn Fn() -> bool + Sync)) -> Self {
        Self {
            at: Mutex::new(None),
            crashed: Mutex::new(Vec::new()),
            names,
            stop,
        }
    }

    /// The places that failed since the last call, told as the sweep finds them.
    fn take_crashed(&self) -> Vec<(String, PathBuf)> {
        self.crashed
            .lock()
            .map_or_else(|_| Vec::new(), |mut c| std::mem::take(&mut *c))
    }

    /// The place the engine last said it is loading.
    fn at(&self) -> Option<SweepWhere> {
        let index = (*self.at.lock().ok()?)?;
        Some(place_of(self.names, index))
    }
}

impl tool::SweepObserver for Watcher<'_> {
    fn event(&self, event: tool::SweepEvent) {
        match event {
            tool::SweepEvent::PlaceStarted { index, .. } => {
                if let Ok(mut at) = self.at.lock() {
                    *at = Some(index);
                }
            }
            tool::SweepEvent::Crashed { name, log, .. } => {
                if let Ok(mut crashed) = self.crashed.lock() {
                    crashed.push((name, log));
                }
            }
            _ => {}
        }
    }

    fn should_stop(&self) -> bool {
        (self.stop)()
    }
}

/// The place at `index` (from 0) of `names`, as a [`SweepWhere`].
fn place_of(names: &[String], index: usize) -> SweepWhere {
    let at = index.min(names.len().saturating_sub(1));
    SweepWhere {
        place: at + 1,
        of: names.len(),
        name: names.get(at).cloned().unwrap_or_default(),
    }
}

/// Asks the game start of this process id to end, as a signal from the terminal would.
pub(super) fn end_start(pid: u32) {
    if pid == 0 {
        return;
    }
    let _ = raul_runner::start_program(
        "kill",
        &["-TERM".to_owned(), pid.to_string()],
        &std::collections::BTreeMap::new(),
        Path::new("."),
        false,
        None,
    );
}

/// The hitches the game logged in a sweep's folders: the `hitch:` lines of each start's `run.log`.
fn hitches_under(out: &Path) -> u32 {
    let mut n = 0;
    let Ok(runs) = std::fs::read_dir(out) else {
        return 0;
    };
    for run in runs.flatten().filter(|e| e.path().is_dir()) {
        let Ok(inner) = std::fs::read_dir(run.path()) else {
            continue;
        };
        for e in inner.flatten() {
            if let Ok(log) = std::fs::read_to_string(e.path().join("run.log")) {
                n += log.lines().filter(|l| l.starts_with("hitch:")).count();
            }
        }
    }
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// What the engine's logs of a sweep say, read.
struct Logs {
    engine: Vec<EngineLine>,
    places: Vec<PlaceLine>,
}

/// The warnings and errors of the `log.jsonl` of each start of a sweep's folders, oldest first, a line repeated back to
/// back kept once. Unreadable files and lines are left out.
#[cfg(test)]
pub(super) fn engine_log_under(out: &Path) -> Vec<EngineLine> {
    read_logs(out).engine
}

/// The `log.jsonl` of every start under `out`, in the order the starts ran (`run2` before `run10`).
pub(super) fn log_files(out: &Path) -> Vec<PathBuf> {
    let mut files: Vec<(u64, PathBuf)> = Vec::new();
    let Ok(runs) = std::fs::read_dir(out) else {
        return Vec::new();
    };
    for run in runs.flatten().filter(|e| e.path().is_dir()) {
        let number = run
            .file_name()
            .to_string_lossy()
            .trim_start_matches(|c: char| !c.is_ascii_digit())
            .parse::<u64>()
            .unwrap_or(0);
        let Ok(inner) = std::fs::read_dir(run.path()) else {
            continue;
        };
        for e in inner.flatten() {
            let file = e.path().join("log.jsonl");
            if file.is_file() {
                files.push((number, file));
            }
        }
    }
    files.sort();
    files.into_iter().map(|f| f.1).collect()
}

/// Reads the engine's logs of a sweep: the warnings and errors, each with the place it came at, and a line for each place.
fn read_logs(out: &Path) -> Logs {
    let mut found: Vec<(u64, bool, String, String)> = Vec::new();
    let mut places: Vec<(u64, PlaceLine)> = Vec::new();
    for file in log_files(out) {
        let Ok(log) = std::fs::read_to_string(&file) else {
            continue;
        };
        let mut here: Option<usize> = None;
        for line in log.lines() {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let at = v
                .get("ts")
                .and_then(serde_json::Value::as_str)
                .and_then(epoch_of)
                .unwrap_or(0);
            let text = v
                .get("message")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .trim();
            if let Some(name) = text
                .strip_prefix("scene: sending the player to ")
                .and_then(|r| r.split_whitespace().next())
            {
                places.push((
                    at,
                    PlaceLine {
                        name: name.to_owned(),
                        last_action: "loading".to_owned(),
                        ..PlaceLine::default()
                    },
                ));
                here = Some(places.len() - 1);
            } else if let Some(i) = here {
                note_place(&mut places[i].1, text);
            }
            let error = match v.get("level").and_then(serde_json::Value::as_str) {
                Some("error" | "fatal") => true,
                Some("warn") => false,
                _ => continue,
            };
            if !text.is_empty() && !text.starts_with("Ignored (the removed viewer's arguments)") {
                let place = here.map_or(String::new(), |i| places[i].1.name.clone());
                found.push((at, error, text.to_owned(), place));
            }
        }
    }
    found.sort_by_key(|f| f.0);
    found.dedup_by(|a, b| a.1 == b.1 && a.2 == b.2 && a.3 == b.3);
    Logs {
        engine: found
            .into_iter()
            .take(ENGINE_LINES_MAX)
            .map(|(at, error, text, place)| EngineLine {
                at_secs: at,
                error,
                text,
                place,
            })
            .collect(),
        places: places
            .into_iter()
            .map(|(at, mut p)| {
                p.at_secs = at;
                p
            })
            .collect(),
    }
}

/// What a line of the engine's log tells about the place the player is at.
fn note_place(p: &mut PlaceLine, text: &str) {
    let Some(rest) = text.strip_prefix("scene: ") else {
        return;
    };
    if let Some(row) = rest.strip_prefix("soak ")
        && row.split_whitespace().next() == Some(p.name.as_str())
    {
        p.passed = true;
        "done".clone_into(&mut p.last_action);
        let words: Vec<&str> = row.split_whitespace().collect();
        p.hitches = words
            .iter()
            .position(|w| *w == "hitches")
            .and_then(|i| words.get(i + 1))
            .and_then(|n| n.parse().ok());
        return;
    }
    let Some(rest) = rest
        .strip_prefix("place ")
        .and_then(|r| r.strip_prefix(p.name.as_str()))
    else {
        return;
    };
    if let Some(secs) = rest.strip_prefix(" loaded in ") {
        p.load_secs = secs
            .split_whitespace()
            .next()
            .and_then(|n| n.parse::<f64>().ok());
        "looking".clone_into(&mut p.last_action);
    } else if let Some(action) = rest.strip_prefix(": ")
        && matches!(action, "turning" | "walking")
    {
        action.clone_into(&mut p.last_action);
    }
}

/// Unix seconds of an engine time stamp, `2026-11-16T09:40:19.586Z`; `None` for any other text.
pub(super) fn epoch_of(ts: &str) -> Option<u64> {
    let (date, time) = ts.split_once('T')?;
    let mut parts = date.split('-').map(|n| n.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    let mut clock = time.trim_end_matches('Z').split(':');
    let hour: i64 = clock.next()?.parse().ok()?;
    let minute: i64 = clock.next()?.parse().ok()?;
    let second: i64 = clock.next()?.split('.').next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Days from the civil date (Hinnant).
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let shifted = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    u64::try_from(days * 86_400 + hour * 3600 + minute * 60 + second).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-11-16T09:40:00Z, the minute the test engine logs are stamped in.
    const T0: u64 = 1_794_822_000;

    /// The bug behind issue 986: the times of the log were counted from the first line of the engine's logs, so they could
    /// not be set beside a line of the Toolbox's own. A line says when it was written, on the one clock every source shares.
    #[test]
    fn the_engine_time_stamp_is_unix_seconds_in_utc() {
        assert_eq!(epoch_of("2026-11-16T09:40:00.000Z"), Some(T0));
        assert_eq!(epoch_of("2026-12-08T20:28:32.283Z"), Some(1_796_761_712));
        assert_eq!(epoch_of("1970-01-01T00:00:01Z"), Some(1));
        assert_eq!(epoch_of("not a time"), None);
    }

    #[test]
    fn the_lists_are_the_ones_nv_rs_keeps() {
        assert_eq!(SweepList::Mojave.places().len(), 80);
        assert_eq!(SweepList::CapitalWasteland.places().len(), 42);
        assert_ne!(super::super::STOPPED, "");
    }

    #[test]
    fn the_watcher_keeps_the_place_the_engine_started_and_asks_the_caller_to_stop() {
        use tool::SweepObserver;
        let names: Vec<String> = ["a", "b", "c"].map(str::to_owned).to_vec();
        let flag = std::sync::atomic::AtomicBool::new(false);
        let stop = || flag.load(Ordering::SeqCst);
        let w = Watcher::new(&names, &stop);
        assert_eq!(w.at(), None);
        w.event(tool::SweepEvent::PlaceStarted {
            index: 1,
            total: 3,
            name: "b".into(),
        });
        assert_eq!(
            w.at(),
            Some(SweepWhere {
                place: 2,
                of: 3,
                name: "b".into()
            })
        );
        w.event(tool::SweepEvent::PlacePassed { index: 1 });
        w.event(tool::SweepEvent::Finished);
        assert_eq!(w.at().unwrap().place, 2);
        assert!(!w.should_stop());
        flag.store(true, Ordering::SeqCst);
        assert!(w.should_stop());
    }

    #[test]
    fn a_place_past_the_end_stays_on_the_list() {
        assert_eq!(place_of(&[], 0).of, 0);
        let names: Vec<String> = ["a", "b"].map(str::to_owned).to_vec();
        assert_eq!(place_of(&names, 5).place, 2);
    }

    #[test]
    fn the_lists_are_named_for_places_and_a_sweep_without_a_game_folder_is_refused() {
        assert_eq!(SweepList::Mojave.places_name(), "sweep-mojave");
        assert_eq!(SweepList::CapitalWasteland.places_name(), "sweep-capital");
        let dir = nvdata_testkit::TempDir::new("sweep-no-game");
        let ctx = Context::new();
        let mut seen = 0;
        let stop = || false;
        // Whatever this machine's settings say, a Profile that is not there is refused before any start.
        let r2 = sweep_built_in(
            &ctx,
            None,
            Some("nope"),
            SweepList::CapitalWasteland,
            &stop,
            &mut |_| seen += 1,
            &mut |_| {},
        );
        assert!(r2.is_err());
        drop(dir);
        assert_eq!(seen, 0);
    }

    #[test]
    fn the_engine_log_keeps_warnings_and_errors_in_time_order_with_the_clock_of_the_engine() {
        let dir = nvdata_testkit::TempDir::new("sweep-engine-log");
        assert_eq!(engine_log_under(&dir.path().join("none")).len(), 0);
        let a = dir.path().join("start-1").join("a");
        let b = dir.path().join("start-2").join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(
            a.join("log.jsonl"),
            concat!(
                r#"{"ts":"2026-11-16T09:40:19.586Z","level":"info","message":"fine"}"#,
                "\n",
                r#"{"ts":"2026-11-16T09:40:19.900Z","level":"warn","message":"Missing texture"}"#,
                "\n",
                r#"{"ts":"2026-11-16T09:40:20.000Z","level":"warn","message":"Missing texture"}"#,
                "\n",
                "not json\n",
                r#"{"ts":"2026-11-16T09:43:31.000Z","level":"error","message":"Access violation"}"#,
                "\n",
                r#"{"ts":"2026-11-16T09:43:32.000Z","level":"warn","message":"  "}"#,
                "\n",
            ),
        )
        .unwrap();
        std::fs::write(
            b.join("log.jsonl"),
            r#"{"ts":"2026-11-16T09:41:00.000Z","level":"fatal","message":"Out of memory"}"#,
        )
        .unwrap();
        std::fs::write(dir.path().join("loose.md"), "x").unwrap();
        let lines = engine_log_under(dir.path());
        let seen: Vec<_> = lines
            .iter()
            .map(|l| (l.at_secs, l.error, l.text.as_str()))
            .collect();
        assert_eq!(
            seen,
            [
                (T0 + 19, false, "Missing texture"),
                (T0 + 60, true, "Out of memory"),
                (T0 + 211, true, "Access violation"),
            ]
        );
    }

    fn jsonl(rows: &[(&str, &str, &str)]) -> String {
        use std::fmt::Write as _;
        rows.iter().fold(String::new(), |mut out, (ts, level, msg)| {
            let _ = writeln!(
                out,
                "{{\"ts\":\"2026-11-16T09:40:{ts}Z\",\"level\":\"{level}\",\"message\":\"{msg}\"}}"
            );
            out
        })
    }

    #[test]
    fn a_line_for_each_place_says_its_load_time_hitches_and_result_and_the_warnings_name_their_place()
     {
        let dir = nvdata_testkit::TempDir::new("sweep-places");
        let run1 = dir.path().join("run1").join("soak");
        let run2 = dir.path().join("run2").join("soak");
        std::fs::create_dir_all(&run1).unwrap();
        std::fs::create_dir_all(&run2).unwrap();
        std::fs::write(
            run1.join("log.jsonl"),
            jsonl(&[
                ("10.000", "info", "scene: sending the player to Goodsprings from the Menu screen"),
                ("12.000", "warn", "Missing texture"),
                ("12.500", "info", "scene: place Goodsprings loaded in 2.4 s"),
                ("13.000", "info", "scene: place Goodsprings: turning"),
                ("14.000", "info", "scene: place Goodsprings: walking"),
                ("15.000", "info", "scene: soak Goodsprings frames 60 avg_ms 5.0 p99_ms 6.0 max_ms 9.0 low1_fps 100.0 passes 1 spread_pct 0.0 p50_ms 5.0 low01_fps 90.0 hitches 3"),
                ("16.000", "info", "scene: sending the player to Primm from the Play screen"),
                ("19.000", "info", "scene: place Primm loaded in 3.0 s"),
                ("20.000", "info", "scene: place Primm: turning"),
                ("21.000", "error", "Access violation"),
            ]),
        )
        .unwrap();
        // The engine was started again after the crash; run10 comes after run2.
        std::fs::write(
            run2.join("log.jsonl"),
            jsonl(&[
                (
                    "30.000",
                    "info",
                    "scene: sending the player to Novac from the Menu screen",
                ),
                (
                    "31.000",
                    "info",
                    "scene: soak Novac frames 60 avg_ms 5.0 max_ms 9.0",
                ),
            ]),
        )
        .unwrap();
        let logs = read_logs(dir.path());
        let seen: Vec<_> = logs
            .places
            .iter()
            .map(|p| {
                (
                    p.name.as_str(),
                    p.at_secs,
                    p.load_secs,
                    p.hitches,
                    p.passed,
                    p.last_action.as_str(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                ("Goodsprings", T0 + 10, Some(2.4), Some(3), true, "done"),
                ("Primm", T0 + 16, Some(3.0), None, false, "turning"),
                ("Novac", T0 + 30, None, None, true, "done"),
            ]
        );
        let said: Vec<_> = logs
            .engine
            .iter()
            .map(|l| (l.place.as_str(), l.error, l.text.as_str()))
            .collect();
        assert_eq!(
            said,
            [
                ("Goodsprings", false, "Missing texture"),
                ("Primm", true, "Access violation")
            ]
        );
    }

    #[test]
    fn the_starts_are_read_in_the_order_they_ran() {
        let dir = nvdata_testkit::TempDir::new("sweep-order");
        for n in [10, 2, 1] {
            let d = dir.path().join(format!("run{n}")).join("soak");
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("log.jsonl"), "").unwrap();
        }
        let order: Vec<String> = log_files(dir.path())
            .iter()
            .map(|f| {
                f.parent()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(order, ["run1", "run2", "run10"]);
    }

    #[test]
    fn an_engine_time_stamp_reads_as_unix_seconds_and_anything_else_as_none() {
        assert_eq!(epoch_of("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(epoch_of("2023-11-14T22:13:20.123Z"), Some(1_700_000_000));
        assert_eq!(epoch_of("2024-02-29T00:00:01Z"), Some(1_709_164_801));
        assert_eq!(epoch_of("T"), None);
        assert_eq!(epoch_of("2023-13-14T22:13:20Z"), None);
        assert_eq!(epoch_of("2023-11-14T22:13Z"), None);
        assert_eq!(epoch_of("yesterday"), None);
    }

    #[test]
    fn the_hitches_are_counted_over_the_folders_of_a_sweep() {
        let dir = nvdata_testkit::TempDir::new("sweep-hitches");
        assert_eq!(hitches_under(&dir.path().join("none")), 0);
        let run = dir.path().join("start-1").join("a");
        std::fs::create_dir_all(&run).unwrap();
        std::fs::write(run.join("run.log"), "hitch: 90ms\nok\nhitch: 70ms\n").unwrap();
        std::fs::create_dir_all(dir.path().join("start-2").join("b")).unwrap();
        std::fs::write(dir.path().join("loose.md"), "hitch: x\n").unwrap();
        assert_eq!(hitches_under(dir.path()), 2);
    }

    #[test]
    fn ending_no_start_does_nothing_and_a_stopped_launcher_starts_nothing() {
        end_start(0);
        let mut launcher = SceneLauncher::new(&super::super::Start::default());
        let halt = Arc::new(Halt::default());
        launcher.halt = Some(Arc::clone(&halt));
        halt.stopped.store(true, Ordering::SeqCst);
        let dir = nvdata_testkit::TempDir::new("sweep-halt");
        let spec = tool::StartSpec {
            kind: "sweep".into(),
            name: "a".into(),
            viewer: "/none".into(),
            game_dir: dir.path().to_path_buf(),
            env: vec![],
            concurrent: 1,
            lock: None,
        };
        let log = std::fs::File::create(dir.path().join("log")).unwrap();
        let err = tool::Launcher::launch(&launcher, &spec, log).err().unwrap();
        assert_eq!(err, super::super::STOPPED);
    }

    #[test]
    fn a_place_that_failed_is_handed_on_when_the_sweep_finds_it() {
        use tool::SweepObserver as _;
        let names = vec!["a".to_owned(), "b".to_owned()];
        let stop = || false;
        let w = Watcher::new(&names, &stop);
        assert_eq!(w.take_crashed(), [] as [(String, std::path::PathBuf); 0]);
        w.event(tool::SweepEvent::Crashed {
            index: 1,
            name: "b".to_owned(),
            log: PathBuf::from("/out/run.log"),
        });
        assert_eq!(
            w.take_crashed(),
            [("b".to_owned(), PathBuf::from("/out/run.log"))]
        );
        assert!(w.take_crashed().is_empty(), "told once");
    }
}
