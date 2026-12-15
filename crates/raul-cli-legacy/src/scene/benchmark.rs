// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The in-engine benchmark as a call the window makes and a document the command line prints: `raul bench game` over a
//! built-in suite, read back from the engine's summary file.
//!
//! The numbers a person wants (average frames per second, the 1 % low, the frame time) are only in the engine's
//! `summary.json`; [`parse_summary`] reads them, and `raul bench game summary <file>` prints them as one JSON document.

use super::{Flags, Halt, SceneLauncher, lib_start, profile_start, setup, soak_request};
use fork_scene::tool;
use raul_core::context::Context;
use raul_core::update::BenchWindow;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

/// How the game's window is for `window`, in the engine's own settings (nv-rs `docs/fork/SCENE.md`, "bench"), every one
/// of them spelled out in every mode: the engine's tool fills in what a start does not say with its own default
/// (minimized), so a headless start that said nothing about the window got a minimized window (issue 984). Headless makes
/// no window (`NV_D3D9_OFFSCREEN=1`); minimized makes one that starts minimised and runs unpaced; full screen covers the
/// screen with the frame rate counter. Keys and the mouse never reach the game, in any mode; closing the window still
/// ends the run. The benchmark and the stability test both start the game this way.
pub fn window_env(window: BenchWindow) -> Vec<(String, String)> {
    let (offscreen, start, unpaced, borderless, fps) = match window {
        BenchWindow::Headless => ("1", "normal", "0", "0", "0"),
        // An empty NV_D3D9_OFFSCREEN is none: the game makes its window.
        BenchWindow::Minimized => ("", "minimized", "1", "0", "0"),
        BenchWindow::FullScreen => ("", "normal", "0", "1", "1"),
    };
    [
        ("NV_D3D9_OFFSCREEN", offscreen),
        ("NV_WINDOW_START", start),
        ("NV_WINDOW_UNPACED", unpaced),
        ("NV_BORDERLESS", borderless),
        ("NV_SHOW_FPS", fps),
        ("NV_WINDOW_INPUT", "off"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect()
}

/// The environment of the game start for the benchmark window `window`: the start goes straight to the first place (no
/// main menu and no movie, which run at a locked 60 fps and measure nothing), keeps the people and creatures with their AI
/// running (a large part of the cost of a busy place: they are processed as well as drawn, while the hour, the weather
/// and the interface stay frozen), walks the same short look at every place in every pass (a full turn, a few steps
/// out and back; a place with a route walks the route instead, and the engine writes the routes beside the summary),
/// plays no sound, and the window is as [`window_env`] says. `live`, when given, is the file the engine
/// keeps the current place and frame rate in. An engine that does not know a setting ignores it.
pub fn bench_env(window: BenchWindow, live: Option<&Path>) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = [
        ("NV_SCENE_MENU", "0"),
        ("NV_SCENE_INTRO", "0"),
        ("NV_SCENE_ACTORS", "1"),
        ("NV_SCENE_AI", "1"),
        ("NV_SCENE_LOOK", "pass"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();
    env.extend(window_env(window));
    if let Some(file) = live {
        env.push(("NV_SCENE_LIVE".to_owned(), file.display().to_string()));
    }
    env
}

/// Where a running benchmark is: the place the game is at and the frame rate of its last frames.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchLive {
    /// The place's name.
    pub place: String,
    /// Frames per second now.
    pub fps: f64,
}

/// The live file the engine keeps: `place<TAB>fps`. `None` while there is none or it says nothing readable.
fn read_live(file: &Path) -> Option<BenchLive> {
    let text = std::fs::read_to_string(file).ok()?;
    let (place, fps) = text.lines().next()?.split_once('\t')?;
    let fps = fps.trim().parse::<f64>().ok().filter(|f| f.is_finite())?;
    (!place.is_empty()).then(|| BenchLive {
        place: place.to_owned(),
        fps,
    })
}

/// How often a stop is looked for.
const TICK: Duration = Duration::from_millis(200);

/// The frame rate of one place of the suite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchPlace {
    /// The place's name.
    pub place: String,
    /// Its average frames per second.
    pub fps: f64,
    /// Why the engine marked the place as measured under a frame cap (a limiter, or a rate at a cap value such as a
    /// cutscene's 60); `None` for a place of an unlocked frame rate.
    #[serde(default)]
    pub capped: Option<String>,
}

/// What a finished benchmark measured: the headline numbers over the whole run and the frame rate of each place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchSummary {
    /// The run's name, `<suite>-<stamp>`.
    pub name: String,
    /// Average frames per second over the run (frames weighted).
    pub avg_fps: f64,
    /// The 1 % low, in frames per second: the worst place's.
    pub low1_fps: f64,
    /// The average frame time in milliseconds.
    pub frame_ms: f64,
    /// The 99th percentile frame time in milliseconds: the worst place's.
    pub p99_ms: f64,
    /// The frame rate of each place, in the order the suite loads them.
    pub places: Vec<BenchPlace>,
    /// The route each place walked, as the engine planned it with the game's own pathing (`routes.json` beside the
    /// summary); empty for an engine that walks no routes.
    #[serde(default)]
    pub routes: Vec<BenchRoute>,
}

