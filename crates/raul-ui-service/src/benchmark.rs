// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The in-engine benchmark as a typed job of the window (ADR-0016): `raul bench game` over the built-in `route` suite, in
//! this process, with a Cancel that ends the game start and one result document.
//!
//! The job prints `raul-events` lines (a progress line, then `result` and `finished`) so the job table follows it like
//! the stability test; the `result` line is a [`BenchmarkResult`]. The Benchmarks page keeps the last result and the one before
//! it per profile ([`BenchmarkRecord`]), which is what "Against 23 Nov" compares.
//!
//! The run is behind [`BenchRunner`], so a test runs the job with a script and no game.

use crate::direct::DirectJob;
use raul_cli_legacy::scene::{BenchEnd, BenchLive, BenchRoute, BenchSummary};
use raul_core::context::Context;
use raul_core::game_settings::{Values, Window};
use raul_core::update::BenchWindow;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

/// The suite the benchmark runs: the engine's heavy places (Goodsprings's street, the top of Hoover Dam, Freeside and
/// the Strip inside, Big MT when Old World Blues is in the load order), each walking a route planned with the game's own
/// pathing (nv-rs `docs/fork/scenes/bench-route.toml`).
pub const SUITE: &str = "route";

/// What the benchmark is asked: which setup.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BenchmarkRequest {
    /// The Instance; `None`: the one `raul config` names.
    pub instance: Option<PathBuf>,
    /// The Profile; `None`: the Instance's own.
    pub profile: Option<String>,
    /// How the game's window is while it runs; `None`: the person's setting.
    pub window: Option<BenchWindow>,
    /// The game settings of the run, for its own copy of the game configuration; `None`: the same as the game settings
    /// of the Profile. The person's own game files are never changed either way.
    pub settings: Option<Values>,
}

/// Which game settings a benchmark runs with, as the Profile keeps the choice: the same as the game settings (the
/// default), or settings of its own that hold for the benchmark alone.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SettingsChoice {
    /// "Custom" is chosen.
    pub custom: bool,
    /// The custom settings, kept even while "Same as the game settings" is chosen; `None` until they are first edited.
    pub values: Option<Values>,
}

impl SettingsChoice {
    /// The settings a run takes: the custom ones, or `None` for the same as the game settings.
    pub fn for_run(&self, game: &Values) -> Option<Values> {
        self.custom
            .then(|| self.values.clone().unwrap_or_else(|| game.clone()))
    }

    /// What a run records of its settings, given the game settings the person has.
    pub fn recorded(&self, game: &Values) -> RunSettings {
        RunSettings {
            custom: self.custom,
            values: self.for_run(game).unwrap_or_else(|| game.clone()),
        }
    }
}

/// The settings a run ran with, kept with its result.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunSettings {
    /// They were the benchmark's own, not the game settings.
    pub custom: bool,
    /// The options of the run.
    pub values: Values,
}

/// The window mode in words.
fn window_word(w: Window) -> &'static str {
    match w {
        Window::Fullscreen => "Full screen",
        Window::Borderless => "Borderless",
        Window::Windowed => "Windowed",
    }
}

/// The options that matter for a frame rate in one line: `1920×1080 · Full screen · frame cap 60 · shadows 3`.
pub fn describe_settings(v: &Values) -> String {
    let cap = if v.frame_cap == 0 {
        "no frame cap".to_owned()
    } else {
        format!("frame cap {}", v.frame_cap)
    };
    format!(
        "{}\u{d7}{} \u{b7} {} \u{b7} {cap} \u{b7} vsync {} \u{b7} shadows {} \u{b7} filtering {}",
        v.width,
        v.height,
        window_word(v.window),
        if v.vsync { "on" } else { "off" },
        v.shadow,
        if v.anisotropy <= 1 {
            "off".to_owned()
        } else {
            format!("{}\u{d7}", v.anisotropy)
        },
    )
}

/// The options that differ between two sets, each as `Label: before to after`.
pub fn settings_differences(a: &Values, b: &Values) -> Vec<String> {
    let onoff = |x: bool| if x { "on" } else { "off" }.to_owned();
    let rows: [(&str, String, String); 17] = [
        ("Display", a.display.clone(), b.display.clone()),
        (
            "Resolution",
            format!("{}\u{d7}{}", a.width, a.height),
            format!("{}\u{d7}{}", b.width, b.height),
        ),
        (
            "Window mode",
            window_word(a.window).to_owned(),
            window_word(b.window).to_owned(),
        ),
        (
            "Frame rate cap",
            a.frame_cap.to_string(),
            b.frame_cap.to_string(),
        ),
        ("Vsync", onoff(a.vsync), onoff(b.vsync)),
        ("Upscaling", onoff(a.upscaling), onoff(b.upscaling)),
        ("Look", format!("{:?}", a.look), format!("{:?}", b.look)),
        (
            "Shadow distance",
            a.shadow.to_string(),
            b.shadow.to_string(),
        ),
        (
            "Texture filtering",
            a.anisotropy.to_string(),
            b.anisotropy.to_string(),
        ),
        ("Field of view", a.fov.to_string(), b.fov.to_string()),
        ("Subtitles", onoff(a.subtitles), onoff(b.subtitles)),
        ("Volume", a.volume.to_string(), b.volume.to_string()),
        ("Music", onoff(a.music), onoff(b.music)),
        (
            "Mouse sensitivity",
            a.sensitivity.to_string(),
            b.sensitivity.to_string(),
        ),
        ("Mouse acceleration", onoff(a.accel), onoff(b.accel)),
        (
            "Vertical mouse match",
            onoff(a.vertical_match),
            onoff(b.vertical_match),
        ),
        ("Invert Y", onoff(a.invert_y), onoff(b.invert_y)),
    ];
    let mut out: Vec<String> = rows
        .into_iter()
        .filter(|(_, x, y)| x != y)
        .map(|(label, x, y)| format!("{label} {x} to {y}"))
        .collect();
    if a.hand != b.hand || a.other != b.other {
        out.push("Lines edited in the INI files".to_owned());
    }
    out
}

