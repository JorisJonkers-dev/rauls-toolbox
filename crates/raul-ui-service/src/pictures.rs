// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! Location pictures as a typed job of the window (ADR-0016): `raul scene run` over the built-in `mojave-day` places, in
//! this process, into a folder of its own under the scene folder of the Profile, with a Cancel that ends the game start and
//! one result document. The pictures stay where the engine put them: this module lists the sets that are there and reads
//! them back, and keeps no copy.
//!
//! The scene folder is `<raul data>/scene/<profile>/<stamp>/<variant>/pictures/<place>.png`; a set is one variant of one
//! run. The run is behind [`PictureRunner`], so a test runs the job with a script and no game.

use crate::direct::DirectJob;
use raul_cli_legacy::scene::PicturesEnd;
use raul_core::context::Context;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// What the pictures job is asked: which setup, and where the run writes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PicturesRequest {
    /// The Instance; `None`: the one `raul config` names.
    pub instance: Option<PathBuf>,
    /// The Profile; `None`: the Instance's own.
    pub profile: Option<String>,
    /// The folder of this run, which does not exist yet.
    pub out: PathBuf,
}

/// How the run ended: the `result` line of the stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PicturesResult {
    /// How many pictures the run wrote.
    pub taken: u32,
    /// The folder they are in.
    pub folder: String,
}

/// The result a finished job printed, if it printed one.
pub fn parse_result(stdout: &str) -> Option<PicturesResult> {
    stdout.lines().find_map(|line| {
        let value: serde_json::Value = serde_json::from_str(line).ok()?;
        (value.get("event")?.as_str()? == "result")
            .then(|| serde_json::from_value(value.get("result")?.clone()).ok())?
    })
}

/// What takes the pictures.
pub trait PictureRunner: Send + Sync {
    /// Takes the pictures into the folder of `request`, ending early when `stop` says so.
    ///
    /// # Errors
    /// Why it could not run at all (no game, no engine, the Instance is in use, a place that would not load).
    fn take(
        &self,
        request: &PicturesRequest,
        stop: &(dyn Fn() -> bool + Sync),
    ) -> Result<PicturesEnd, String>;
}

/// The real run: the engine's tool, linked into `raul`, over the Profile of the Instance.
#[derive(Debug, Clone)]
pub struct EnginePictures {
    context: Context,
}

impl EnginePictures {
    /// The run reading `raul config` from `context`.
    pub fn new(context: Context) -> Self {
        Self { context }
    }
}

impl PictureRunner for EnginePictures {
    fn take(
        &self,
        request: &PicturesRequest,
        stop: &(dyn Fn() -> bool + Sync),
    ) -> Result<PicturesEnd, String> {
        raul_cli_legacy::scene::pictures_built_in(
            &self.context,
            request.instance.as_deref(),
            request.profile.as_deref(),
            &request.out,
            stop,
        )
    }
}

/// The job that takes the pictures with `runner`.
pub fn job(request: PicturesRequest, runner: Arc<dyn PictureRunner>) -> DirectJob {
    DirectJob::streaming(None, move |sink, cancel| {
        let stop = || cancel.is_cancelled();
        run(runner.as_ref(), &request, &stop, sink)
    })
}

/// The mark of a run that has not ended well: a file beside its folder, so the folder itself is only the engine's.
/// [`list_sets`] leaves out a run with this mark. A run that a crash cut off keeps it.
struct Unfinished {
    out: PathBuf,
    mark: PathBuf,
}

/// The mark of the run folder `out`.
fn mark_of(out: &Path) -> PathBuf {
    let mut name = out.file_name().unwrap_or_default().to_os_string();
    name.push(".unfinished");
    out.with_file_name(name)
}

