// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-drivers
//! What the LOD builds of a Profile really took on this machine. Every full build that finishes writes one
//! [`RunRecord`]: its settings, the time of each step, and the size of what it wrote, next to the figures lodwright's
//! plan gave for the same settings. The next estimate scales the plan's figures by what the records measured
//! ([`calibrate`]), so a machine that builds three times faster than the plan assumes sees the estimate follow it, and
//! the same settings give the time they took.
//!
//! With no record yet, the plan's figures are scaled by built-in factors ([`FALLBACK_TIME_FACTOR`],
//! [`FALLBACK_SIZE_FACTOR`]) read from a measured build, and the estimate says it is a first estimate.
//!
//! The records live in `<instance>/.raul/lod-runs/<Profile>.json`, newest last, at most [`KEEP`] of them.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::content::ContentCounts;

/// The folder of the record files, under the Instance.
pub const DIR: &str = ".raul/lod-runs";

/// The built-in time factor: what a build takes, over what lodwright's plan says. Measured on an Apple silicon Mac
/// (16 threads) with the Beautiful list at 1024 px terrain textures: the plan said 88 minutes, the build took 5 minutes
/// (five minutes, 300 s, over 5250 s). Rounded up a little, since other machines are more often slower than faster.
pub const FALLBACK_TIME_FACTOR: f64 = 0.06;

/// The built-in size factor: the bytes of the whole output, over the bytes of the terrain the plan counts. Measured on
/// the same build: the plan said 10.6 GB, the five archives hold 9.58 GB (9.58 over 10.6 is 0.90).
pub const FALLBACK_SIZE_FACTOR: f64 = 0.9;

/// The version of a record file.
const VERSION: u32 = 1;

/// How many records a file keeps.
pub const KEEP: usize = 20;

/// How many of the newest records an estimate reads: older builds say less about this machine and these settings.
pub const USE: usize = 5;

/// How an estimate was made.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    /// Built-in factors only: no build of this Profile has been recorded yet.
    #[default]
    FirstEstimate,
    /// Scaled from the builds recorded on this machine.
    Measured,
}

/// The time of one step of a build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepTime {
    /// The step: `read_plugins`, `terrain`, `objects`, `trees`, `pack`, `manifest`, or the Toolbox's `add_mod`.
    pub step: String,
    /// Wall clock seconds, the worlds added up.
    pub seconds: f64,
}

/// The terrain settings of one level a build used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelSetting {
    /// Cells per block edge.
    pub level: u32,
    /// Edge of the diffuse map in pixels.
    pub diffuse_size: u32,
    /// Edge of the normal map in pixels.
    pub normal_size: u32,
    /// Vertex cap per block.
    pub max_vertices: u32,
}

/// One finished build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunRecord {
    /// When it finished, in seconds since the Unix epoch.
    pub finished_at: u64,
    /// lodwright's digest of the request (the same settings and Load order give the same one).
    pub request_digest: String,
    /// The worlds it built.
    pub worlds: Vec<String>,
    /// The terrain settings it used; empty for lodwright's defaults.
    pub levels: Vec<LevelSetting>,
    /// The workers it had.
    pub threads: u32,
    /// What lodwright's plan said these settings would take, in seconds, before any scaling.
    pub model_seconds: u64,
    /// What lodwright's plan said these settings would write, in bytes, before any scaling.
    pub model_bytes: u64,
    /// What the build took, in seconds, from its start to the Mod being in place.
    pub seconds: f64,
    /// The time of each step.
    pub steps: Vec<StepTime>,
    /// The bytes of everything it wrote (the manifest's files).
    pub output_bytes: u64,
    /// What the build had to make LOD from: meshes, references, textures, plugins and worlds. A record made before
    /// these were counted has none, and scales an estimate by its settings alone.
    #[serde(default)]
    pub counts: Option<ContentCounts>,
}

impl RunRecord {
    /// Whether the record can scale an estimate: every figure it divides by is there.
    fn usable(&self) -> bool {
        self.model_seconds > 0
            && self.model_bytes > 0
            && self.seconds > 0.0
            && self.output_bytes > 0
    }
}