/// A change of the game settings between two runs of the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsChange {
    /// The run after the change: the change sits between it and the run before it.
    pub at: usize,
    /// What differs, one entry per option.
    pub differences: Vec<String>,
}

impl SettingsChange {
    /// "Settings changed: Resolution 1920x1080 to 1280x720".
    pub fn text(&self) -> String {
        format!("Different settings: {}", self.differences.join(", "))
    }
}

/// What one benchmark measured: the `result` line of the stream.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkResult {
    /// Unix seconds when it finished.
    pub at_secs: u64,
    /// Average frames per second.
    pub avg_fps: f64,
    /// The 1 % low, in frames per second: the engine works it out from the frame times of each place, and the run's is the
    /// lowest of the places' (the engine does not pool the frames of the whole run).
    pub low1_fps: f64,
    /// The average frame time in milliseconds.
    pub frame_ms: f64,
    /// The 99th percentile frame time in milliseconds: the worst place's.
    pub p99_ms: f64,
    /// Frames per second at each place of the run, in order: the line of the chart.
    pub samples: Vec<f64>,
    /// The places the engine measured under a frame cap (a cutscene's 60 fps, a limiter): they are left out of the
    /// numbers above and listed so the card can say so.
    #[serde(default)]
    pub capped: Vec<String>,
    /// The route each place walked, from above, as the engine planned it with the game's own pathing: the card draws a
    /// small map of each. Empty for a run of an engine that walks no routes, and for runs kept before there were any.
    #[serde(default)]
    pub routes: Vec<BenchRoute>,
}

impl BenchmarkResult {
    /// The result of `summary`, finished at `at_secs`.
    pub fn of(summary: &BenchSummary, at_secs: u64) -> Self {
        Self {
            at_secs,
            avg_fps: summary.avg_fps,
            low1_fps: summary.low1_fps,
            frame_ms: summary.frame_ms,
            p99_ms: summary.p99_ms,
            samples: summary.places.iter().map(|p| p.fps).collect(),
            capped: summary
                .places
                .iter()
                .filter(|p| p.capped.is_some())
                .map(|p| p.place.clone())
                .collect(),
            routes: summary.routes.clone(),
        }
    }
}

/// One benchmark run as the window keeps it: what it measured and the setup it measured.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BenchmarkRun {
    /// What the run measured.
    pub result: BenchmarkResult,
    /// The signature of the mod setup at the time (`raul_core::stability::signature`); empty for a run saved before the
    /// window kept it, which no setup change can be told from.
    pub signature: String,
    /// The mods that were on, in order, so a change of setup can say what changed.
    pub mods: Vec<String>,
    /// The game settings the run ran with; `None` for a run saved before the window kept them, which no change of
    /// settings can be told from.
    pub settings: Option<RunSettings>,
}

/// A change of the mod setup between two runs of the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupChange {
    /// The run after the change: the change sits between it and the run before it.
    pub at: usize,
    /// Mods that are on now and were not.
    pub added: Vec<String>,
    /// Mods that were on and are not.
    pub removed: Vec<String>,
}

impl SetupChange {
    /// "Added A, B; removed C", or "Mods reordered" when the same mods are on in another order or plugins changed.
    pub fn text(&self) -> String {
        let mut parts = Vec::new();
        if !self.added.is_empty() {
            parts.push(format!("Added {}", self.added.join(", ")));
        }
        if !self.removed.is_empty() {
            parts.push(format!("removed {}", self.removed.join(", ")));
        }
        if parts.is_empty() {
            return "Setup changed".to_owned();
        }
        let text = parts.join("; ");
        let mut chars = text.chars();
        chars.next().map_or_else(String::new, |c| {
            c.to_uppercase().chain(chars).collect::<String>()
        })
    }
}

/// The most runs a profile keeps; the oldest go first.
pub const RUNS_MAX: usize = 200;

