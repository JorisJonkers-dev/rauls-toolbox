// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The toolkit-free state of the LOD page: the plan (`raul lod plan`), the blocks it covers with their status and
//! progress, Generate (`raul lod generate`), Stop, and the output folder.
//!
//! A block is one world of the request: the request names its worlds, or none for every world with terrain. While
//! Generate runs every block is building and the job's progress is shown; once it ends, each block shows what the
//! run did. The output is kept as one Mod of the Profile, which the result names.

use super::settings::Command;
use crate::events::{Event, LineError, Status, parse_line};
use serde::Deserialize;

/// `raul lod plan --instance <dir>`: the request a run would send to lodwright; nothing is run.
pub fn plan_command(instance: &str) -> Command {
    Command::read("lod-plan", 2, &["lod", "plan", "--instance", instance])
}

/// `raul lod generate --instance <dir>`: runs lodwright and keeps its output as one Mod.
pub fn generate_command(instance: &str) -> Command {
    Command::write(
        "lod-generate",
        2,
        &["lod", "generate", "--instance", instance],
    )
}

/// What a run reads and writes, from the request `raul lod plan --json` prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// How many active plugins it reads.
    pub plugins: usize,
    /// The worlds it covers; empty for every world with terrain.
    pub worlds: Vec<String>,
    /// The Staging tree's `Data` folder it reads.
    pub data_folder: String,
    /// Where lodwright writes before the output becomes the Mod.
    pub output_dir: String,
    /// Terrain LOD.
    pub terrain: bool,
    /// Object LOD.
    pub objects: bool,
    /// Tree LOD.
    pub trees: bool,
}

#[derive(Deserialize)]
struct Switch {
    enabled: bool,
}

#[derive(Deserialize)]
struct RequestDoc {
    contract: String,
    schema_version: u32,
    data_folder: String,
    plugins: Vec<String>,
    worlds: Vec<String>,
    output_dir: String,
    terrain: Switch,
    objects: Switch,
    trees: Switch,
}

/// Reads the `lodwright-request` v1 document `raul lod plan --json` prints.
///
/// # Errors
/// The output is not such a document, in words.
pub fn parse_plan(stdout: &str) -> Result<Plan, String> {
    let doc: RequestDoc =
        serde_json::from_str(stdout.trim()).map_err(|e| format!("not a lodwright request: {e}"))?;
    if doc.contract != "lodwright-request" || doc.schema_version != 1 {
        return Err(format!(
            "{} version {} is not a lodwright-request version 1",
            doc.contract, doc.schema_version
        ));
    }
    Ok(Plan {
        plugins: doc.plugins.len(),
        worlds: doc.worlds,
        data_folder: doc.data_folder,
        output_dir: doc.output_dir,
        terrain: doc.terrain.enabled,
        objects: doc.objects.enabled,
        trees: doc.trees.enabled,
    })
}

/// What lodwright wrote for one world and kind.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Written {
    /// The world.
    pub world: String,
    /// What it is, such as `terrain_mesh`.
    pub kind: String,
    /// Files.
    pub files: u64,
    /// Bytes.
    pub bytes: u64,
}

#[derive(Deserialize)]
struct LodwrightDoc {
    #[serde(default)]
    written: Vec<Written>,
}

#[derive(Deserialize)]
struct ErrorDoc {
    code: String,
    message: String,
}

#[derive(Deserialize)]
struct ResultDoc {
    contract: String,
    schema_version: u32,
    status: Status,
    up_to_date: bool,
    dry_run: bool,
    #[serde(rename = "mod")]
    mod_name: Option<String>,
    files: Option<u64>,
    worlds: Vec<String>,
    lodwright: Option<serde_json::Value>,
    error: Option<ErrorDoc>,
}

/// How a `raul lod generate` run ended (Contract `raul-lod-result` v1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// How it ended.
    pub status: Status,
    /// lodwright found its output current and nothing changed.
    pub up_to_date: bool,
    /// Nothing was run or written.
    pub dry_run: bool,
    /// The Mod, when the run got that far.
    pub mod_name: Option<String>,
    /// Files in the Mod.
    pub files: Option<u64>,
    /// The worlds the request named; empty for every world with terrain.
    pub worlds: Vec<String>,
    /// What lodwright wrote.
    pub written: Vec<Written>,
    /// The stable error code and the words for people, unless the status is `success`.
    pub error: Option<(String, String)>,
}

