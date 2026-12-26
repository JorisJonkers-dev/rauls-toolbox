// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-drivers
//! What a LOD run is expected to write and take, from lodwright's plan: the terrain blocks the Profile's settings give
//! the worlds, counted by [`lodwright_contract::Estimate`]. The figures cover terrain only (lodwright's plan does not
//! know object or tree LOD), so the answer says what it covers and a reader must not take it for the size of the
//! whole output. Land of plugins that the settings leave out is not counted. Land that nobody sees is
//! (`terrain.drop_unseen`), because finding it is a large part of a build: then the figures are a little too high.
//!
//! The plan's figures are then scaled by what the builds recorded on this machine ([`history`]); with no record they are
//! scaled by built-in factors read from a measured build, and the estimate says it is a first estimate.
//!
//! Planning reads every plugin of the Load order and rasterises each world, so it takes seconds to a minute on a large
//! list: a window asks for it after the plan, in the background, and shows nothing until it arrives.

use super::content::{self, ContentCounts};
use super::history::{self, Basis, Calibration, Plan};
use lodwright_contract::{BlockCost, Estimate, Request};
use lodwright_core::terrain::{LevelSettings, TerrainSettings, plan_world};
use lodwright_core::worldspace::Worldspace;
use nvmod_instance::NvmodInstance;
use serde::{Deserialize, Serialize};

/// What a run is expected to write and take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LodEstimate {
    /// Bytes of the terrain files the run writes.
    pub output_bytes: u64,
    /// Seconds the run is expected to take with `threads` workers.
    pub expected_seconds: u64,
    /// The worker threads the duration assumes.
    pub threads: u32,
    /// The worlds the figures are for.
    pub worlds: Vec<String>,
    /// What the figures cover: `terrain` for the plan alone, `all` once scaled to a whole build.
    pub covers: Vec<String>,
    /// Where the figures come from: the builds recorded on this machine, or the built-in factors.
    #[serde(default)]
    pub basis: Basis,
    /// How many recorded builds the figures were read from; 0 for a first estimate.
    #[serde(default)]
    pub runs: u32,
    /// The expected seconds of each step in the order they run, scaled from the recorded builds; empty for a first
    /// estimate. A progress display adds up the steps still to come for its time left.
    #[serde(default)]
    pub steps: Vec<StepSeconds>,
}

/// The seconds a step of a build is expected to take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StepSeconds {
    /// The step: `read_plugins`, `terrain`, `objects`, `trees`, `pack`, `manifest` or `add_mod`.
    pub step: String,
    /// Seconds.
    pub seconds: u64,
}

impl LodEstimate {
    fn of(estimate: &Estimate, worlds: Vec<String>) -> LodEstimate {
        LodEstimate {
            output_bytes: estimate.output_bytes,
            expected_seconds: estimate.expected_seconds,
            threads: estimate.threads,
            worlds,
            covers: estimate.covers.clone(),
            basis: Basis::FirstEstimate,
            runs: 0,
            steps: Vec::new(),
        }
    }

    /// These figures scaled to a whole build: by the factors of `calibration` (the builds recorded on this machine),
    /// or by the built-in ones when there is none.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    pub fn scaled(self, calibration: Option<&Calibration>) -> LodEstimate {
        let (seconds, bytes, runs, steps) = match calibration {
            Some(c) => (
                c.seconds.round() as u64,
                c.bytes.round() as u64,
                c.runs,
                c.steps
                    .iter()
                    .map(|(step, seconds)| StepSeconds {
                        step: step.clone(),
                        seconds: seconds.round() as u64,
                    })
                    .collect(),
            ),
            None => (
                (self.expected_seconds as f64 * history::FALLBACK_TIME_FACTOR).round() as u64,
                (self.output_bytes as f64 * history::FALLBACK_SIZE_FACTOR).round() as u64,
                0,
                Vec::new(),
            ),
        };
        let seconds = seconds.max(1);
        LodEstimate {
            output_bytes: bytes,
            expected_seconds: seconds,
            covers: vec!["all".to_owned()],
            basis: if calibration.is_some() {
                Basis::Measured
            } else {
                Basis::FirstEstimate
            },
            runs,
            steps,
            ..self
        }
    }

    /// The expected time in whole minutes, rounded up, at least 1.
    #[must_use]
    pub fn minutes(&self) -> u64 {
        self.expected_seconds.div_ceil(60).max(1)
    }
}