/// The benchmark runs of a profile, oldest first. A record saved before the history (the last run and the one before it)
/// reads as the first runs of the history.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "RecordOnDisk")]
pub struct BenchmarkRecord {
    /// Every kept run, oldest first.
    pub runs: Vec<BenchmarkRun>,
    /// Which game settings the next run takes, with the custom ones: kept per profile.
    pub choice: SettingsChoice,
}

/// What is read from disk: the history, or the two runs older versions kept.
#[derive(Deserialize, Default)]
#[serde(default)]
struct RecordOnDisk {
    runs: Vec<BenchmarkRun>,
    choice: SettingsChoice,
    last: Option<BenchmarkResult>,
    previous: Option<BenchmarkResult>,
}

impl From<RecordOnDisk> for BenchmarkRecord {
    fn from(disk: RecordOnDisk) -> Self {
        let mut runs = disk.runs;
        if runs.is_empty() {
            runs = disk
                .previous
                .into_iter()
                .chain(disk.last)
                .map(|result| BenchmarkRun {
                    result,
                    ..BenchmarkRun::default()
                })
                .collect();
        }
        Self {
            runs,
            choice: disk.choice,
        }
    }
}

impl BenchmarkRecord {
    /// Keeps `result` as the latest run, measured on the setup `signature` with `mods` on.
    pub fn push(&mut self, result: BenchmarkResult, signature: &str, mods: &[String]) {
        self.push_with(result, signature, mods, None);
    }

    /// [`BenchmarkRecord::push`] with the game settings the run ran with.
    pub fn push_with(
        &mut self,
        result: BenchmarkResult,
        signature: &str,
        mods: &[String],
        settings: Option<RunSettings>,
    ) {
        self.runs.push(BenchmarkRun {
            result,
            signature: signature.to_owned(),
            mods: mods.to_vec(),
            settings,
        });
        if self.runs.len() > RUNS_MAX {
            self.runs.remove(0);
        }
    }

    /// The latest run.
    pub fn last(&self) -> Option<&BenchmarkResult> {
        self.runs.last().map(|r| &r.result)
    }

    /// The run before the latest.
    pub fn previous(&self) -> Option<&BenchmarkResult> {
        self.runs
            .len()
            .checked_sub(2)
            .and_then(|i| self.runs.get(i))
            .map(|r| &r.result)
    }

    /// How much the average frame rate changed since the previous run, in percent (positive: faster); `None` without a
    /// previous run, or one that ran at no frames.
    pub fn against_percent(&self) -> Option<f64> {
        let (last, previous) = (self.last()?, self.previous()?);
        (previous.avg_fps > 0.0)
            .then(|| (last.avg_fps - previous.avg_fps) / previous.avg_fps * 100.0)
    }

    /// Where the game settings differed between two runs that both know theirs, oldest first.
    pub fn settings_changes(&self) -> Vec<SettingsChange> {
        self.runs
            .windows(2)
            .enumerate()
            .filter_map(|(i, w)| {
                let (a, b) = (w[0].settings.as_ref()?, w[1].settings.as_ref()?);
                let mut differences = settings_differences(&a.values, &b.values);
                if differences.is_empty() && a.custom != b.custom {
                    differences.push(if b.custom {
                        "Custom settings".to_owned()
                    } else {
                        "Same as the game settings".to_owned()
                    });
                }
                (!differences.is_empty()).then_some(SettingsChange {
                    at: i + 1,
                    differences,
                })
            })
            .collect()
    }

    /// Where the mod setup changed between two runs that both know theirs, oldest first.
    pub fn setup_changes(&self) -> Vec<SetupChange> {
        self.runs
            .windows(2)
            .enumerate()
            .filter(|(_, w)| {
                !w[0].signature.is_empty()
                    && !w[1].signature.is_empty()
                    && w[0].signature != w[1].signature
            })
            .map(|(i, w)| SetupChange {
                at: i + 1,
                added: w[1]
                    .mods
                    .iter()
                    .filter(|m| !w[0].mods.contains(m))
                    .cloned()
                    .collect(),
                removed: w[0]
                    .mods
                    .iter()
                    .filter(|m| !w[1].mods.contains(m))
                    .cloned()
                    .collect(),
            })
            .collect()
    }
}

/// The result a finished job printed, if it printed one.
pub fn parse_result(stdout: &str) -> Option<BenchmarkResult> {
    stdout.lines().find_map(|line| {
        let value: serde_json::Value = serde_json::from_str(line).ok()?;
        (value.get("event")?.as_str()? == "result")
            .then(|| serde_json::from_value(value.get("result")?.clone()).ok())?
    })
}

/// The line the run says first and with every count: the card shows its own words for it.
pub const RUNNING: &str = "Running the benchmark";

/// A place of the suite in words: the route suite's own names as people know them (`hoover-dam`: Hoover Dam), any other
/// with its dashes as spaces and a capital first letter.
pub fn place_name(place: &str) -> String {
    let known = [
        ("goodsprings", "Goodsprings"),
        ("hoover-dam", "Hoover Dam"),
        ("freeside", "Freeside"),
        ("strip", "The Strip"),
        ("big-mt", "Big MT"),
    ];
    if let Some((_, name)) = known.iter().find(|(id, _)| *id == place) {
        return (*name).to_owned();
    }
    let mut name = place.replace(['-', '_'], " ");
    if let Some(first) = name.get(..1) {
        name = first.to_uppercase() + &name[1..];
    }
    name
}