/// Reads the `raul-lod-result` from the `raul-events` stream `raul lod generate --json` printed. As for TTW, the
/// stream must end with `finished` and its status must be the result's; anything else is not a result.
///
/// # Errors
/// No result, a newer stream or result, a result that does not read, or a stream that ended otherwise; in words.
pub fn read_result(stdout: &str) -> Result<Outcome, String> {
    let (mut document, mut finished) = (None, None);
    for line in stdout.lines().filter(|l| !l.trim().is_empty()) {
        match parse_line(line) {
            Ok(parsed) => match parsed.event {
                Event::Result { result } => document = Some(result),
                Event::Finished { status, .. } => finished = Some(status),
                _ => {}
            },
            Err(LineError::Newer(v)) => {
                return Err(format!(
                    "`raul lod generate` speaks raul-events version {v}; this build reads version 1"
                ));
            }
            Err(_) => {}
        }
    }
    let document = document.ok_or("`raul lod generate` printed no result")?;
    let doc: ResultDoc = serde_json::from_value(document)
        .map_err(|e| format!("the result of `raul lod generate` could not be read: {e}"))?;
    if doc.contract != "raul-lod-result" || doc.schema_version != 1 {
        return Err(format!(
            "{} version {} is not a raul-lod-result version 1",
            doc.contract, doc.schema_version
        ));
    }
    match finished {
        Some(status) if status == doc.status => {}
        Some(status) => {
            return Err(format!(
                "`raul lod generate` ended as {status:?} but its result says {:?}",
                doc.status
            ));
        }
        None => {
            return Err("`raul lod generate` stopped before it said how it ended".to_owned());
        }
    }
    let written = doc
        .lodwright
        .and_then(|v| serde_json::from_value::<LodwrightDoc>(v).ok())
        .map_or_else(Vec::new, |l| l.written);
    Ok(Outcome {
        status: doc.status,
        up_to_date: doc.up_to_date,
        dry_run: doc.dry_run,
        mod_name: doc.mod_name,
        files: doc.files,
        worlds: doc.worlds,
        written,
        error: doc.error.map(|e| (e.code, e.message)),
    })
}

/// How up to date the built LOD is, as every page that shows its status tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// It matches the mods and the load order.
    Current,
    /// Something changed that may show in it.
    MayBeStale,
    /// The mods or the settings changed since it was built.
    Stale,
}

impl Freshness {
    /// Whether a rebuild is called for.
    #[must_use]
    pub fn needs_rebuild(self) -> bool {
        self != Freshness::Current
    }
}

/// Where the page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// No Instance is known yet.
    #[default]
    NoInstance,
    /// The plan is being read.
    Planning,
    /// The plan is shown.
    Planned,
    /// Generate runs.
    Generating,
    /// Stop was asked; the run is ending.
    Stopping,
}

/// The status of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockStatus {
    /// Not generated while the window is open; whether earlier output is current is not known.
    NotGenerated,
    /// Being generated.
    Building,
    /// Generated by the last run.
    Built,
    /// lodwright found the output current; nothing was written.
    UpToDate,
    /// The last run did not finish; the Instance is as it was.
    Failed,
}

/// One block: a world of the request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The world, or `None` for every world with terrain.
    pub world: Option<String>,
    /// Its status.
    pub status: BlockStatus,
    /// Files the last run wrote for it.
    pub files: u64,
    /// Bytes the last run wrote for it.
    pub bytes: u64,
}

/// Why the last step did not work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The catalogue id of the error the page shows.
    pub id: &'static str,
    /// The cause, in the command's words.
    pub cause: String,
    /// The command that reproduces it.
    pub command: Option<String>,
}

/// Progress of a running Generate.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Progress {
    /// The phase, such as `terrain`.
    pub phase: String,
    /// Units done.
    pub done: u64,
    /// Units in all, once known.
    pub total: Option<u64>,
    /// The minutes the run still needs, as lodwright estimates them; `None` until the run has gone on long enough.
    pub minutes_left: Option<u64>,
}