/// The record file.
#[derive(Debug, Serialize, Deserialize)]
struct File {
    schema_version: u32,
    runs: Vec<RunRecord>,
}

/// The record file of `profile`.
#[must_use]
pub fn file_of(root: &Path, profile: &str) -> PathBuf {
    root.join(DIR).join(format!("{profile}.json"))
}

/// The recorded builds of `profile`, oldest first; none when there is no file or it is not one this build reads.
#[must_use]
pub fn load(root: &Path, profile: &str) -> Vec<RunRecord> {
    std::fs::read_to_string(file_of(root, profile))
        .ok()
        .and_then(|text| serde_json::from_str::<File>(&text).ok())
        .filter(|f| f.schema_version == VERSION)
        .map_or_else(Vec::new, |f| f.runs)
}

/// Add `record` to the builds of `profile`, keeping the newest [`KEEP`].
///
/// # Errors
/// The file could not be written.
pub fn append(root: &Path, profile: &str, record: RunRecord) -> std::io::Result<()> {
    let mut runs = load(root, profile);
    runs.push(record);
    let extra = runs.len().saturating_sub(KEEP);
    runs.drain(..extra);
    let file = file_of(root, profile);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text = serde_json::to_string_pretty(&File {
        schema_version: VERSION,
        runs,
    })
    .map_err(std::io::Error::other)?;
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, &file)
}

/// What the recorded builds say a run of the current settings and content takes on this machine.
#[derive(Debug, Clone, PartialEq)]
pub struct Calibration {
    /// Seconds the run is expected to take.
    pub seconds: f64,
    /// Bytes the run is expected to write.
    pub bytes: f64,
    /// How many builds were read.
    pub runs: u32,
    /// The expected seconds of each step, in the order the steps ran; they add up to `seconds`.
    pub steps: Vec<(String, f64)>,
}

/// What lodwright's plan says for the settings now: the terrain's time and size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    /// Seconds the plan expects.
    pub seconds: u64,
    /// Bytes the plan counts.
    pub bytes: u64,
}

/// Share of a build's size that follows the plan's terrain, the atlas textures and the LOD meshes. The terrain is the
/// bulk of the output (the measured build's plan, terrain alone, was within 10 percent of the whole output).
const SIZE_WEIGHTS: [f64; 3] = [0.7, 0.2, 0.1];

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        values[mid]
    } else {
        f64::midpoint(values[mid - 1], values[mid])
    }
}

/// How much more `now` is than `then`; the same figure on both sides (also zero on both) gives exactly 1.
#[allow(clippy::cast_precision_loss)]
fn ratio(now: u64, then: u64) -> f64 {
    (now as f64 + 1.0) / (then as f64 + 1.0)
}

/// The mean of the ratios of the figures given as (now, then).
#[allow(clippy::cast_precision_loss)]
fn mean_ratio(parts: &[(u64, u64)]) -> f64 {
    parts.iter().map(|&(n, t)| ratio(n, t)).sum::<f64>() / parts.len() as f64
}