/// The place and frame rate in words, as the run tells them: `Docs house · 62 fps`.
pub fn live_message(live: &BenchLive) -> String {
    let mut place = live.place.replace(['-', '_'], " ");
    if let Some(first) = place.get(..1) {
        place = first.to_uppercase() + &place[1..];
    }
    format!("{place} · {:.0} fps", live.fps)
}

/// The place and frame rate the run last told, from the last lines of its job: `None` before it has told one.
pub fn live_text(log_tail: &[String]) -> Option<&str> {
    log_tail
        .last()
        .map(String::as_str)
        .filter(|line| *line != RUNNING && line.contains(" fps"))
}

/// What runs the benchmark.
pub trait BenchRunner: Send + Sync {
    /// Runs the benchmark, ending it early when `stop` says so.
    ///
    /// # Errors
    /// Why it could not run at all (no game, no engine, the game lock is held).
    fn bench(&self, stop: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String>;

    /// [`BenchRunner::bench`] that tells `progress` the places measured and the places of the suite as it goes. A runner
    /// that cannot tell runs as [`BenchRunner::bench`], and the card's bar stays the moving one.
    ///
    /// # Errors
    /// As [`BenchRunner::bench`].
    fn bench_with_progress(
        &self,
        stop: &(dyn Fn() -> bool + Sync),
        progress: &mut dyn FnMut(u32, u32),
    ) -> Result<BenchEnd, String> {
        let _ = progress;
        self.bench(stop)
    }

    /// [`BenchRunner::bench_with_progress`] that also tells `live` the place the game is at and its frame rate. A runner
    /// that cannot tell runs as [`BenchRunner::bench_with_progress`].
    ///
    /// # Errors
    /// As [`BenchRunner::bench`].
    fn bench_live(
        &self,
        stop: &(dyn Fn() -> bool + Sync),
        progress: &mut dyn FnMut(u32, u32),
        live: &mut dyn FnMut(&BenchLive),
    ) -> Result<BenchEnd, String> {
        let _ = live;
        self.bench_with_progress(stop, progress)
    }
}

/// The real run: the engine's tool, linked into `raul`, over the Profile of the Instance.
#[derive(Debug, Clone)]
pub struct EngineBench {
    context: Context,
    request: BenchmarkRequest,
}

impl EngineBench {
    /// The run over what `request` names, reading `raul config` from `context`.
    pub fn new(context: Context, request: &BenchmarkRequest) -> Self {
        Self {
            context,
            request: request.clone(),
        }
    }
}

impl BenchRunner for EngineBench {
    fn bench(&self, stop: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String> {
        self.bench_with_progress(stop, &mut |_, _| {})
    }

    fn bench_with_progress(
        &self,
        stop: &(dyn Fn() -> bool + Sync),
        progress: &mut dyn FnMut(u32, u32),
    ) -> Result<BenchEnd, String> {
        self.bench_live(stop, progress, &mut |_| {})
    }

    fn bench_live(
        &self,
        stop: &(dyn Fn() -> bool + Sync),
        progress: &mut dyn FnMut(u32, u32),
        live: &mut dyn FnMut(&BenchLive),
    ) -> Result<BenchEnd, String> {
        raul_cli_legacy::scene::bench_built_in_live(
            &self.context,
            self.request.instance.as_deref(),
            self.request.profile.as_deref(),
            SUITE,
            self.request.window,
            self.request.settings.as_ref(),
            stop,
            progress,
            live,
        )
    }
}

/// The job that runs the benchmark with `runner`; `now` says the time a result is stamped with.
pub fn job(runner: Arc<dyn BenchRunner>, now: fn() -> u64) -> DirectJob {
    DirectJob::streaming(None, move |sink, cancel| {
        let stop = || cancel.is_cancelled();
        run(runner.as_ref(), &stop, now, sink)
    })
}

/// The seconds since the Unix epoch.
pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The `raul-events` lines of the run, and its exit code and the reason when it did not end well.
fn run(
    runner: &dyn BenchRunner,
    stop: &(dyn Fn() -> bool + Sync),
    now: fn() -> u64,
    sink: &mut dyn FnMut(&str),
) -> (u8, Option<String>) {
    let mut seq = 0u64;
    let say = std::cell::RefCell::new(|event: serde_json::Value| {
        seq += 1;
        let mut line = serde_json::json!({
            "schema_version": 1, "contract": "raul-events", "seq": seq, "command": "bench",
        });
        if let (Some(line), Some(event)) = (line.as_object_mut(), event.as_object()) {
            line.extend(event.clone());
        }
        sink(&line.to_string());
    });
    let finish =
        |say: &mut dyn FnMut(serde_json::Value), status: &str, exit: u8, why: Option<&str>| {
            say(serde_json::json!({
                "event": "finished", "status": status, "exit_code": exit, "code": null,
                "message": why, "resumable": false, "changed": false,
            }));
        };
    (say.borrow_mut())(serde_json::json!({
        "event": "progress", "phase": "benchmark", "done": 0, "of": 1, "message": RUNNING,
    }));
    // The places measured out of the suite's, as the runner tells them: the card's bar fills with them (A62).
    let counted = std::cell::Cell::new((0u32, 1u32));
    let mut places = |done: u32, of: u32| {
        counted.set((done, of));
        (say.borrow_mut())(serde_json::json!({
            "event": "progress", "phase": "benchmark", "done": done, "of": of, "message": RUNNING,
        }));
    };
    // Where the game is and how fast it runs: a progress line with the count as it stands and the place in its message.
    let mut live = |at: &BenchLive| {
        let (done, of) = counted.get();
        (say.borrow_mut())(serde_json::json!({
            "event": "progress", "phase": "benchmark", "done": done, "of": of, "message": live_message(at),
        }));
    };
    match runner.bench_live(stop, &mut places, &mut live) {
        Err(why) => {
            finish(&mut *say.borrow_mut(), "failed", 4, Some(&why));
            (4, Some(why))
        }
        Ok(BenchEnd::Stopped) => {
            let why = "the benchmark was stopped";
            finish(&mut *say.borrow_mut(), "cancelled", 4, Some(why));
            (4, Some(why.to_owned()))
        }
        Ok(BenchEnd::Done(summary)) => {
            let result = BenchmarkResult::of(&summary, now());
            (say.borrow_mut())(serde_json::json!({ "event": "result", "result": result }));
            finish(&mut *say.borrow_mut(), "success", 0, None);
            (0, None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::CancelHandle;
    use crate::jobs::JobSpec;
    use crate::registry::Action;
    use raul_cli_legacy::scene::BenchPlace;
    use raul_ui_model::job::{JobId, JobState, JobTable, Outcome};

    enum Script {
        Done,
        Refuse(&'static str),
        WaitForStop,
    }

    impl BenchRunner for Script {
        fn bench(&self, stop: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String> {
            match self {
                Script::Done => Ok(BenchEnd::Done(BenchSummary {
                    routes: Vec::new(),
                    name: "quick-1".into(),
                    avg_fps: 74.0,
                    low1_fps: 47.0,
                    frame_ms: 13.5,
                    p99_ms: 23.0,
                    places: vec![
                        BenchPlace {
                            place: "a".into(),
                            fps: 68.0,
                            capped: None,
                        },
                        BenchPlace {
                            place: "b".into(),
                            fps: 71.0,
                            capped: None,
                        },
                    ],
                })),
                Script::Refuse(why) => Err((*why).to_owned()),
                Script::WaitForStop => {
                    while !stop() {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Ok(BenchEnd::Stopped)
                }
            }
        }
    }

    fn run_job(script: Script, cancel: &CancelHandle) -> (JobTable, crate::exec::Output) {
        let mut table = JobTable::default();
        let spec = JobSpec::new(JobId(1), Action::Scene, Vec::new());
        let out = crate::direct::run_direct(
            &spec,
            job(Arc::new(script), || 1_732_752_000),
            &mut |e| {
                table.apply(e);
            },
            cancel,
        );
        (table, out)
    }

    #[test]
    fn a_finished_run_is_the_result_with_the_frame_rate_of_each_place() {
        let (table, out) = run_job(Script::Done, &CancelHandle::new());
        assert_eq!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Completed)
        );
        let r = parse_result(&out.stdout).unwrap();
        assert_eq!(
            (r.at_secs, r.avg_fps, r.low1_fps, r.frame_ms, r.p99_ms),
            (1_732_752_000, 74.0, 47.0, 13.5, 23.0)
        );
        assert_eq!(r.samples, [68.0, 71.0]);
        assert_eq!(out.code, Some(0));
    }

    /// A runner that measures three places, telling each one as the engine would, and then finishes as [`Script::Done`].
    struct ThreePlaces;

    impl BenchRunner for ThreePlaces {
        fn bench(&self, stop: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String> {
            Script::Done.bench(stop)
        }

        fn bench_with_progress(
            &self,
            stop: &(dyn Fn() -> bool + Sync),
            progress: &mut dyn FnMut(u32, u32),
        ) -> Result<BenchEnd, String> {
            for done in 0..=3 {
                progress(done, 3);
            }
            self.bench(stop)
        }
    }

    /// The job carries the places measured out of the suite's, so the card's bar fills instead of moving (A62).
    #[test]
    fn the_job_reports_the_places_measured_out_of_the_suite() {
        let mut table = JobTable::default();
        let mut seen = Vec::new();
        let spec = JobSpec::new(JobId(1), Action::Bench, Vec::new());
        let out = crate::direct::run_direct(
            &spec,
            job(Arc::new(ThreePlaces), || 1),
            &mut |e| {
                table.apply(e);
                if let Some(j) = table.get(JobId(1)) {
                    seen.push((j.done, j.total));
                }
            },
            &CancelHandle::new(),
        );
        assert_eq!(out.code, Some(0));
        for step in [(1, Some(3)), (2, Some(3)), (3, Some(3))] {
            assert!(seen.contains(&step), "{step:?} in {seen:?}");
        }
    }

    #[test]
    fn a_run_that_cannot_start_fails_the_job_with_the_reason() {
        let (table, out) = run_job(Script::Refuse("no game folder"), &CancelHandle::new());
        assert_eq!(parse_result(&out.stdout), None);
        assert!(out.stderr.contains("no game folder"), "{}", out.stderr);
        assert!(matches!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(o) if o != Outcome::Completed
        ));
    }

    #[test]
    fn a_stop_ends_the_run_cancelled_with_no_result() {
        let cancel = CancelHandle::new();
        let asker = cancel.clone();
        let stopper = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            asker.request();
        });
        let (table, out) = run_job(Script::WaitForStop, &cancel);
        stopper.join().unwrap();
        assert_eq!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Cancelled)
        );
        assert_eq!(parse_result(&out.stdout), None);
    }

    fn result(avg: f64) -> BenchmarkResult {
        BenchmarkResult {
            routes: Vec::new(),
            at_secs: 1,
            avg_fps: avg,
            low1_fps: 1.0,
            frame_ms: 1.0,
            p99_ms: 1.0,
            samples: vec![],
            capped: vec![],
        }
    }

    fn pushed(record: &mut BenchmarkRecord, avg: f64, sig: &str, mods: &[&str]) {
        let mods: Vec<String> = mods.iter().map(|m| (*m).to_owned()).collect();
        record.push(result(avg), sig, &mods);
    }

    #[test]
    fn the_record_keeps_every_run_and_compares_with_the_one_before() {
        let mut record = BenchmarkRecord::default();
        assert_eq!(record.against_percent(), None);
        assert_eq!((record.last(), record.previous()), (None, None));
        pushed(&mut record, 50.0, "a", &[]);
        assert_eq!(record.against_percent(), None);
        assert_eq!(record.previous(), None);
        pushed(&mut record, 52.0, "a", &[]);
        assert_eq!(record.previous(), Some(&result(50.0)));
        assert!((record.against_percent().unwrap() - 4.0).abs() < 1e-9);
        pushed(&mut record, 0.0, "a", &[]);
        pushed(&mut record, 10.0, "a", &[]);
        assert_eq!(record.against_percent(), None, "no frames before it");
        assert_eq!(record.runs.len(), 4, "all of them are kept");
    }

    #[test]
    fn the_oldest_runs_go_when_the_history_is_full() {
        let mut record = BenchmarkRecord::default();
        for i in 0..RUNS_MAX + 3 {
            pushed(&mut record, f64::from(u32::try_from(i).unwrap()), "a", &[]);
        }
        assert_eq!(record.runs.len(), RUNS_MAX);
        assert!((record.runs[0].result.avg_fps - 3.0).abs() < 1e-9);
    }

    #[test]
    fn a_change_of_setup_between_two_runs_says_what_changed_and_unknown_setups_say_nothing() {
        let mut record = BenchmarkRecord::default();
        pushed(&mut record, 50.0, "", &[]);
        pushed(&mut record, 51.0, "s1", &["A", "B"]);
        pushed(&mut record, 52.0, "s1", &["A", "B"]);
        pushed(&mut record, 53.0, "s2", &["A", "C", "D"]);
        pushed(&mut record, 54.0, "s3", &["A", "C", "D"]);
        let changes = record.setup_changes();
        assert_eq!(
            changes.len(),
            2,
            "a run saved without a setup marks nothing"
        );
        assert_eq!(changes[0].at, 3);
        assert_eq!(changes[0].text(), "Added C, D; removed B");
        assert_eq!(changes[1].at, 4);
        assert_eq!(
            changes[1].text(),
            "Setup changed",
            "same mods, another order"
        );
        let only_removed = SetupChange {
            at: 1,
            added: vec![],
            removed: vec!["X".into()],
        };
        assert_eq!(only_removed.text(), "Removed X");
    }

    #[test]
    fn a_record_saved_before_the_history_reads_as_its_first_runs() {
        let old = r#"{"last":{"at_secs":2,"avg_fps":60.0,"low1_fps":40.0,"frame_ms":16.0,"p99_ms":25.0,"samples":[1.0]},
            "previous":{"at_secs":1,"avg_fps":50.0,"low1_fps":30.0,"frame_ms":20.0,"p99_ms":30.0,"samples":[]}}"#;
        let record: BenchmarkRecord = serde_json::from_str(old).unwrap();
        assert_eq!(record.runs.len(), 2);
        assert_eq!(record.previous().unwrap().at_secs, 1);
        assert_eq!(record.last().unwrap().samples, [1.0]);
        assert!(record.runs.iter().all(|r| r.signature.is_empty()));
        let again: BenchmarkRecord =
            serde_json::from_str(&serde_json::to_string(&record).unwrap()).unwrap();
        assert_eq!(again, record, "the new shape reads back as it was written");
        let none: BenchmarkRecord = serde_json::from_str("{}").unwrap();
        assert_eq!(none.runs.len(), 0);
    }