/// The terrain settings a request asks for, as lodwright reads them.
fn terrain_settings(request: &Request) -> TerrainSettings {
    if request.terrain.levels.is_empty() {
        return TerrainSettings::default();
    }
    TerrainSettings {
        levels: request
            .terrain
            .levels
            .iter()
            .map(|l| LevelSettings {
                level: l.level,
                quality: l.quality,
                max_vertices: l.max_vertices as usize,
                diffuse_size: l.diffuse_size,
                normal_size: l.normal_size,
                specular_alpha: l.specular_alpha,
                skirts: l.skirts,
            })
            .collect(),
    }
}

/// The workers a run uses: the request's own count, else every core of the machine.
fn threads_of(request: &Request) -> u32 {
    request.limits.threads.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map_or(1, |n| u32::try_from(n.get()).unwrap_or(u32::MAX))
    })
}

/// The estimate of a run of `profile` of `instance`, scaled by the builds recorded on this machine.
///
/// # Errors
/// The plan is refused, terrain LOD is switched off (the figures cover terrain only), the plugins cannot be read, or a
/// world cannot be planned; each in words.
pub fn estimate(instance: &NvmodInstance, profile: &str) -> Result<LodEstimate, String> {
    estimate_of(instance, profile, &[], false)
}

/// [`estimate`] of a run over `worlds` (all of the settings' when empty), which may write inside a git working tree
/// when `allow_in_repo` says so.
///
/// # Errors
/// As [`estimate`].
pub fn estimate_of(
    instance: &NvmodInstance,
    profile: &str,
    worlds: &[String],
    allow_in_repo: bool,
) -> Result<LodEstimate, String> {
    let records = history::load(&instance.root, profile);
    let raw = raw(instance, profile, worlds, allow_in_repo)?;
    let plan = Plan {
        seconds: raw.estimate.expected_seconds,
        bytes: raw.estimate.output_bytes,
    };
    let calibration = history::calibrate(&records, plan, Some(&raw.counts));
    Ok(raw.estimate.scaled(calibration.as_ref()))
}

/// The figures of lodwright's plan alone and the counts of the content they were made for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Raw {
    /// What lodwright's plan expects (terrain only), before any scaling.
    pub estimate: LodEstimate,
    /// What the enabled plugins and Mods give the run to make LOD from.
    pub counts: ContentCounts,
}

/// The file that keeps the last [`Raw`] of a Profile with the key of what it was made from.
fn cache_file(root: &std::path::Path, profile: &str) -> std::path::PathBuf {
    root.join(history::DIR)
        .join(format!("{profile}.content.json"))
}

#[derive(Serialize, Deserialize)]
struct Cached {
    key: String,
    raw: Raw,
}

/// The folders of the enabled Mods of `profile`, highest priority first.
fn enabled_mods(instance: &NvmodInstance, profile: &str) -> Vec<std::path::PathBuf> {
    let mods = instance.root.join("mods");
    nvmod_install::mods::list(instance, profile)
        .into_iter()
        .filter(|r| r.kind == "mod" && r.state == "enabled")
        .map(|r| mods.join(r.name))
        .filter(|d| d.is_dir())
        .collect()
}

/// A hash of what the figures depend on: the request (settings, worlds, plugins), each plugin's size and time, and the
/// enabled Mods in order with the time of each folder. Cheap to make, so the Quality card and the Home row can ask
/// for the figures again without planning the worlds and counting the files again.
fn cache_key(plan: &super::Plan, mods: &[std::path::PathBuf]) -> String {
    use std::fmt::Write as _;
    use std::time::UNIX_EPOCH;
    let stamp = |p: &std::path::Path| {
        std::fs::metadata(p).map_or((0, 0), |m| {
            let t = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_nanos());
            (m.len(), t)
        })
    };
    let mut text = format!("v1\n{}\n", plan.request);
    for name in &plan.plugins {
        let file = lodwright_api::load::find_plugin(&plan.data_folder, name).ok();
        let (len, time) = file.as_deref().map_or((0, 0), stamp);
        let _ = writeln!(text, "{name} {len} {time}");
    }
    for dir in mods {
        let (_, time) = stamp(dir);
        let _ = writeln!(text, "{} {time}", dir.display());
    }
    lodwright_contract::sha256_digest(text.as_bytes())
}