impl Unfinished {
    /// Marks the run that will write to `out`, which must not be there yet.
    fn begin(out: &Path) -> Result<Self, String> {
        if out.exists() {
            return Err(format!("{}: the folder is already there", out.display()));
        }
        let mark = mark_of(out);
        out.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&mark, b""))
            .map_err(|e| format!("{}: {e}", mark.display()))?;
        Ok(Self {
            out: out.to_path_buf(),
            mark,
        })
    }

    /// Takes the mark away after a run that ended well. A stopped run's folder goes first, and a failed run's folder
    /// keeps the mark; a run that made no folder leaves no mark.
    fn end(self, ended: &Result<PicturesEnd, String>) {
        if matches!(ended, Ok(PicturesEnd::Stopped)) {
            let _ = std::fs::remove_dir_all(&self.out);
        }
        if matches!(ended, Ok(PicturesEnd::Done { .. })) || !self.out.exists() {
            let _ = std::fs::remove_file(&self.mark);
        } else if let Err(why) = ended {
            // A failed round keeps every picture it took: the run is listed, with the place that failed and why.
            if any_picture(&self.out) {
                record_failure(&self.out, why);
                let _ = std::fs::remove_file(&self.mark);
            }
        }
    }
}

/// Whether any variant of the run folder `out` has a picture.
fn any_picture(out: &Path) -> bool {
    std::fs::read_dir(out)
        .into_iter()
        .flatten()
        .flatten()
        .any(|variant| !png_places(&variant.path().join("pictures")).is_empty())
}

/// The places the pictures are taken of, in the order the engine visits them: the names in the built-in place file.
pub fn picture_places() -> Vec<String> {
    raul_cli_legacy::scene::BUILT_IN_PLACES
        .iter()
        .find(|(name, _)| *name == raul_cli_legacy::scene::PICTURE_PLACES)
        .map_or_else(Vec::new, |(_, text)| place_names(text))
}

/// The `name = "..."` of each `[[place]]` of a place file's text.
fn place_names(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("name = \""))
        .filter_map(|l| l.split('"').next())
        .map(str::to_owned)
        .collect()
}

/// The places of the run writing to `out` that have a picture so far, sorted: the pictures show how far a run has got.
pub fn taken_places(out: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(out)
        .into_iter()
        .flatten()
        .flatten()
        .flat_map(|variant| png_places(&variant.path().join("pictures")))
        .collect();
    all.sort();
    all.dedup();
    all
}

/// The names of the PNGs in `folder`, unsorted.
fn png_places(folder: &Path) -> Vec<String> {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
        .filter_map(|e| {
            e.path()
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
        })
        .collect()
}

/// The file in a run folder that says why the round failed and which place it failed at.
const FAILED_FILE: &str = "failed.json";

/// The log the engine wrote for the run `out`: the first variant folder that has a `run.log`.
pub fn run_log(out: &Path) -> Option<PathBuf> {
    let mut variants: Vec<PathBuf> = std::fs::read_dir(out)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    variants.sort();
    variants
        .into_iter()
        .map(|v| v.join("run.log"))
        .find(|log| log.is_file())
}

/// The place a failed round stopped at and what the engine said, from the last `error:` line of the run's log
/// ("error: scene: place novac was not reached within 120 s (...)").
pub fn failed_place(log_text: &str) -> Option<(String, String)> {
    let line = log_text
        .lines()
        .rev()
        .find_map(|l| l.strip_prefix("error: "))?;
    let rest = line.strip_prefix("scene: place ")?;
    let (place, why) = rest.split_once(' ')?;
    Some((place.trim_end_matches(':').to_owned(), why.to_owned()))
}

/// Writes what is known of a failed round beside its pictures, so the sets that list them can mark the place.
fn record_failure(out: &Path, why: &str) {
    let text = run_log(out)
        .and_then(|log| std::fs::read_to_string(log).ok())
        .unwrap_or_default();
    let failed: Vec<serde_json::Value> = failed_place(&text)
        .map(|(place, why)| serde_json::json!({ "place": place, "why": why }))
        .into_iter()
        .collect();
    let doc = serde_json::json!({ "reason": why, "failed": failed });
    let _ = std::fs::write(out.join(FAILED_FILE), doc.to_string());
}