    /// A runner that tells the places and the frame rate as the game goes, and one place under a cap.
    struct Telling;

    impl BenchRunner for Telling {
        fn bench(&self, _: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String> {
            unreachable!("the job asks for the live run")
        }

        fn bench_live(
            &self,
            _: &(dyn Fn() -> bool + Sync),
            progress: &mut dyn FnMut(u32, u32),
            live: &mut dyn FnMut(&BenchLive),
        ) -> Result<BenchEnd, String> {
            progress(0, 3);
            live(&BenchLive {
                place: "docs-house".into(),
                fps: 61.6,
            });
            progress(1, 3);
            Ok(BenchEnd::Done(BenchSummary {
                routes: Vec::new(),
                name: "quick-1".into(),
                avg_fps: 90.0,
                low1_fps: 50.0,
                frame_ms: 11.0,
                p99_ms: 20.0,
                places: vec![
                    BenchPlace {
                        place: "cutscene".into(),
                        fps: 60.0,
                        capped: Some("measured 60 fps is within 2% of the 60 fps cap value".into()),
                    },
                    BenchPlace {
                        place: "novac".into(),
                        fps: 90.0,
                        capped: None,
                    },
                ],
            }))
        }
    }

    #[test]
    fn the_run_tells_the_place_and_frame_rate_with_the_count_as_it_stands() {
        let mut table = JobTable::default();
        let spec = JobSpec::new(JobId(1), Action::Scene, Vec::new());
        let mut at_live = None;
        let out = crate::direct::run_direct(
            &spec,
            job(Arc::new(Telling), || 7),
            &mut |e| {
                table.apply(e);
                if let Some(j) = table.get(JobId(1))
                    && let Some(text) = live_text(&j.log_tail)
                {
                    at_live = Some((text.to_owned(), j.done, j.total));
                }
            },
            &CancelHandle::new(),
        );
        assert_eq!(out.code, Some(0));
        assert_eq!(
            at_live,
            Some(("Docs house · 62 fps".to_owned(), 0, Some(3))),
            "the place is told with the count of the moment"
        );
        // The count line after it has the plain words again: nothing live is shown for it.
        assert_eq!(live_text(&table.get(JobId(1)).unwrap().log_tail), None);
        let r = parse_result(&out.stdout).unwrap();
        assert_eq!(
            r.capped,
            ["cutscene"],
            "the capped place is named in the result"
        );
        assert_eq!(r.samples, [60.0, 90.0]);
    }