/// The stages a build is shown in (the design's "step 2 of 5"): lodwright's six phases and the Mod the Toolbox adds
/// last, grouped as the demo names them.
pub const STAGES: usize = 5;

/// The stage a phase of a run belongs to, counted from 0: reading the plugins, terrain, objects, trees, packing.
/// Packing holds lodwright's `pack` and `manifest` and the Toolbox's own `add_mod`, which all come after the trees.
/// A phase this build does not know belongs to no stage, so the page names no step for it.
pub fn stage_of(phase: &str) -> Option<usize> {
    match phase {
        "read_plugins" => Some(0),
        "terrain" => Some(1),
        "objects" => Some(2),
        "trees" => Some(3),
        "pack" | "manifest" | "add_mod" => Some(4),
        _ => None,
    }
}

/// A time left in plain words: `about 12 min left`, `about 1 h 5 min left`, `less than a minute left`.
pub fn minutes_left_words(minutes: u64) -> String {
    match minutes {
        0 => "less than a minute left".to_owned(),
        1..60 => format!("about {minutes} min left"),
        _ => format!("about {} h {} min left", minutes / 60, minutes % 60),
    }
}

/// A size in plain words: `about 1.9 GB`, `about 340 MB`.
pub fn size_words(bytes: u64) -> String {
    const MB: u64 = 1_000_000;
    const GB: u64 = 1_000_000_000;
    if bytes >= GB {
        // One decimal, rounded to the nearest tenth of a GB.
        let tenths = (bytes + GB / 20) / (GB / 10);
        format!("about {}.{} GB", tenths / 10, tenths % 10)
    } else {
        format!("about {} MB", bytes.div_ceil(MB).max(1))
    }
}

/// Where an estimate's figures come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    /// Built-in factors over lodwright's plan: no build of this Profile has been recorded on this machine yet.
    #[default]
    FirstEstimate,
    /// Scaled from the builds recorded on this machine (`runs` of them).
    Measured,
}

/// The seconds one step of a build is expected to take, as the recorded builds measured it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct StepSeconds {
    /// The step, as a phase names it: `read_plugins`, `terrain`, `objects`, `trees`, `pack`, `manifest`, `add_mod`.
    pub step: String,
    /// Seconds.
    pub seconds: u64,
}

/// What a run is expected to write and take (`raul lod estimate --json`): scaled from the builds recorded on this
/// machine, or a first estimate when there are none. The progress card reads its time left from the same figures.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Estimate {
    /// Bytes the run writes.
    pub output_bytes: u64,
    /// Seconds with `threads` workers.
    pub expected_seconds: u64,
    /// The workers the time assumes.
    pub threads: u32,
    /// Where the figures come from.
    #[serde(default)]
    pub basis: Basis,
    /// How many recorded builds the figures were read from; 0 for a first estimate.
    #[serde(default)]
    pub runs: u32,
    /// The expected seconds of each step in the order they run; empty for a first estimate.
    #[serde(default)]
    pub steps: Vec<StepSeconds>,
}

impl Estimate {
    /// The size and time in words: `about 1.9 GB · about 15 min`, and `· first estimate` when no recorded build is
    /// behind it.
    pub fn words(&self) -> String {
        let mut words = format!(
            "{} · about {} min",
            size_words(self.output_bytes),
            self.expected_seconds.div_ceil(60).max(1)
        );
        if self.basis == Basis::FirstEstimate {
            words.push_str(" · first estimate");
        }
        words
    }

    /// Whether the figures are a first estimate, made without any recorded build.
    pub fn is_first_estimate(&self) -> bool {
        self.basis == Basis::FirstEstimate
    }

    /// The seconds the run still needs once `phase` has begun, counting the whole of that phase: the sum of the steps
    /// from it on. `None` for a first estimate, which knows no steps, and for a phase it has no step of.
    pub fn seconds_from(&self, phase: &str) -> Option<u64> {
        let at = self.steps.iter().position(|s| s.step == phase)?;
        Some(self.steps[at..].iter().map(|s| s.seconds).sum())
    }
}