/// What one recorded build says about a run of `plan` over content `now`: seconds, bytes and seconds per step.
#[allow(clippy::cast_precision_loss)]
fn predict(
    r: &RunRecord,
    plan: Plan,
    now: Option<&ContentCounts>,
) -> (f64, f64, Vec<(String, f64)>) {
    let by_settings = || {
        let total = plan.seconds as f64 * r.seconds / r.model_seconds as f64;
        let bytes = plan.bytes as f64 * r.output_bytes as f64 / r.model_bytes as f64;
        let steps = r
            .steps
            .iter()
            .map(|s| (s.step.clone(), s.seconds / r.seconds * total))
            .collect();
        (total, bytes, steps)
    };
    let (Some(now), Some(then)) = (now, r.counts.as_ref()) else {
        return by_settings();
    };
    let size = SIZE_WEIGHTS[0] * ratio(plan.bytes, r.model_bytes)
        + SIZE_WEIGHTS[1] * ratio(now.atlas_bytes, then.atlas_bytes)
        + SIZE_WEIGHTS[2] * ratio(now.lod_mesh_bytes, then.lod_mesh_bytes);
    // Terrain follows the settings and worlds (the plan); reading follows the plugins; objects follow the references
    // and the mesh bytes; trees follow the tree references; writing the output follows its size.
    let step_ratio = |step: &str| match step {
        "terrain" => ratio(plan.seconds, r.model_seconds),
        "read_plugins" | "setup" | "assets_index" => ratio(now.plugins, then.plugins),
        "objects" => mean_ratio(&[
            (now.lod_refs, then.lod_refs),
            (now.lod_mesh_bytes, then.lod_mesh_bytes),
        ]),
        "trees" => ratio(now.tree_refs, then.tree_refs),
        "pack" | "manifest" | "add_mod" => size,
        _ => 1.0,
    };
    let recorded: f64 = r.steps.iter().map(|s| s.seconds).sum();
    if recorded <= 0.0 {
        return by_settings();
    }
    let steps: Vec<(String, f64)> = r
        .steps
        .iter()
        .map(|s| (s.step.clone(), s.seconds * step_ratio(&s.step)))
        .collect();
    // Time the steps do not account for (between them) grows with the steps.
    let grown: f64 = steps.iter().map(|(_, s)| s).sum();
    let scale = r.seconds / recorded;
    let steps = steps.into_iter().map(|(n, s)| (n, s * scale)).collect();
    (grown * scale, r.output_bytes as f64 * size, steps)
}

/// What the newest [`USE`] usable records say a run of `plan` over content `now` takes and writes: each record is
/// scaled step by step by how much the content differs from the one it was built from, and the middle of those
/// figures wins over one odd run. `None` when there is no usable record. Without counts (`now` or the record's)
/// the plan's own figures are scaled by the record's measured time and size.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn calibrate(
    records: &[RunRecord],
    plan: Plan,
    now: Option<&ContentCounts>,
) -> Option<Calibration> {
    let used: Vec<&RunRecord> = records
        .iter()
        .filter(|r| r.usable())
        .rev()
        .take(USE)
        .collect();
    if used.is_empty() {
        return None;
    }
    let predicted: Vec<_> = used.iter().map(|r| predict(r, plan, now)).collect();
    let seconds = median(predicted.iter().map(|p| p.0).collect());
    let bytes = median(predicted.iter().map(|p| p.1).collect());
    let mut order: Vec<&str> = Vec::new();
    for p in &predicted {
        for (step, _) in &p.2 {
            if !order.contains(&step.as_str()) {
                order.push(step);
            }
        }
    }
    let mut steps: Vec<(String, f64)> = order
        .into_iter()
        .map(|step| {
            let of = |p: &(f64, f64, Vec<(String, f64)>)| {
                p.2.iter()
                    .filter(|(n, _)| n == step)
                    .map(|(_, s)| s)
                    .sum::<f64>()
            };
            (step.to_owned(), median(predicted.iter().map(of).collect()))
        })
        .collect();
    let sum: f64 = steps.iter().map(|(_, s)| s).sum();
    if sum > 0.0 {
        for (_, s) in &mut steps {
            *s *= seconds / sum;
        }
    }
    Some(Calibration {
        seconds,
        bytes,
        runs: u32::try_from(used.len()).unwrap_or(u32::MAX),
        steps,
    })
}

#[cfg(test)]
#[allow(clippy::cast_precision_loss)]
pub(crate) mod tests {
    use super::*;