    #[test]
    fn a_result_saved_before_caps_were_flagged_has_none() {
        let old = r#"{"at_secs":1,"avg_fps":70.0,"low1_fps":40.0,"frame_ms":14.0,"p99_ms":20.0,"samples":[1.0]}"#;
        let r: BenchmarkResult = serde_json::from_str(old).unwrap();
        assert!(r.capped.is_empty());
    }

    #[test]
    fn a_place_is_named_in_words_and_only_a_line_with_a_rate_counts_as_live() {
        let at = |place: &str, fps: f64| {
            live_message(&BenchLive {
                place: place.into(),
                fps,
            })
        };
        assert_eq!(at("goodsprings", 88.4), "Goodsprings · 88 fps");
        assert_eq!(at("tops-casino-floor", 31.5), "Tops casino floor · 32 fps");
        assert_eq!(live_text(&[RUNNING.to_owned()]), None);
        assert_eq!(live_text(&[]), None);
        assert_eq!(
            live_text(&[RUNNING.to_owned(), "Novac · 70 fps".to_owned()]),
            Some("Novac · 70 fps")
        );
    }

    #[test]
    fn the_engine_run_without_a_game_is_refused_and_the_clock_runs() {
        let runner = EngineBench::new(
            Context::new(),
            &BenchmarkRequest {
                instance: None,
                profile: Some("nope".into()),
                window: Some(BenchWindow::Headless),
                settings: None,
            },
        );
        assert!(runner.bench(&|| false).is_err());
        assert!(now_secs() > 1_700_000_000);
    }
    fn at_size(w: u32, h: u32) -> RunSettings {
        RunSettings {
            custom: true,
            values: Values {
                width: w,
                height: h,
                ..Values::default()
            },
        }
    }