/// The figures of lodwright's plan alone and the counts of the content, for a run over `worlds` (all of the settings'
/// when empty): what a record keeps beside the measured time and size, so the next estimate can scale by the
/// difference. The answer is kept per Profile under a hash of the request, the plugins and the enabled Mods, and read
/// back while that hash stands.
///
/// # Errors
/// As [`estimate`].
pub fn raw(
    instance: &NvmodInstance,
    profile: &str,
    worlds: &[String],
    allow_in_repo: bool,
) -> Result<Raw, String> {
    let plan = super::plan(instance, profile, worlds, allow_in_repo)?;
    let mods = enabled_mods(instance, profile);
    let key = cache_key(&plan, &mods);
    let file = cache_file(&instance.root, profile);
    if let Some(raw) = kept(&file, &key) {
        return Ok(raw);
    }
    let raw = compute(&plan, &mods)?;
    if let Ok(text) = serde_json::to_string(&Cached {
        key,
        raw: raw.clone(),
    }) {
        let _ = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&file, text));
    }
    Ok(raw)
}

/// The figures in `file`, when they were made from what `key` says.
fn kept(file: &std::path::Path, key: &str) -> Option<Raw> {
    let text = std::fs::read_to_string(file).ok()?;
    let cached: Cached = serde_json::from_str(&text).ok()?;
    (cached.key == key).then_some(cached.raw)
}

/// [`raw`] for `plan`, when the figures are kept already. Nothing is read or planned for it.
pub(super) fn known(instance: &NvmodInstance, profile: &str, plan: &super::Plan) -> Option<Raw> {
    let key = cache_key(plan, &enabled_mods(instance, profile));
    kept(&cache_file(&instance.root, profile), &key)
}

fn compute(plan: &super::Plan, mods: &[std::path::PathBuf]) -> Result<Raw, String> {
    let request: Request = serde_json::from_value(plan.request.clone())
        .map_err(|e| format!("the request could not be read: {e}"))?;
    if !request.terrain.enabled {
        return Err("terrain LOD is switched off: there is nothing to estimate".to_owned());
    }
    let settings = terrain_settings(&request);
    let threads = threads_of(&request);
    let mut loaded = lodwright_api::load::load_plugins(&plan.data_folder, &plan.plugins)
        .map_err(|e| e.summary)?;
    loaded
        .leave_out_land(&request.terrain)
        .map_err(|e| e.line())?;
    let worlds = Worldspace::from_load_order(&loaded.plugins).map_err(|e| e.to_string())?;
    let chosen: Vec<_> = worlds
        .iter()
        .filter(|w| {
            request.worlds.is_empty()
                || request
                    .worlds
                    .iter()
                    .any(|n| n.eq_ignore_ascii_case(w.name()))
        })
        .collect();
    let mut parts = Vec::new();
    let mut names = Vec::new();
    for world in &chosen {
        let terrain =
            plan_world(world, &settings).map_err(|e| format!("world {}: {e}", world.name()))?;
        parts.push(Estimate::of_blocks(&costs(&terrain), threads));
        names.push(world.name().to_owned());
    }
    let files = content::count_files(mods, &plan.plugins);
    let (lod_refs, tree_refs) = content::count_references(&loaded.plugins, &chosen)?;
    let counts = ContentCounts {
        plugins: plan.plugins.len() as u64,
        worlds: names.len() as u64,
        lod_meshes: files.lod_meshes,
        lod_mesh_bytes: files.lod_mesh_bytes,
        lod_refs,
        tree_refs,
        atlas_textures: files.atlas_textures,
        atlas_bytes: files.atlas_bytes,
    };
    Ok(Raw {
        estimate: LodEstimate::of(&Estimate::combine(&parts, threads), names),
        counts,
    })
}