/// The most points a route keeps: enough for a small map, few enough to keep with every run.
pub const ROUTE_POINTS: usize = 64;

/// The route one place walked, seen from above: the points in game units (x east, y north), or why the place had none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchRoute {
    /// The place's name.
    pub place: String,
    /// The points walked, east and north, at most [`ROUTE_POINTS`] of them, the first and the last always kept.
    #[serde(default)]
    pub points: Vec<[f64; 2]>,
    /// Why the game's pathing found no route, when it did not: the place was skipped.
    #[serde(default)]
    pub no_path: Option<String>,
}

/// Reads the engine's routes file (`nv-rs-scene-routes/1`: one entry a place, with its points or `no_path`).
///
/// # Errors
/// What is wrong with the text: not JSON, or not a routes file.
pub fn parse_routes(text: &str) -> Result<Vec<BenchRoute>, String> {
    let doc: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("not a routes file: {e}"))?;
    if doc.get("schema").and_then(serde_json::Value::as_str) != Some("nv-rs-scene-routes/1") {
        return Err("not a routes file: no schema nv-rs-scene-routes/1".to_owned());
    }
    let rows = doc
        .get("routes")
        .and_then(serde_json::Value::as_array)
        .ok_or("not a routes file: no routes")?;
    Ok(rows
        .iter()
        .filter_map(|row| {
            let place = row.get("place")?.as_str()?.to_owned();
            if let Some(why) = row.get("no_path").and_then(serde_json::Value::as_str) {
                return Some(BenchRoute {
                    place,
                    points: Vec::new(),
                    no_path: Some(why.to_owned()),
                });
            }
            let points: Vec<[f64; 2]> = row
                .get("points")?
                .as_array()?
                .iter()
                .filter_map(|p| Some([p.get(0)?.as_f64()?, p.get(1)?.as_f64()?]))
                .collect();
            Some(BenchRoute {
                place,
                points: thin(&points, ROUTE_POINTS),
                no_path: None,
            })
        })
        .collect())
}

/// At most `most` of `points`, evenly spread, the first and the last kept.
fn thin(points: &[[f64; 2]], most: usize) -> Vec<[f64; 2]> {
    if points.len() <= most || most < 2 {
        return points.to_vec();
    }
    let last = points.len() - 1;
    (0..most).map(|i| points[i * last / (most - 1)]).collect()
}