    #[test]
    fn the_choice_is_the_game_settings_until_custom_is_chosen_and_a_run_records_what_it_took() {
        let game = Values {
            width: 2560,
            height: 1440,
            ..Values::default()
        };
        let mut choice = SettingsChoice::default();
        assert_eq!(choice.for_run(&game), None);
        assert_eq!(
            choice.recorded(&game),
            RunSettings {
                custom: false,
                values: game.clone()
            }
        );
        choice.custom = true;
        assert_eq!(
            choice.for_run(&game),
            Some(game.clone()),
            "custom starts from the game settings"
        );
        choice.values = at_size(1280, 720).values.into();
        assert_eq!(choice.for_run(&game).unwrap().width, 1280);
        assert!(choice.recorded(&game).custom);
    }

    #[test]
    fn runs_with_different_settings_are_told_apart_and_runs_without_them_never_are() {
        let result = BenchmarkResult::default();
        let mut record = BenchmarkRecord::default();
        record.push(result.clone(), "a", &[]);
        record.push_with(result.clone(), "a", &[], Some(at_size(1920, 1080)));
        record.push_with(result.clone(), "a", &[], Some(at_size(1920, 1080)));
        record.push_with(result.clone(), "a", &[], Some(at_size(1280, 720)));
        let same = RunSettings {
            custom: false,
            values: at_size(1280, 720).values,
        };
        record.push_with(result, "a", &[], Some(same));
        let changes = record.settings_changes();
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].at, 3);
        assert_eq!(
            changes[0].text(),
            "Different settings: Resolution 1920\u{d7}1080 to 1280\u{d7}720"
        );
        assert_eq!(changes[1].at, 4);
        assert_eq!(changes[1].differences, ["Same as the game settings"]);
    }