/// Reads what `raul lod estimate --json` printed.
///
/// # Errors
/// The output is not an estimate, in words.
pub fn parse_estimate(stdout: &str) -> Result<Estimate, String> {
    serde_json::from_str(stdout.trim()).map_err(|e| format!("not a LOD estimate: {e}"))
}

/// `raul lod estimate --instance <dir>`: the size and time lodwright's plan expects; nothing is run or written.
pub fn estimate_command(instance: &str) -> Command {
    Command::read(
        "lod-estimate",
        2,
        &["lod", "estimate", "--instance", instance],
    )
}

/// `raul lod masters --instance <dir>`: the plugins a run leaves out because a master they need is not there.
pub fn masters_command(instance: &str) -> Command {
    Command::read(
        "lod-masters",
        2,
        &["lod", "masters", "--instance", instance],
    )
}

/// How many plugins need masters that are not installed, in words, for the pages that say so before a build.
pub fn masters_words(n: usize) -> String {
    match n {
        1 => "1 plugin needs a master that isn't installed".to_owned(),
        n => format!("{n} plugins need masters that aren't installed"),
    }
}

impl Progress {
    /// The share done, 0 to 100, once the total is known.
    pub fn percent(&self) -> Option<u8> {
        let total = self.total.filter(|t| *t > 0)?;
        u8::try_from(self.done.min(total) * 100 / total).ok()
    }
}

/// A time taken in plain words: `42 s`, `3 min 5 s`, `1 h 2 min`.
pub fn elapsed_words(seconds: u64) -> String {
    match seconds {
        0..60 => format!("{seconds} s"),
        60..3600 => format!("{} min {} s", seconds / 60, seconds % 60),
        _ => format!("{} h {} min", seconds / 3600, seconds % 3600 / 60),
    }
}

/// The state of the LOD page.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct State {
    /// Where it is.
    pub phase: Phase,
    /// The Instance the plan was read for.
    pub instance: Option<String>,
    /// The plan, once read.
    pub plan: Option<Plan>,
    /// How the last Generate ended.
    pub outcome: Option<Outcome>,
    /// The progress of the running Generate.
    pub progress: Progress,
    /// The last problem, shown until the next step starts.
    pub problem: Option<Problem>,
}

impl State {
    /// The plan is read (again).
    pub fn planning(&mut self) {
        self.phase = Phase::Planning;
        self.problem = None;
    }

    /// The plan arrived.
    pub fn planned(&mut self, plan: Plan) {
        self.plan = Some(plan);
        self.phase = Phase::Planned;
    }

    /// Generate started.
    pub fn generating(&mut self) {
        self.phase = Phase::Generating;
        self.problem = None;
        self.progress = Progress::default();
    }

    /// Stop was asked.
    pub fn stopping(&mut self) {
        if self.phase == Phase::Generating {
            self.phase = Phase::Stopping;
        }
    }

    /// Generate ended with `outcome`; a problem from while it ran (a Stop that did not work) is over.
    pub fn generated(&mut self, outcome: Outcome) {
        self.outcome = Some(outcome);
        self.phase = Phase::Planned;
        self.problem = None;
    }

    /// The mod list holds no generated LOD Mod (the person deleted it): what the last run of this session built is
    /// not there any more, so the blocks go back to "not generated" and the result line goes away. Not while a run
    /// is on its way.
    pub fn mod_gone(&mut self) {
        if self.phase == Phase::Planned
            && self
                .outcome
                .as_ref()
                .is_some_and(|o| o.status == Status::Success && !o.dry_run)
        {
            self.outcome = None;
        }
    }

    /// The step that ran failed: back to the plan, with the problem shown.
    pub fn failed(&mut self, problem: Problem) {
        self.phase = Phase::Planned;
        self.problem = Some(problem);
    }

    /// Whether a command of this page runs.
    pub fn busy(&self) -> bool {
        matches!(
            self.phase,
            Phase::Planning | Phase::Generating | Phase::Stopping
        )
    }