/// The `raul-events` lines of the run, and its exit code and the reason when it did not end well.
fn run(
    runner: &dyn PictureRunner,
    request: &PicturesRequest,
    stop: &(dyn Fn() -> bool + Sync),
    sink: &mut dyn FnMut(&str),
) -> (u8, Option<String>) {
    let mut seq = 0u64;
    let mut say = |event: serde_json::Value| {
        seq += 1;
        let mut line = serde_json::json!({
            "schema_version": 1, "contract": "raul-events", "seq": seq, "command": "scene",
        });
        if let (Some(line), Some(event)) = (line.as_object_mut(), event.as_object()) {
            line.extend(event.clone());
        }
        sink(&line.to_string());
    };
    let finish =
        |say: &mut dyn FnMut(serde_json::Value), status: &str, exit: u8, why: Option<&str>| {
            say(serde_json::json!({
                "event": "finished", "status": status, "exit_code": exit, "code": null,
                "message": why, "resumable": false, "changed": false,
            }));
        };
    say(serde_json::json!({
        "event": "progress", "phase": "pictures", "done": 0, "of": 1, "message": "Taking pictures",
    }));
    let ended = match Unfinished::begin(&request.out) {
        Ok(unfinished) => {
            let ended = runner.take(request, stop);
            unfinished.end(&ended);
            ended
        }
        Err(why) => Err(why),
    };
    match ended {
        Err(why) => {
            finish(&mut say, "failed", 4, Some(&why));
            (4, Some(why))
        }
        Ok(PicturesEnd::Stopped) => {
            let why = "taking the pictures was stopped";
            finish(&mut say, "cancelled", 4, Some(why));
            (4, Some(why.to_owned()))
        }
        Ok(PicturesEnd::Done { folder, taken }) => {
            let result = PicturesResult {
                taken: u32::try_from(taken).unwrap_or(u32::MAX),
                folder: folder.display().to_string(),
            };
            say(serde_json::json!({ "event": "result", "result": result }));
            finish(&mut say, "success", 0, None);
            (0, None)
        }
    }
}

/// One set of pictures: the pictures of one variant of one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PictureSet {
    /// Names the set: `<run folder>/<variant>`.
    pub id: String,
    /// Unix seconds when it was taken (from the name of its run folder, else the folder's time).
    pub taken_at: u64,
    /// The variant the engine drew: `profile`, or `with-lod` and `without-lod` for a Profile with a generated LOD Mod.
    pub variant: String,
    /// The folder of its PNGs.
    pub folder: PathBuf,
    /// The places that have a picture, by name, sorted.
    pub places: Vec<String>,
    /// The places the round failed at, with the reason, when the round did not end well.
    pub failed: Vec<(String, String)>,
    /// The log the engine wrote for the run, when it kept one.
    pub log: Option<PathBuf>,
}

impl PictureSet {
    /// The PNG of `place`.
    pub fn file_of(&self, place: &str) -> PathBuf {
        self.folder.join(format!("{place}.png"))
    }
}

/// The scene folder of a Profile: where the engine's runs for it are kept.
pub fn scene_folder(data: &Path, profile: &str) -> PathBuf {
    data.join("scene").join(profile)
}

/// The folder a new run of `profile` writes to, named by `stamp` (Unix seconds) and made unique among `scene`.
pub fn new_run_folder(scene: &Path, stamp: u64) -> PathBuf {
    let base = scene.join(stamp_name(stamp));
    if !base.exists() {
        return base;
    }
    (2..1000)
        .map(|n| scene.join(format!("{}-{n}", stamp_name(stamp))))
        .find(|p| !p.exists())
        .unwrap_or(base)
}

/// "2026-11-16T094019Z": the run folder name the engine's own runs get.
fn stamp_name(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}{mi:02}{s:02}Z")
}