    #[test]
    fn every_option_that_differs_is_named_and_the_description_names_the_look_of_the_run() {
        let a = Values::default();
        let b = Values {
            display: "Second".into(),
            window: Window::Windowed,
            frame_cap: 0,
            vsync: false,
            upscaling: true,
            look: raul_core::game_settings::Look::Modern,
            shadow: 5,
            anisotropy: 1,
            fov: 90,
            subtitles: false,
            volume: 10,
            music: false,
            sensitivity: 2.0,
            // Mouse acceleration is off by default (05521099), so the other run turns it on.
            accel: true,
            vertical_match: true,
            invert_y: true,
            ..Values::default()
        };
        assert_eq!(settings_differences(&a, &b).len(), 16);
        assert!(settings_differences(&a, &a).is_empty());
        let mut hand = a.clone();
        hand.hand.insert("fov".into(), vec!["80".into()]);
        assert_eq!(
            settings_differences(&a, &hand),
            ["Lines edited in the INI files"]
        );
        assert_eq!(
            describe_settings(&a),
            "1920\u{d7}1080 \u{b7} Full screen \u{b7} frame cap 60 \u{b7} vsync on \u{b7} shadows 3 \u{b7} filtering 8\u{d7}"
        );
        assert!(describe_settings(&b).contains("no frame cap"));
        assert!(describe_settings(&b).ends_with("filtering off"));
        assert_eq!(window_word(Window::Borderless), "Borderless");
    }

    #[test]
    fn the_choice_and_the_settings_of_a_run_are_kept_and_an_older_record_has_none() {
        let mut record = BenchmarkRecord {
            choice: SettingsChoice {
                custom: true,
                values: Some(Values::default()),
            },
            ..BenchmarkRecord::default()
        };
        record.push_with(
            BenchmarkResult::default(),
            "a",
            &[],
            Some(at_size(800, 600)),
        );
        let back: BenchmarkRecord =
            serde_json::from_str(&serde_json::to_string(&record).unwrap()).unwrap();
        assert_eq!(back, record);
        let old: BenchmarkRecord =
            serde_json::from_str(r#"{"runs":[{"result":{"at_secs":1,"avg_fps":1,"low1_fps":1,"frame_ms":1,"p99_ms":1,"samples":[]}}]}"#).unwrap();
        assert_eq!(old.runs[0].settings, None);
        assert_eq!(old.choice, SettingsChoice::default());
    }

    #[test]
    fn a_result_keeps_the_routes_of_its_summary_and_names_the_places_as_people_do() {
        let route = raul_cli_legacy::scene::BenchRoute {
            place: "hoover-dam".into(),
            points: vec![[0.0, 0.0], [5.0, 5.0]],
            no_path: None,
        };
        let summary = BenchSummary {
            routes: vec![route.clone()],
            name: "route-1".into(),
            avg_fps: 60.0,
            low1_fps: 40.0,
            frame_ms: 16.7,
            p99_ms: 30.0,
            places: Vec::new(),
        };
        let r = BenchmarkResult::of(&summary, 7);
        assert_eq!(r.routes, [route]);
        // A run kept before there were routes reads as one without them.
        let old: BenchmarkResult = serde_json::from_str(
            r#"{"at_secs":1,"avg_fps":1.0,"low1_fps":1.0,"frame_ms":1.0,"p99_ms":1.0,"samples":[]}"#,
        )
        .unwrap();
        assert_eq!(old.routes, Vec::new());
        assert_eq!(place_name("hoover-dam"), "Hoover Dam");
        assert_eq!(place_name("big-mt"), "Big MT");
        assert_eq!(place_name("strip"), "The Strip");
        assert_eq!(place_name("docs-house"), "Docs house");
        assert_eq!(place_name(""), "");
    }
}