/// Reads the engine's `summary.json`.
///
/// # Errors
/// What is wrong with the text: not JSON, or without the numbers of a run.
pub fn parse_summary(text: &str) -> Result<BenchSummary, String> {
    let doc: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("not a bench summary: {e}"))?;
    let play = doc
        .pointer("/metrics/frame_time_play")
        .ok_or("not a bench summary: no metrics.frame_time_play")?;
    let num = |key: &str| {
        play.get(key)
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| format!("not a bench summary: no {key} in the frame time"))
    };
    let places = doc
        .pointer("/metrics/phases")
        .and_then(serde_json::Value::as_array)
        .map_or_else(Vec::new, |rows| {
            rows.iter()
                .filter_map(|row| {
                    let name = row.get("name")?.as_str()?;
                    Some(BenchPlace {
                        place: name.strip_suffix(".measured").unwrap_or(name).to_owned(),
                        fps: row.get("fps")?.as_f64()?,
                        capped: row
                            .get("capped")
                            .and_then(serde_json::Value::as_str)
                            .map(str::to_owned),
                    })
                })
                .collect()
        });
    Ok(BenchSummary {
        name: doc
            .get("name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        avg_fps: num("fps")?,
        low1_fps: num("low1_fps")?,
        frame_ms: num("avg_ms")?,
        p99_ms: num("p99_ms")?,
        places,
        routes: Vec::new(),
    })
}