    /// The blocks: one per world of the plan, or one for every world with terrain, with what the last run did.
    pub fn blocks(&self) -> Vec<Block> {
        let mut worlds: Vec<Option<String>> = match &self.plan {
            Some(p) if !p.worlds.is_empty() => p.worlds.iter().cloned().map(Some).collect(),
            Some(_) => vec![None],
            None => Vec::new(),
        };
        // A run names the worlds it covered: they replace the open row.
        if let Some(o) = &self.outcome {
            let named: Vec<&String> = o
                .worlds
                .iter()
                .chain(o.written.iter().map(|w| &w.world))
                .collect();
            if matches!(worlds.as_slice(), [None]) && !named.is_empty() {
                worlds.clear();
            }
            for w in named {
                if !worlds.iter().any(|x| x.as_ref() == Some(w)) {
                    worlds.push(Some(w.clone()));
                }
            }
        }
        let status = if matches!(self.phase, Phase::Generating | Phase::Stopping) {
            BlockStatus::Building
        } else {
            match &self.outcome {
                None => BlockStatus::NotGenerated,
                // A stopped run leaves the Instance as it was: nothing is known to be wrong.
                Some(o) if o.dry_run || o.status == Status::Cancelled => BlockStatus::NotGenerated,
                Some(o) if o.status != Status::Success => BlockStatus::Failed,
                Some(o) if o.up_to_date => BlockStatus::UpToDate,
                Some(_) => BlockStatus::Built,
            }
        };
        worlds
            .into_iter()
            .map(|world| {
                let (files, bytes) = self.outcome.as_ref().map_or((0, 0), |o| {
                    o.written
                        .iter()
                        .filter(|w| Some(&w.world) == world.as_ref())
                        .fold((0, 0), |(f, b), w| (f + w.files, b + w.bytes))
                });
                Block {
                    world,
                    status,
                    files,
                    bytes,
                }
            })
            .collect()
    }

    /// How many blocks are not known to be current.
    pub fn not_current(&self) -> usize {
        self.blocks()
            .iter()
            .filter(|b| !matches!(b.status, BlockStatus::Built | BlockStatus::UpToDate))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../raul-drivers/contracts/fixtures/raul-events")
            .join(name);
        std::fs::read_to_string(path).unwrap()
    }

    fn plan(worlds: &[&str]) -> Plan {
        Plan {
            plugins: 3,
            worlds: worlds.iter().map(|w| (*w).to_owned()).collect(),
            data_folder: "/i/.raul/staging/Default/Data".into(),
            output_dir: "/i/.raul/lod/out".into(),
            terrain: true,
            objects: true,
            trees: false,
        }
    }

    #[test]
    fn the_published_request_reads_as_a_plan() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../raul-drivers/contracts/fixtures/lodwright-request/profile-settings.json");
        let p = parse_plan(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(p.plugins, 1);
        assert_eq!(p.worlds, ["SyntheticWorld"]);
        assert!(p.terrain && p.objects && !p.trees);
        assert!(parse_plan("{}").is_err());
        let other = r#"{"contract":"other","schema_version":1,"data_folder":"","plugins":[],"worlds":[],"output_dir":"","terrain":{"enabled":true},"objects":{"enabled":true},"trees":{"enabled":true}}"#;
        assert!(parse_plan(other).is_err());
    }

    #[test]
    fn the_published_streams_read_as_results() {
        let ok = read_result(&fixture("lod-success.ndjson")).unwrap();
        assert_eq!(ok.status, Status::Success);
        assert!(!ok.up_to_date);
        assert_eq!(ok.mod_name.as_deref(), Some("Generated LOD (Default)"));
        assert_eq!(ok.written[0].files, 12);
        let same = read_result(&fixture("lod-up-to-date.ndjson")).unwrap();
        assert!(same.up_to_date && same.written.is_empty());
    }

    #[test]
    fn a_stream_cut_short_or_at_odds_with_itself_is_not_a_result() {
        let full = fixture("lod-success.ndjson");
        let cut: String = full
            .lines()
            .filter(|l| !l.contains("\"finished\""))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(read_result(&cut).unwrap_err().contains("before it said"));
        let odd = full.replace(
            "\"event\": \"finished\", \"status\": \"success\"",
            "\"event\": \"finished\", \"status\": \"failed\"",
        );
        assert_ne!(odd, full);
        assert!(read_result(&odd).unwrap_err().contains("ended as"));
        let newer = full.replacen("\"schema_version\": 1", "\"schema_version\": 2", 1);
        assert!(read_result(&newer).unwrap_err().contains("version 2"));
        assert!(read_result("").is_err());
    }