/// Year, month, day, hour, minute and second of Unix seconds (UTC).
fn civil(secs: u64) -> (i64, i64, i64, i64, i64, i64) {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rest = i64::try_from(secs % 86_400).unwrap_or(0);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day, rest / 3600, rest % 3600 / 60, rest % 60)
}

/// Unix seconds of a run folder name written by [`stamp_name`] (a `-2` after it for a second run in the same second).
fn stamp_secs(name: &str) -> Option<u64> {
    let stem = name.split_once('Z').map_or(name, |(a, _)| a);
    let (date, time) = stem.split_once('T')?;
    let mut parts = date.split('-').map(|n| n.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if time.len() != 6
        || !time.bytes().all(|b| b.is_ascii_digit())
        || !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
    {
        return None;
    }
    let hour: i64 = time[0..2].parse().ok()?;
    let minute: i64 = time[2..4].parse().ok()?;
    let second: i64 = time[4..6].parse().ok()?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let shifted = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * shifted + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days * 86_400 + hour * 3600 + minute * 60 + second).ok()
}

/// The places a round failed at, from the record beside its pictures.
fn failed_of(run: &Path) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(run.join(FAILED_FILE)) else {
        return Vec::new();
    };
    let doc: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    doc["failed"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            Some((
                f["place"].as_str()?.to_owned(),
                f["why"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

/// The most sets listed; the newest are kept.
pub const SETS_MAX: usize = 200;

/// The sets of pictures under `scene` (the scene folder of a Profile), oldest first. A folder that is not a run, a run
/// that has not ended well, a variant without pictures and a file that is not a PNG are left out; a missing scene folder is no sets.
pub fn list_sets(scene: &Path) -> Vec<PictureSet> {
    let Ok(runs) = std::fs::read_dir(scene) else {
        return Vec::new();
    };
    let mut sets = Vec::new();
    for run in runs
        .flatten()
        .filter(|e| e.path().is_dir() && !mark_of(&e.path()).exists())
    {
        let run_name = run.file_name().to_string_lossy().into_owned();
        let taken_at = stamp_secs(&run_name).unwrap_or_else(|| {
            run.metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs())
        });
        let Ok(variants) = std::fs::read_dir(run.path()) else {
            continue;
        };
        for variant in variants.flatten().filter(|e| e.path().is_dir()) {
            let folder = variant.path().join("pictures");
            let mut places = png_places(&folder);
            if places.is_empty() {
                continue;
            }
            places.sort();
            let variant_name = variant.file_name().to_string_lossy().into_owned();
            sets.push(PictureSet {
                id: format!("{run_name}/{variant_name}"),
                taken_at,
                variant: variant_name,
                folder,
                places,
                failed: failed_of(&run.path()),
                log: Some(variant.path().join("run.log")).filter(|l| l.is_file()),
            });
        }
    }
    sets.sort_by(|a, b| a.taken_at.cmp(&b.taken_at).then_with(|| a.id.cmp(&b.id)));
    let over = sets.len().saturating_sub(SETS_MAX);
    sets.drain(..over);
    sets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::CancelHandle;
    use crate::jobs::JobSpec;
    use crate::registry::Action;
    use raul_ui_model::job::{JobId, JobState, JobTable, Outcome};

    enum Script {
        Done(PathBuf, usize),
        Refuse(&'static str),
        WaitForStop,
    }

    impl PictureRunner for Script {
        fn take(
            &self,
            _request: &PicturesRequest,
            stop: &(dyn Fn() -> bool + Sync),
        ) -> Result<PicturesEnd, String> {
            match self {
                Script::Done(folder, taken) => Ok(PicturesEnd::Done {
                    folder: folder.clone(),
                    taken: *taken,
                }),
                Script::Refuse(why) => Err((*why).to_owned()),
                Script::WaitForStop => {
                    while !stop() {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Ok(PicturesEnd::Stopped)
                }
            }
        }
    }

    fn run_job(script: Script, cancel: &CancelHandle) -> (JobTable, crate::exec::Output) {
        let mut table = JobTable::default();
        let spec = JobSpec::new(JobId(1), Action::Scene, Vec::new());
        let dir = nvdata_testkit::TempDir::new("pictures-job");
        let request = PicturesRequest {
            out: dir.path().join("run"),
            ..PicturesRequest::default()
        };
        let out = crate::direct::run_direct(
            &spec,
            job(request, Arc::new(script)),
            &mut |e| {
                table.apply(e);
            },
            cancel,
        );
        (table, out)
    }

    #[test]
    fn a_finished_run_names_its_folder_and_how_many_pictures_it_took() {
        let (table, out) = run_job(Script::Done("/x/pictures".into(), 4), &CancelHandle::new());
        assert_eq!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Completed)
        );
        let r = parse_result(&out.stdout).unwrap();
        assert_eq!((r.taken, r.folder.as_str()), (4, "/x/pictures"));
        assert_eq!(out.code, Some(0));
        assert_eq!(parse_result("nothing"), None);
    }

    #[test]
    fn a_refused_run_fails_the_job_with_the_reason_and_a_stop_ends_it_cancelled() {
        let (table, out) = run_job(Script::Refuse("no game folder"), &CancelHandle::new());
        assert_eq!(parse_result(&out.stdout), None);
        assert!(out.stderr.contains("no game folder"), "{}", out.stderr);
        assert!(matches!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(o) if o != Outcome::Completed
        ));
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

    /// Writes one picture, keeps how many sets are listed at that moment, and ends as told.
    struct Partial {
        end: Result<PicturesEnd, String>,
        listed: std::sync::Mutex<Option<usize>>,
    }

    impl PictureRunner for Partial {
        fn take(
            &self,
            request: &PicturesRequest,
            _stop: &(dyn Fn() -> bool + Sync),
        ) -> Result<PicturesEnd, String> {
            png(&request.out.join("profile/pictures"), "goodsprings");
            let scene = request.out.parent().unwrap();
            *self.listed.lock().unwrap() = Some(list_sets(scene).len());
            self.end.clone()
        }
    }

    /// How many sets are listed during and after a run that ends with `end`, and whether its folder is still there.
    fn sets_around(end: Result<PicturesEnd, String>) -> (usize, usize, bool) {
        let dir = nvdata_testkit::TempDir::new("pictures-partial");
        let request = PicturesRequest {
            out: dir.path().join("2026-11-16T094019Z"),
            ..PicturesRequest::default()
        };
        let partial = Partial {
            end,
            listed: std::sync::Mutex::new(None),
        };
        run(&partial, &request, &|| false, &mut |_| {});
        let during = partial.listed.lock().unwrap().expect("the run started");
        (during, list_sets(dir.path()).len(), request.out.exists())
    }

    #[test]
    fn only_a_run_that_ended_well_is_a_set() {
        let done = PicturesEnd::Done {
            folder: PathBuf::new(),
            taken: 1,
        };
        assert_eq!(sets_around(Ok(done)), (0, 1, true), "a run that ended well");
        assert_eq!(
            sets_around(Ok(PicturesEnd::Stopped)),
            (0, 0, false),
            "a stopped run leaves nothing"
        );
        assert_eq!(
            sets_around(Err("a place would not load".to_owned())),
            (0, 1, true),
            "a failed run keeps the pictures it took, as a set"
        );
    }

    struct Fails;
    impl PictureRunner for Fails {
        fn take(
            &self,
            request: &PicturesRequest,
            _stop: &(dyn Fn() -> bool + Sync),
        ) -> Result<PicturesEnd, String> {
            png(&request.out.join("profile/pictures"), "goodsprings");
            std::fs::write(
                    request.out.join("profile/run.log"),
                    "hitch: 30 ms\nerror: scene: place novac was not reached within 120 s (screen Menu, top menu 0x0)\n",
                )
                .unwrap();
            Err("profile: the engine ended with status 70 after 311 s".to_owned())
        }
    }

    struct Nothing;
    impl PictureRunner for Nothing {
        fn take(
            &self,
            request: &PicturesRequest,
            _stop: &(dyn Fn() -> bool + Sync),
        ) -> Result<PicturesEnd, String> {
            std::fs::create_dir_all(request.out.join("profile")).unwrap();
            Err("no game".to_owned())
        }
    }

    #[test]
    fn the_places_of_a_run_are_the_built_in_ones_and_the_pictures_show_how_far_it_got() {
        assert_eq!(
            picture_places(),
            [
                "goodsprings",
                "novac",
                "strip-skyline-from-south",
                "hoover-dam-from-the-south"
            ]
        );
        let dir = nvdata_testkit::TempDir::new("pictures-progress");
        assert!(taken_places(&dir.path().join("none")).is_empty());
        png(&dir.path().join("profile/pictures"), "novac");
        png(&dir.path().join("profile/pictures"), "goodsprings");
        assert_eq!(taken_places(dir.path()), ["goodsprings", "novac"]);
    }

    #[test]
    fn a_failed_round_keeps_its_pictures_and_marks_the_place_it_failed_at() {
        let dir = nvdata_testkit::TempDir::new("pictures-failed-round");
        let out = dir.path().join("2026-12-08T222113Z");
        let request = PicturesRequest {
            out: out.clone(),
            ..PicturesRequest::default()
        };
        let (code, why) = run(&Fails, &request, &|| false, &mut |_| {});
        assert_eq!(code, 4);
        assert!(why.unwrap().contains("status 70"));
        let sets = list_sets(dir.path());
        assert_eq!(sets.len(), 1, "the picture that was taken is kept");
        assert_eq!(sets[0].places, ["goodsprings"]);
        assert_eq!(sets[0].failed.len(), 1);
        assert_eq!(sets[0].failed[0].0, "novac");
        assert!(
            sets[0].failed[0]
                .1
                .starts_with("was not reached within 120 s")
        );
        assert_eq!(sets[0].log, Some(out.join("profile/run.log")));
        assert_eq!(run_log(&out), sets[0].log);
        // A failed round with no picture is no set, and has no failure record.
        let none = dir.path().join("2026-12-08T230000Z");
        let request = PicturesRequest {
            out: none.clone(),
            ..PicturesRequest::default()
        };
        run(&Nothing, &request, &|| false, &mut |_| {});
        assert_eq!(list_sets(dir.path()).len(), 1);
        assert!(!none.join(FAILED_FILE).exists());
        assert_eq!(failed_place("no error here"), None);
        assert_eq!(
            failed_place("error: scene: place a: no world"),
            Some(("a".to_owned(), "no world".to_owned()))
        );
    }

    #[test]
    fn a_stopped_run_does_not_remove_a_folder_it_did_not_make() {
        let dir = nvdata_testkit::TempDir::new("pictures-not-ours");
        let out = dir.path().join("2026-11-16T094019Z");
        png(&out.join("profile/pictures"), "kept");
        let request = PicturesRequest {
            out: out.clone(),
            ..PicturesRequest::default()
        };
        let partial = Partial {
            end: Ok(PicturesEnd::Stopped),
            listed: std::sync::Mutex::new(None),
        };
        let (code, why) = run(&partial, &request, &|| false, &mut |_| {});
        assert_eq!(code, 4);
        assert!(why.unwrap().contains("already there"));
        assert!(out.join("profile/pictures/kept.png").exists());
        assert_eq!(list_sets(dir.path()).len(), 1, "it is still a set");
        assert!(partial.listed.lock().unwrap().is_none(), "nothing started");
    }

    #[test]
    fn the_engine_run_without_a_game_is_refused() {
        let dir = nvdata_testkit::TempDir::new("pictures-engine");
        let request = PicturesRequest {
            profile: Some("nope".into()),
            out: dir.path().join("run"),
            ..PicturesRequest::default()
        };
        let runner = EnginePictures::new(Context::new());
        assert!(runner.take(&request, &|| false).is_err());
    }

    #[test]
    fn a_stamp_names_a_folder_and_reads_back_as_the_same_second() {
        assert_eq!(stamp_name(1_732_752_019), "2024-11-28T000019Z");
        assert_eq!(stamp_secs("2024-11-28T000019Z"), Some(1_732_752_019));
        assert_eq!(stamp_secs("2024-11-28T000019Z-2"), Some(1_732_752_019));
        assert_eq!(stamp_secs("2024-02-29T000001Z"), Some(1_709_164_801));
        assert_eq!(stamp_secs("yesterday"), None);
        assert_eq!(stamp_secs("2024-13-28T000019Z"), None);
        assert_eq!(stamp_secs("2024-11-28T0013Z"), None);
        // Any folder can be there: six bytes that are not six digits, hours that do not exist and a year too large.
        assert_eq!(stamp_secs("2026-11-16T€€Z"), None);
        assert_eq!(stamp_secs("2026-11-16T250000Z"), None);
        assert_eq!(stamp_secs("2026-11-16T+1+1+1Z"), None);
        assert_eq!(stamp_secs("9223372036854775807-11-16T000000Z"), None);
        let dir = nvdata_testkit::TempDir::new("pictures-run-folder");
        let first = new_run_folder(dir.path(), 1_732_752_019);
        std::fs::create_dir_all(&first).unwrap();
        let second = new_run_folder(dir.path(), 1_732_752_019);
        assert_ne!(first, second);
        assert!(second.ends_with("2024-11-28T000019Z-2"));
    }

    fn png(folder: &Path, place: &str) {
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(folder.join(format!("{place}.png")), b"x").unwrap();
    }

    #[test]
    fn the_sets_are_the_variants_of_the_runs_with_pictures_oldest_first() {
        let dir = nvdata_testkit::TempDir::new("pictures-sets");
        let scene = dir.path().join("scene").join("Default");
        assert_eq!(list_sets(&scene).len(), 0, "no scene folder, no sets");
        let a = scene.join("2024-11-27T100000Z");
        let b = scene.join("2024-11-28T100000Z");
        png(&a.join("profile").join("pictures"), "novac");
        png(&a.join("profile").join("pictures"), "goodsprings");
        std::fs::write(a.join("profile").join("pictures").join("notes.txt"), "x").unwrap();
        png(&b.join("with-lod").join("pictures"), "novac");
        png(&b.join("without-lod").join("pictures"), "novac");
        std::fs::create_dir_all(b.join("empty").join("pictures")).unwrap();
        std::fs::create_dir_all(scene.join("2024-11-29T100000Z")).unwrap();
        std::fs::write(scene.join("loose.txt"), "x").unwrap();
        let sets = list_sets(&scene);
        let ids: Vec<_> = sets.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "2024-11-27T100000Z/profile",
                "2024-11-28T100000Z/with-lod",
                "2024-11-28T100000Z/without-lod"
            ]
        );
        assert_eq!(sets[0].places, ["goodsprings", "novac"]);
        assert_eq!(sets[0].variant, "profile");
        assert_eq!(sets[0].taken_at, stamp_secs("2024-11-27T100000Z").unwrap());
        assert!(sets[0].file_of("novac").ends_with("pictures/novac.png"));
    }

    #[test]
    fn a_run_folder_without_a_time_in_its_name_is_dated_by_the_folder() {
        let dir = nvdata_testkit::TempDir::new("pictures-undated");
        let scene = dir.path().join("scene").join("Default");
        png(
            &scene.join("by-hand").join("profile").join("pictures"),
            "novac",
        );
        let sets = list_sets(&scene);
        assert_eq!(sets.len(), 1);
        assert!(sets[0].taken_at > 1_600_000_000);
    }

    #[test]
    fn the_scene_folder_of_a_profile_is_under_the_data_folder() {
        assert_eq!(
            scene_folder(Path::new("/d"), "Default"),
            Path::new("/d/scene/Default")
        );
    }
}