/// `raul bench game summary <file>`: the numbers of a summary file as one JSON document.
pub(crate) fn print_summary(
    file: &Path,
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> u8 {
    let read = std::fs::read_to_string(file)
        .map_err(|e| format!("{}: {e}", file.display()))
        .and_then(|text| parse_summary(&text));
    match read {
        Ok(summary) => {
            let _ = writeln!(out, "{}", serde_json::json!(summary));
            crate::OK
        }
        Err(why) => {
            let _ = writeln!(err, "raul bench game: {why}");
            crate::REFUSED
        }
    }
}

/// How a benchmark ended.
#[derive(Debug, Clone, PartialEq)]
pub enum BenchEnd {
    /// The run finished and its summary was read.
    Done(BenchSummary),
    /// The run was stopped before it ended.
    Stopped,
}

/// Runs the benchmark `suite` over the Profile of the Instance (the game's own data without one), under the machine's
/// game lock. `stop` is asked about every fifth of a second; when it says yes the game start is ended.
///
/// # Errors
/// Why the benchmark could not be started or could not go on: no game folder, no engine in this build, the game lock is
/// held, or the run left no summary.
pub fn bench_built_in(
    ctx: &Context,
    instance: Option<&Path>,
    profile: Option<&str>,
    suite: &str,
    stop: &(dyn Fn() -> bool + Sync),
) -> Result<BenchEnd, String> {
    bench_built_in_observed(ctx, instance, profile, suite, stop, &mut |_, _| {})
}

/// The places of the built-in `suite`, if it is one and has any.
fn suite_places(suite: &str) -> Option<u32> {
    tool::SUITES
        .iter()
        .find(|(name, _)| *name == suite)
        .map(|(_, text)| u32::try_from(text.matches("[[place]]").count()).unwrap_or(u32::MAX))
        .filter(|n| *n > 0)
}

/// The places the engine has measured so far: it appends one row to the report for each place it finishes.
fn measured(report: &Path) -> u32 {
    std::fs::read_to_string(report).map_or(0, |text| {
        u32::try_from(text.lines().filter(|l| l.starts_with("| ")).count()).unwrap_or(u32::MAX)
    })
}

/// The count of a run's measured places against the suite's, told once for each new count.
struct Places {
    /// The report the engine appends a row to per finished place.
    file: PathBuf,
    /// The places of the suite.
    of: u32,
    /// The count told last.
    told: Option<u32>,
}

impl Places {
    /// The empty report in `out` for the built-in `suite`: `None` when the suite's places are not known or the file
    /// cannot be made, and the run then tells nothing. The engine only appends, so the file is made before the run.
    fn start(out: &Path, suite: &str) -> Option<Self> {
        let of = suite_places(suite)?;
        let file = out.join("progress.md");
        std::fs::create_dir_all(out)
            .and_then(|()| std::fs::write(&file, ""))
            .ok()?;
        Some(Self {
            file,
            of,
            told: None,
        })
    }

    /// Tells `progress` the places measured, out of the suite's, when the count changed since it last told.
    fn tell(&mut self, progress: &mut dyn FnMut(u32, u32)) {
        let done = measured(&self.file).min(self.of);
        if self.told != Some(done) {
            self.told = Some(done);
            progress(done, self.of);
        }
    }
}

/// [`bench_built_in`] that tells `progress` how many of the suite's places are measured, out of how many, as the engine
/// finishes each one (A62): first with none done, then after every place. A suite whose places are not known tells
/// nothing, and the bar stays the moving one.
///
/// # Errors
/// As [`bench_built_in`].
pub fn bench_built_in_observed(
    ctx: &Context,
    instance: Option<&Path>,
    profile: Option<&str>,
    suite: &str,
    stop: &(dyn Fn() -> bool + Sync),
    progress: &mut dyn FnMut(u32, u32),
) -> Result<BenchEnd, String> {
    bench_built_in_live(
        ctx,
        instance,
        profile,
        suite,
        None,
        None,
        stop,
        progress,
        &mut |_| {},
    )
}

/// [`bench_built_in_observed`] in the game window `window` (`None`: the person's setting) that also tells `live` the place
/// the game is at and its frame rate, about once a second, whenever either changes. `settings` are the game settings
/// the benchmark runs with in its own copy of the game configuration (`None`: the ones the Profile's game files hold).
///
/// # Errors
/// As [`bench_built_in`].
#[allow(clippy::too_many_arguments)]
pub fn bench_built_in_live(
    ctx: &Context,
    instance: Option<&Path>,
    profile: Option<&str>,
    suite: &str,
    window: Option<BenchWindow>,
    settings: Option<&raul_core::game_settings::Values>,
    stop: &(dyn Fn() -> bool + Sync),
    progress: &mut dyn FnMut(u32, u32),
    live: &mut dyn FnMut(&BenchLive),
) -> Result<BenchEnd, String> {
    let flags = Flags {
        instance: instance.map(Path::to_path_buf),
        profile: profile.map(str::to_owned),
        suite: Some(suite.to_owned()),
        window,
        settings: settings.cloned(),
        ..Flags::default()
    };
    let s = setup(ctx, "bench", &flags)?;
    let start = profile_start(&s)?;
    let Some(lock) = start.lock.clone() else {
        return Err("a bench needs the game lock file (a data folder for raul)".into());
    };
    let halt = Arc::new(Halt::default());
    let mut launcher = SceneLauncher::new(&start);
    launcher.halt = Some(Arc::clone(&halt));
    let mut request = tool::BenchRequest::new(lib_start(&start), lock);
    request.soak = soak_request(&start);
    request.soak.realtime = true;
    request.soak.exclusive = true;
    request.soak.passes = Some(5);
    request.suite = Some(suite.to_owned());
    // The game's window, and the file the engine keeps its place and frame rate in.
    let live_file = request.soak.start.out.join("live.txt");
    request
        .soak
        .start
        .env
        .extend(bench_env(start.window, Some(&live_file)));
    let mut told_live: Option<BenchLive> = None;
    // The engine appends a row to this report as it finishes a place; the rows are the progress.
    let mut places = Places::start(&request.soak.start.out, suite);
    request.soak.progress = places.as_ref().map(|p| p.file.clone());
    let mut tell = |progress: &mut dyn FnMut(u32, u32)| {
        if let Some(places) = places.as_mut() {
            places.tell(progress);
        }
    };
    tell(progress);
    let say = |_: &str| {};
    let ended = std::thread::scope(|scope| {
        let worker = scope.spawn(|| tool::bench(&request, &launcher, &say));
        let mut asked = false;
        loop {
            let finished = worker.is_finished();
            if !asked && stop() {
                asked = true;
                halt.stopped.store(true, Ordering::SeqCst);
                super::stability::end_start(halt.pid.load(Ordering::SeqCst));
            }
            tell(progress);
            if let Some(now) = read_live(&live_file)
                && told_live
                    .as_ref()
                    .is_none_or(|t| t.place != now.place || (t.fps - now.fps).abs() >= 0.5)
            {
                live(&now);
                told_live = Some(now);
            }
            if finished {
                break;
            }
            std::thread::sleep(TICK);
        }
        worker.join()
    });
    if halt.stopped.load(Ordering::SeqCst) {
        return Ok(BenchEnd::Stopped);
    }
    let Ok(result) = ended else {
        return Err("the benchmark stopped unexpectedly".to_owned());
    };
    let result = result?;
    summary_of(&result.summary).map(BenchEnd::Done)
}

/// The summary a run wrote, with the routes the engine wrote beside it (`routes.json`). The routes only draw a map, so a
/// run without them, or with a file that cannot be read, keeps its numbers and has no map.
fn summary_of(file: &PathBuf) -> Result<BenchSummary, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut summary = parse_summary(&text)?;
    summary.routes = std::fs::read_to_string(file.with_file_name("routes.json"))
        .ok()
        .and_then(|t| parse_routes(&t).ok())
        .unwrap_or_default();
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A summary in the engine's shape, with only the fields the reader uses and made-up numbers.
    const SUMMARY: &str = r#"{"schema_version":1,"name":"quick-20260101T000000","scenario":"quick",
        "metrics":{"frame_time_play":{"fps":74.0,"avg_ms":13.5,"p50_ms":12.0,"p99_ms":23.0,"low1_fps":47.0,"low01_fps":40.0,"max_ms":30.0},
        "phases":[{"name":"a.measured","fps":68.0},{"name":"b.measured","fps":71.5},{"fps":1.0}]}}"#;

    #[test]
    fn the_numbers_of_a_summary_are_read_with_the_fps_of_each_place() {
        let s = parse_summary(SUMMARY).unwrap();
        assert_eq!(s.name, "quick-20260101T000000");
        assert_eq!(
            (s.avg_fps, s.low1_fps, s.frame_ms, s.p99_ms),
            (74.0, 47.0, 13.5, 23.0)
        );
        assert_eq!(
            s.places,
            [
                BenchPlace {
                    place: "a".into(),
                    fps: 68.0,
                    capped: None
                },
                BenchPlace {
                    place: "b".into(),
                    fps: 71.5,
                    capped: None
                },
            ]
        );
    }

    #[test]
    fn a_summary_without_a_frame_time_or_that_is_not_json_is_refused() {
        assert!(
            parse_summary("nope")
                .unwrap_err()
                .contains("not a bench summary")
        );
        assert!(parse_summary("{}").unwrap_err().contains("frame_time_play"));
        let no_fps = r#"{"metrics":{"frame_time_play":{"avg_ms":1.0}}}"#;
        assert!(parse_summary(no_fps).unwrap_err().contains("no fps"));
        let bare = r#"{"metrics":{"frame_time_play":{"fps":1.0,"avg_ms":1.0,"p99_ms":2.0,"low1_fps":1.0}}}"#;
        let s = parse_summary(bare).unwrap();
        assert_eq!((s.name.as_str(), s.places.len()), ("", 0));
    }

    /// A routes file in the engine's shape: one place walked, one without a path; made-up points.
    const ROUTES: &str = r#"{"schema":"nv-rs-scene-routes/1","routes":[
{"place":"a","world":"W","baked":true,"plugin_hash":"h","length":20.0,"points":[[0.0,0.0,5.0],[10.0,0.0,5.0],[10.0,10.0,5.0]]},
{"place":"b","no_path":"the game's pathing found no path"}
]}"#;

    #[test]
    fn the_routes_beside_the_summary_are_read_with_their_points_from_above() {
        let dir = nvdata_testkit::TempDir::new("bench-routes");
        let file = dir.path().join("summary.json");
        std::fs::write(&file, SUMMARY).unwrap();
        // No routes file: the numbers alone.
        assert_eq!(summary_of(&file).unwrap().routes, Vec::new());
        std::fs::write(dir.path().join("routes.json"), ROUTES).unwrap();
        let s = summary_of(&file).unwrap();
        assert_eq!(
            s.routes,
            [
                BenchRoute {
                    place: "a".into(),
                    points: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
                    no_path: None,
                },
                BenchRoute {
                    place: "b".into(),
                    points: Vec::new(),
                    no_path: Some("the game's pathing found no path".into()),
                },
            ]
        );
        // A routes file that cannot be read leaves the numbers as they are.
        std::fs::write(dir.path().join("routes.json"), "nope").unwrap();
        let s = summary_of(&file).unwrap();
        assert_eq!(s.routes, Vec::new());
        assert_eq!(s.avg_fps, 74.0);
    }

    #[test]
    fn a_long_route_keeps_its_ends_and_at_most_the_points_a_map_needs() {
        let points: Vec<String> = (0..1000).map(|i| format!("[{i}.0,0.0,0.0]")).collect();
        let text = format!(
            r#"{{"schema":"nv-rs-scene-routes/1","routes":[{{"place":"a","points":[{}]}}]}}"#,
            points.join(",")
        );
        let r = &parse_routes(&text).unwrap()[0];
        assert_eq!(r.points.len(), ROUTE_POINTS);
        assert_eq!(r.points[0], [0.0, 0.0]);
        assert_eq!(r.points[ROUTE_POINTS - 1], [999.0, 0.0]);
        assert!(r.points.windows(2).all(|w| w[0][0] < w[1][0]));
        assert!(parse_routes("{}").unwrap_err().contains("schema"));
        assert!(parse_routes("[").unwrap_err().contains("not a routes file"));
        let no_rows = r#"{"schema":"nv-rs-scene-routes/1"}"#;
        assert!(parse_routes(no_rows).unwrap_err().contains("no routes"));
    }

    #[test]
    fn the_summary_command_prints_one_json_document_or_refuses_a_missing_file() {
        let dir = nvdata_testkit::TempDir::new("bench-summary");
        let file = dir.path().join("summary.json");
        std::fs::write(&file, SUMMARY).unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(print_summary(&file, &mut out, &mut err), crate::OK);
        let doc: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(doc["avg_fps"], 74.0);
        assert_eq!(doc["places"][1]["place"], "b");
        assert_eq!(summary_of(&file).unwrap().low1_fps, 47.0);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let missing = dir.path().join("none.json");
        assert_eq!(print_summary(&missing, &mut out, &mut err), crate::REFUSED);
        assert!(String::from_utf8(err).unwrap().contains("none.json"));
    }

    #[test]
    fn the_quick_suite_has_places_to_count_and_an_unknown_suite_has_none() {
        assert!(suite_places("quick").is_some_and(|n| n > 0));
        assert_eq!(suite_places("no-such-suite"), None);
    }

    #[test]
    fn the_places_measured_are_the_rows_the_engine_appended() {
        let dir = nvdata_testkit::TempDir::new("bench-progress");
        let report = dir.path().join("progress.md");
        assert_eq!(measured(&report), 0, "no report yet is none measured");
        std::fs::write(&report, "").unwrap();
        assert_eq!(measured(&report), 0);
        std::fs::write(
            &report,
            "| a | ok: a frames 10 |\n| b | ok: b frames 10 |\n",
        )
        .unwrap();
        assert_eq!(measured(&report), 2);
    }

    /// The run makes the empty report before the engine starts, tells none measured first, then each new count once,
    /// never more than the suite has (A62).
    #[test]
    fn the_places_are_told_once_for_each_new_count_and_never_past_the_suite() {
        let dir = nvdata_testkit::TempDir::new("bench-places");
        let out = dir.path().join("run");
        assert!(
            Places::start(&out, "no-such-suite").is_none(),
            "a suite whose places are not known tells nothing"
        );
        let mut places = Places::start(&out, "quick").expect("the quick suite's report");
        let of = suite_places("quick").unwrap();
        assert_eq!(
            std::fs::read_to_string(&places.file).unwrap(),
            "",
            "made empty before the run"
        );
        let mut heard = Vec::new();
        places.tell(&mut |done, of| heard.push((done, of)));
        places.tell(&mut |done, of| heard.push((done, of)));
        let row = "| a | ok: a frames 10 |\n";
        std::fs::write(&places.file, row).unwrap();
        places.tell(&mut |done, of| heard.push((done, of)));
        std::fs::write(&places.file, row.repeat(usize::try_from(of).unwrap() + 3)).unwrap();
        places.tell(&mut |done, of| heard.push((done, of)));
        assert_eq!(heard, vec![(0, of), (1, of), (of, of)]);
    }

    #[test]
    fn the_summary_names_the_places_the_engine_found_under_a_cap() {
        let capped = r#"{"metrics":{"frame_time_play":{"fps":74.0,"avg_ms":13.5,"p99_ms":23.0,"low1_fps":47.0},
            "phases":[{"name":"a.measured","fps":60.0,"capped":"measured 60 fps is within 2% of the 60 fps cap value"},
                      {"name":"b.measured","fps":71.5,"capped":null}]}}"#;
        let s = parse_summary(capped).unwrap();
        assert!(
            s.places[0]
                .capped
                .as_deref()
                .unwrap()
                .contains("60 fps cap")
        );
        assert_eq!(s.places[1].capped, None);
    }

    /// The window decides what the game start is told: every mode skips the menu and every movie, keeps the actors, walks
    /// the look and ignores input; every mode says every window setting, so the engine's own default (minimized) never
    /// fills one in; the live file is named when asked for.
    #[test]
    fn each_window_mode_tells_the_game_start_how_to_run() {
        let value = |env: &[(String, String)], k: &str| {
            let all: Vec<&str> = env
                .iter()
                .filter(|(key, _)| key == k)
                .map(|(_, v)| v.as_str())
                .collect();
            assert!(all.len() <= 1, "{k} is said once: {all:?}");
            all.first().map(|v| (*v).to_owned())
        };
        let window_keys = [
            "NV_D3D9_OFFSCREEN",
            "NV_WINDOW_START",
            "NV_WINDOW_UNPACED",
            "NV_BORDERLESS",
            "NV_SHOW_FPS",
            "NV_WINDOW_INPUT",
        ];
        for mode in BenchWindow::ALL {
            let env = bench_env(mode, None);
            for (k, v) in [
                ("NV_SCENE_MENU", "0"),
                ("NV_SCENE_INTRO", "0"),
                ("NV_SCENE_ACTORS", "1"),
                ("NV_SCENE_AI", "1"),
                ("NV_SCENE_LOOK", "pass"),
                ("NV_WINDOW_INPUT", "off"),
            ] {
                assert_eq!(value(&env, k).as_deref(), Some(v), "{mode:?} {k}");
            }
            for k in window_keys {
                assert!(value(&env, k).is_some(), "{mode:?} says {k}");
            }
            assert_eq!(value(&env, "NV_SCENE_LIVE"), None);
            assert_eq!(window_env(mode).len(), window_keys.len(), "{mode:?}");
        }
        let words = |mode: BenchWindow| {
            let env = bench_env(mode, None);
            window_keys.map(|k| value(&env, k).unwrap())
        };
        assert_eq!(
            words(BenchWindow::Headless),
            ["1", "normal", "0", "0", "0", "off"]
        );
        assert_eq!(
            words(BenchWindow::Minimized),
            ["", "minimized", "1", "0", "0", "off"]
        );
        assert_eq!(
            words(BenchWindow::FullScreen),
            ["", "normal", "0", "1", "1", "off"]
        );
        let min = bench_env(BenchWindow::Minimized, Some(Path::new("/run/live.txt")));
        assert_eq!(
            value(&min, "NV_SCENE_LIVE").as_deref(),
            Some("/run/live.txt")
        );
    }

    #[test]
    fn the_live_file_is_a_place_and_a_rate_and_nothing_else_counts() {
        let dir = nvdata_testkit::TempDir::new("bench-live");
        let file = dir.path().join("live.txt");
        assert_eq!(read_live(&file), None, "no file yet");
        std::fs::write(&file, "novac\t71.4\n").unwrap();
        assert_eq!(
            read_live(&file),
            Some(BenchLive {
                place: "novac".into(),
                fps: 71.4
            })
        );
        for bad in ["", "novac", "novac\tfast\n", "\t5\n"] {
            std::fs::write(&file, bad).unwrap();
            assert_eq!(read_live(&file), None, "{bad:?}");
        }
    }

    #[test]
    fn a_benchmark_over_a_profile_that_is_not_there_is_refused_before_any_start() {
        let ctx = Context::new();
        let r = bench_built_in(&ctx, None, Some("nope"), "quick", &|| false);
        assert!(r.is_err());
    }
}