    #[test]
    fn the_six_phases_of_lodwright_and_the_added_mod_fall_into_five_stages() {
        let stages: Vec<Option<usize>> = [
            "read_plugins",
            "terrain",
            "objects",
            "trees",
            "pack",
            "manifest",
            "add_mod",
        ]
        .iter()
        .map(|p| stage_of(p))
        .collect();
        assert_eq!(
            stages,
            [
                Some(0),
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(4),
                Some(4)
            ]
        );
        assert!(stages.iter().flatten().all(|s| *s < STAGES));
        assert_eq!(
            stage_of("water"),
            None,
            "a phase from a newer lodwright has no stage"
        );
        assert_eq!(stage_of(""), None);
    }

    #[test]
    fn the_time_left_is_said_in_minutes_then_hours() {
        assert_eq!(minutes_left_words(0), "less than a minute left");
        assert_eq!(minutes_left_words(1), "about 1 min left");
        assert_eq!(minutes_left_words(59), "about 59 min left");
        assert_eq!(minutes_left_words(60), "about 1 h 0 min left");
        assert_eq!(minutes_left_words(125), "about 2 h 5 min left");
    }

    #[test]
    fn sizes_are_said_in_megabytes_below_a_gigabyte_and_tenths_of_one_above() {
        assert_eq!(size_words(0), "about 1 MB");
        assert_eq!(size_words(340_000_000), "about 340 MB");
        assert_eq!(size_words(340_000_001), "about 341 MB");
        assert_eq!(size_words(1_900_000_000), "about 1.9 GB");
        assert_eq!(size_words(1_949_999_999), "about 1.9 GB");
        assert_eq!(size_words(1_950_000_000), "about 2.0 GB");
        assert_eq!(size_words(10_000_000_000), "about 10.0 GB");
    }

    #[test]
    fn an_estimate_is_read_from_the_command_and_worded_with_its_size_and_time() {
        let text = r#"{"output_bytes":1900000000,"expected_seconds":901,"threads":8,"worlds":["A"],"covers":["terrain"]}"#;
        let e = parse_estimate(text).unwrap();
        assert_eq!((e.output_bytes, e.threads), (1_900_000_000, 8));
        assert_eq!(e.words(), "about 1.9 GB · about 16 min · first estimate");
        assert!(e.is_first_estimate());
        assert_eq!(e.seconds_from("terrain"), None);
        assert!(
            parse_estimate("nope")
                .unwrap_err()
                .contains("not a LOD estimate")
        );
        assert_eq!(estimate_command("/i").rest(), ["--instance", "/i"]);
        assert_eq!(estimate_command("/i").id, "lod-estimate");
    }

    #[test]
    fn the_masters_read_and_its_words() {
        assert_eq!(masters_command("/i").id, "lod-masters");
        assert_eq!(masters_command("/i").rest(), ["--instance", "/i"]);
        assert_eq!(
            masters_words(1),
            "1 plugin needs a master that isn't installed"
        );
        assert_eq!(
            masters_words(3),
            "3 plugins need masters that aren't installed"
        );
    }