    /// A build that took `seconds` and wrote `bytes` where the plan said `model_seconds` and `model_bytes`.
    pub(crate) fn run(model_seconds: u64, seconds: f64, model_bytes: u64, bytes: u64) -> RunRecord {
        RunRecord {
            finished_at: 1,
            request_digest: "sha256:a".to_owned(),
            worlds: vec!["WastelandNV".to_owned()],
            levels: vec![LevelSetting {
                level: 4,
                diffuse_size: 1024,
                normal_size: 1024,
                max_vertices: 8000,
            }],
            threads: 16,
            model_seconds,
            model_bytes,
            seconds,
            steps: vec![
                StepTime {
                    step: "terrain".to_owned(),
                    seconds: seconds * 0.6,
                },
                StepTime {
                    step: "pack".to_owned(),
                    seconds: seconds * 0.3,
                },
                StepTime {
                    step: "add_mod".to_owned(),
                    seconds: seconds * 0.1,
                },
            ],
            output_bytes: bytes,
            counts: None,
        }
    }

    /// The record of a build over `counts`.
    pub(crate) fn run_over(mut r: RunRecord, counts: ContentCounts) -> RunRecord {
        r.counts = Some(counts);
        r
    }

    /// Content of a mod setup: `scale` times a base of meshes, references, trees and textures.
    pub(crate) fn content(scale: u64) -> ContentCounts {
        ContentCounts {
            plugins: 100,
            worlds: 2,
            lod_meshes: 50 * scale,
            lod_mesh_bytes: 5_000_000 * scale,
            lod_refs: 20_000 * scale,
            tree_refs: 3_000 * scale,
            atlas_textures: 400 * scale,
            atlas_bytes: 80_000_000 * scale,
        }
    }

    /// The plan's figures as a `Plan`.
    pub(crate) fn plan(seconds: u64, bytes: u64) -> Plan {
        Plan { seconds, bytes }
    }

    #[test]
    fn no_record_gives_no_calibration() {
        assert_eq!(calibrate(&[], plan(5, 5), None), None);
        // A record without a time or a size cannot scale anything.
        let bad = [run(0, 10.0, 5, 5), run(5, 0.0, 5, 5)];
        assert_eq!(calibrate(&bad, plan(5, 5), None), None);
    }

    #[test]
    fn a_record_without_counts_scales_the_plan_by_what_that_build_took_over_what_the_plan_said() {
        let c =
            calibrate(&[run(5250, 300.0, 10_600, 9_580)], plan(5250, 10_600), None).expect("one");
        assert!((c.seconds - 300.0).abs() < 1e-9 && (c.bytes - 9580.0).abs() < 1e-9);
        // Settings the plan says cost twice as much take twice as long; the steps keep their shares.
        let c = calibrate(
            &[run(5250, 300.0, 10_600, 9_580)],
            plan(10_500, 21_200),
            None,
        )
        .expect("one");
        assert!((c.seconds - 600.0).abs() < 1e-9 && (c.bytes - 19_160.0).abs() < 1e-9);
        let names: Vec<&str> = c.steps.iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(names, ["terrain", "pack", "add_mod"]);
        assert!((c.steps[0].1 - 360.0).abs() < 1e-9);
        assert_eq!(c.runs, 1);
        // The content now is not known: a record that has counts is read the same way.
        let r = run_over(run(5250, 300.0, 10_600, 9_580), content(1));
        assert_eq!(
            calibrate(&[r], plan(5250, 10_600), None).unwrap().seconds,
            c.seconds / 2.0
        );
    }

    #[test]
    fn the_same_content_gives_the_recorded_figures() {
        let r = run_over(run(5250, 300.0, 10_600, 9_580), content(1));
        let c = calibrate(&[r], plan(5250, 10_600), Some(&content(1))).expect("one");
        assert!((c.seconds - 300.0).abs() < 1e-6, "{}", c.seconds);
        assert!((c.bytes - 9_580.0).abs() < 1e-6, "{}", c.bytes);
        assert!((c.steps[0].1 - 180.0).abs() < 1e-6);
        assert!((c.steps.iter().map(|(_, s)| s).sum::<f64>() - 300.0).abs() < 1e-6);
    }