/// What each block of a terrain plan costs.
fn costs(plan: &lodwright_core::terrain::TerrainPlan) -> Vec<BlockCost> {
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    plan.blocks
        .iter()
        .map(|b| BlockCost {
            vertices: count(b.vertices),
            triangles: count(b.triangles),
            diffuse_size: b.diffuse_size,
            normal_size: b.normal_size,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lodwright_contract::{LevelRequest, TerrainRequest};

    #[test]
    fn the_levels_of_a_request_become_the_terrain_settings_and_none_means_the_defaults() {
        let mut request = Request::new("/d", &["A.esm"], "/o");
        assert_eq!(
            terrain_settings(&request).levels.len(),
            TerrainSettings::default().levels.len()
        );
        request.terrain = TerrainRequest {
            levels: vec![LevelRequest {
                level: 8,
                quality: 1.5,
                max_vertices: 900,
                diffuse_size: 512,
                normal_size: 256,
                specular_alpha: true,
                skirts: false,
            }],
            ..request.terrain
        };
        let s = terrain_settings(&request);
        assert_eq!(s.levels.len(), 1);
        let l = &s.levels[0];
        assert_eq!(
            (l.level, l.max_vertices, l.diffuse_size, l.normal_size),
            (8, 900, 512, 256)
        );
        assert!(l.specular_alpha && !l.skirts);
    }

    #[test]
    fn the_threads_are_the_requests_or_the_machines() {
        let mut request = Request::new("/d", &["A.esm"], "/o");
        assert!(threads_of(&request) >= 1);
        request.limits.threads = Some(3);
        assert_eq!(threads_of(&request), 3);
    }

    #[test]
    fn the_minutes_round_up_and_are_at_least_one() {
        let at = |seconds| LodEstimate {
            output_bytes: 0,
            expected_seconds: seconds,
            threads: 1,
            worlds: Vec::new(),
            covers: vec!["terrain".to_owned()],
            basis: Basis::FirstEstimate,
            runs: 0,
            steps: Vec::new(),
        };
        assert_eq!(
            (at(0).minutes(), at(60).minutes(), at(61).minutes()),
            (1, 1, 2)
        );
    }

    #[test]
    fn an_estimate_carries_the_sum_of_its_worlds_and_what_it_covers() {
        let block = BlockCost {
            vertices: 1000,
            triangles: 1800,
            diffuse_size: 256,
            normal_size: 128,
        };
        let a = Estimate::of_blocks(&[block; 10], 4);
        let both = Estimate::combine(&[a.clone(), a.clone()], 4);
        let e = LodEstimate::of(&both, vec!["A".into(), "B".into()]);
        assert_eq!(e.output_bytes, 2 * a.output_bytes);
        assert_eq!((e.threads, e.worlds.len()), (4, 2));
        assert_eq!(e.covers, ["terrain"]);
    }

    use super::super::history::{
        FALLBACK_SIZE_FACTOR, FALLBACK_TIME_FACTOR, calibrate,
        tests::{content, plan, run, run_over},
    };

    /// What lodwright's plan said for the Beautiful list on the measured Mac: 88 minutes and 10.6 GB.
    fn plan_of_the_measured_build() -> LodEstimate {
        LodEstimate {
            output_bytes: 10_600_000_000,
            expected_seconds: 5250,
            threads: 16,
            worlds: vec!["WastelandNV".to_owned()],
            covers: vec!["terrain".to_owned()],
            basis: Basis::FirstEstimate,
            runs: 0,
            steps: Vec::new(),
        }
    }

    /// The estimate the recorded builds give for `e` over `counts`.
    fn follow(
        e: LodEstimate,
        records: &[history::RunRecord],
        counts: Option<&ContentCounts>,
    ) -> LodEstimate {
        let p = plan(e.expected_seconds, e.output_bytes);
        let c = calibrate(records, p, counts);
        e.scaled(c.as_ref())
    }

    #[test]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn with_no_record_the_plan_is_scaled_by_the_built_in_factors_and_called_a_first_estimate() {
        let e = follow(plan_of_the_measured_build(), &[], Some(&content(1)));
        assert_eq!(e.basis, Basis::FirstEstimate);
        assert_eq!(e.runs, 0);
        assert_eq!(e.steps, Vec::new());
        // The measured build took 5 minutes and wrote 9.58 GB: the first estimate is near both, not 88 minutes.
        assert!((4..=7).contains(&e.minutes()), "{} min", e.minutes());
        let gb = e.output_bytes as f64 / 1e9;
        assert!((9.0..=10.0).contains(&gb), "{gb} GB");
        assert_eq!(
            e.expected_seconds,
            (5250.0 * FALLBACK_TIME_FACTOR).round() as u64
        );
        assert_eq!(
            e.output_bytes,
            (10_600_000_000.0 * FALLBACK_SIZE_FACTOR).round() as u64
        );
    }

    #[test]
    fn a_build_recorded_without_counts_still_scales_the_estimate_by_its_settings() {
        // This machine took 90 s and wrote 9.0 GB where the plan said 5250 s and 10.6 GB.
        let records = [run(5250, 90.0, 10_600_000_000, 9_000_000_000)];
        let e = follow(plan_of_the_measured_build(), &records, Some(&content(1)));
        assert_eq!(
            (e.basis, e.runs, e.expected_seconds),
            (Basis::Measured, 1, 90)
        );
        assert!(e.output_bytes.abs_diff(9_000_000_000) < 1_000);
        let steps: Vec<(&str, u64)> = e
            .steps
            .iter()
            .map(|s| (s.step.as_str(), s.seconds))
            .collect();
        assert_eq!(steps, [("terrain", 54), ("pack", 27), ("add_mod", 9)]);
        // The plan's figures twice as large take twice as long.
        let mut bigger = plan_of_the_measured_build();
        bigger.expected_seconds *= 2;
        bigger.output_bytes *= 2;
        assert_eq!(follow(bigger, &records, None).expected_seconds, 180);
    }

    #[test]
    fn the_same_content_gives_the_recorded_figures_and_more_lod_content_a_larger_estimate() {
        let records = [run_over(
            run(5250, 90.0, 10_600_000_000, 9_000_000_000),
            content(1),
        )];
        let same = follow(plan_of_the_measured_build(), &records, Some(&content(1)));
        assert_eq!(same.expected_seconds, 90);
        assert!(same.output_bytes.abs_diff(9_000_000_000) < 1_000);
        let more = follow(plan_of_the_measured_build(), &records, Some(&content(3)));
        assert!(more.expected_seconds > same.expected_seconds);
        assert!(more.output_bytes > same.output_bytes);
        // Fewer LOD meshes, references and textures give less.
        let mut less = content(1);
        less.lod_refs /= 4;
        less.lod_mesh_bytes /= 4;
        less.atlas_bytes /= 4;
        let less = follow(plan_of_the_measured_build(), &records, Some(&less));
        assert!(less.expected_seconds < same.expected_seconds);
        assert!(less.output_bytes < same.output_bytes);
    }

    #[test]
    fn a_newer_build_moves_the_estimate_and_a_faster_machine_shows_in_it() {
        let slow = run(1000, 600.0, 100, 100);
        let fast = run(1000, 100.0, 100, 100);
        let before = follow(
            plan_of_the_measured_build(),
            std::slice::from_ref(&slow),
            None,
        );
        let after = follow(
            plan_of_the_measured_build(),
            &[slow, fast.clone(), fast],
            None,
        );
        assert!(after.expected_seconds < before.expected_seconds);
    }

    #[test]
    fn an_estimate_from_an_older_build_without_a_basis_reads_as_a_first_estimate() {
        let e: LodEstimate = serde_json::from_str(
            r#"{"output_bytes":1,"expected_seconds":2,"threads":3,"worlds":[],"covers":[]}"#,
        )
        .expect("an older document");
        assert_eq!(
            (e.basis, e.runs, e.steps.len()),
            (Basis::FirstEstimate, 0, 0)
        );
    }

    #[test]
    fn a_profile_without_plugins_is_refused_with_the_plans_words() {
        let dir = nvdata_testkit::TempDir::new("lod-estimate");
        let instance = NvmodInstance::open_read_only(dir.path());
        assert!(instance.is_err() || estimate(&instance.unwrap(), "default").is_err());
    }
}