    #[test]
    fn a_measured_estimate_drops_the_first_estimate_note_and_adds_up_the_steps_still_to_come() {
        let text = r#"{"output_bytes":9580000000,"expected_seconds":300,"threads":16,"basis":"measured","runs":2,
            "steps":[{"step":"read_plugins","seconds":10},{"step":"terrain","seconds":150},
            {"step":"pack","seconds":100},{"step":"add_mod","seconds":40}]}"#;
        let e = parse_estimate(text).unwrap();
        assert_eq!(e.words(), "about 9.6 GB · about 5 min");
        assert!(!e.is_first_estimate());
        assert_eq!(e.runs, 2);
        assert_eq!(e.seconds_from("read_plugins"), Some(300));
        assert_eq!(e.seconds_from("pack"), Some(140));
        assert_eq!(e.seconds_from("add_mod"), Some(40));
        assert_eq!(
            e.seconds_from("trees"),
            None,
            "a step the builds did not run"
        );
    }

    #[test]
    fn blocks_follow_the_plan_and_the_last_run() {
        let mut s = State::default();
        assert!(s.blocks().is_empty());
        s.planning();
        assert!(s.busy());
        s.planned(plan(&[]));
        let b = s.blocks();
        assert_eq!((b.len(), b[0].world.clone()), (1, None));
        assert_eq!(s.not_current(), 1);
        s.generating();
        assert_eq!(s.blocks()[0].status, BlockStatus::Building);
        s.problem = Some(Problem {
            id: "stop",
            cause: String::new(),
            command: None,
        });
        s.stopping();
        assert_eq!(s.phase, Phase::Stopping);
        s.generated(read_result(&fixture("lod-success.ndjson")).unwrap());
        let b = s.blocks();
        assert_eq!(b.len(), 1, "the world the run named replaces the open row");
        assert_eq!(b[0].world.as_deref(), Some("SyntheticWorld"));
        assert_eq!((b[0].status, b[0].files), (BlockStatus::Built, 12));
        assert_eq!(s.not_current(), 0);
        assert!(s.problem.is_none(), "a problem from during the run is over");
    }

    #[test]
    fn a_deleted_mod_takes_the_result_of_the_run_with_it() {
        let mut s = State::default();
        s.planned(plan(&["A"]));
        let mut o = read_result(&fixture("lod-up-to-date.ndjson")).unwrap();
        o.worlds = vec!["A".into()];
        s.generated(o);
        assert!(s.blocks().iter().all(|b| b.status == BlockStatus::UpToDate));
        s.generating();
        s.mod_gone();
        assert_eq!(s.phase, Phase::Generating, "a run on its way is left alone");
        assert!(s.outcome.is_some());
        s.generated(s.outcome.clone().unwrap());
        s.mod_gone();
        assert!(s.outcome.is_none());
        assert!(
            s.blocks()
                .iter()
                .all(|b| b.status == BlockStatus::NotGenerated)
        );
    }

    #[test]
    fn a_failed_up_to_date_or_dry_run_shows_on_every_block() {
        let mut s = State::default();
        s.planned(plan(&["A", "B"]));
        let mut o = read_result(&fixture("lod-up-to-date.ndjson")).unwrap();
        o.worlds = vec!["A".into(), "B".into()];
        s.generated(o.clone());
        assert!(s.blocks().iter().all(|b| b.status == BlockStatus::UpToDate));
        o.status = Status::Failed;
        s.generated(o.clone());
        assert!(s.blocks().iter().all(|b| b.status == BlockStatus::Failed));
        o.status = Status::Cancelled;
        s.generated(o.clone());
        assert!(
            s.blocks()
                .iter()
                .all(|b| b.status == BlockStatus::NotGenerated),
            "a stopped run is not a problem"
        );
        o.dry_run = true;
        o.status = Status::Success;
        s.generated(o);
        assert_eq!(s.not_current(), 2);
        s.failed(Problem {
            id: "x",
            cause: "y".into(),
            command: None,
        });
        assert_eq!(s.phase, Phase::Planned);
    }

    #[test]
    fn progress_is_a_share_once_the_total_is_known() {
        let mut p = Progress::default();
        assert_eq!(p.percent(), None);
        p.total = Some(4);
        p.done = 1;
        assert_eq!(p.percent(), Some(25));
        p.done = 9;
        assert_eq!(p.percent(), Some(100));
        assert_eq!(
            generate_command("/i").shown(),
            "raul lod generate --instance /i"
        );
        assert!(generate_command("/i").writes && !plan_command("/i").writes);
    }

    #[test]
    fn a_time_taken_is_said_in_plain_words() {
        assert_eq!(elapsed_words(0), "0 s");
        assert_eq!(elapsed_words(59), "59 s");
        assert_eq!(elapsed_words(60), "1 min 0 s");
        assert_eq!(elapsed_words(75), "1 min 15 s");
        assert_eq!(elapsed_words(3599), "59 min 59 s");
        assert_eq!(elapsed_words(3720), "1 h 2 min");
    }
}