    #[test]
    fn more_lod_content_gives_a_proportionally_larger_time_and_size() {
        let r = run_over(run(5250, 300.0, 10_600, 9_580), content(1));
        let at = |scale| {
            calibrate(
                std::slice::from_ref(&r),
                plan(5250, 10_600),
                Some(&content(scale)),
            )
            .unwrap()
        };
        let (one, two, four) = (at(1), at(2), at(4));
        // Terrain (60 percent of the time) does not follow the meshes; the objects and the writing do. The step that
        // the content drives grows in proportion to it.
        assert!(two.seconds > one.seconds && four.seconds > two.seconds);
        assert!(two.bytes > one.bytes && four.bytes > two.bytes);
        let pack = |c: &Calibration| c.steps.iter().find(|(s, _)| s == "pack").unwrap().1;
        // Packing follows the output size, which is 70 percent terrain: twice the textures and meshes make it
        // 0.7 + 0.2 * 2 + 0.1 * 2 = 1.3 times as long (the +1 of the ratio is far below the counts here).
        assert!(
            (pack(&two) / pack(&one) - 1.3).abs() < 1e-3,
            "{}",
            pack(&two) / pack(&one)
        );
        assert!((two.bytes / one.bytes - 1.3).abs() < 1e-3);
        // The terrain step follows the plan and stays put.
        let terrain = |c: &Calibration| c.steps[0].1;
        assert!((terrain(&two) - terrain(&one)).abs() < 1e-6);
    }

    #[test]
    fn the_objects_step_follows_the_references_and_the_trees_step_the_tree_references() {
        let mut r = run_over(run(1000, 100.0, 100, 100), content(1));
        r.steps = vec![
            StepTime {
                step: "objects".to_owned(),
                seconds: 50.0,
            },
            StepTime {
                step: "trees".to_owned(),
                seconds: 50.0,
            },
        ];
        let mut now = content(1);
        now.lod_refs *= 3;
        now.lod_mesh_bytes *= 3;
        let c = calibrate(std::slice::from_ref(&r), plan(1000, 100), Some(&now)).unwrap();
        assert!((c.steps[0].1 / c.steps[1].1 - 3.0).abs() < 1e-3);
        now.tree_refs *= 6;
        let c = calibrate(&[r], plan(1000, 100), Some(&now)).unwrap();
        assert!((c.steps[1].1 / c.steps[0].1 - 2.0).abs() < 1e-3);
    }

    #[test]
    fn the_middle_of_the_newest_builds_wins_over_one_odd_run() {
        let mut runs = vec![run(1000, 10_000.0, 100, 100)]; // too old to be read
        runs.extend((0..4).map(|_| run(1000, 100.0, 100, 100)));
        runs.push(run(1000, 900.0, 100, 100)); // a slow one: the middle ignores it
        let c = calibrate(&runs, plan(1000, 100), None).expect("builds");
        assert_eq!(c.runs, 5);
        assert!((c.seconds - 100.0).abs() < 1e-9);
    }

    #[test]
    fn the_records_are_kept_between_runs_and_only_the_newest_stay() {
        let dir = nvdata_testkit::TempDir::new("lod-history");
        assert_eq!(load(dir.path(), "Beautiful"), Vec::new());
        for n in 0..(KEEP + 3) {
            append(dir.path(), "Beautiful", run(10, n as f64 + 1.0, 10, 10)).expect("written");
        }
        let runs = load(dir.path(), "Beautiful");
        assert_eq!(runs.len(), KEEP);
        assert!((runs[KEEP - 1].seconds - (KEEP as f64 + 3.0)).abs() < 1e-9);
        // Another Profile has its own.
        assert_eq!(load(dir.path(), "Other"), Vec::new());
    }

    #[test]
    fn a_file_of_another_version_or_not_json_reads_as_no_records() {
        let dir = nvdata_testkit::TempDir::new("lod-history-bad");
        let file = file_of(dir.path(), "P");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "not json").unwrap();
        assert_eq!(load(dir.path(), "P"), Vec::new());
        std::fs::write(&file, r#"{"schema_version":99,"runs":[]}"#).unwrap();
        assert_eq!(load(dir.path(), "P"), Vec::new());
    }
}
