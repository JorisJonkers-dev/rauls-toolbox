// SPDX-License-Identifier: GPL-3.0-only

//! What there is to say of the LOD of a Profile before a run: `lod request`, `estimate`, `masters` and `mods`.

use std::fmt::Write as _;
use std::sync::Arc;

use lodwright_contract::Request;
use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use raul_drivers::lod::history::Basis;
use raul_drivers::lod::masters::LeftOut;
use raul_drivers::lod::{GeneratedMod, LodEstimate, LodMods, StaleState, utc_minute};
use raul_job::{Entry, Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::{LodIn, PAGE, mib, opened, opened_staged, read};
use crate::env::Env;
use crate::instance::plural;

/// What `lod request` and `lod estimate` are asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LodRunIn {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// The editor id of a world to build, in the place of the worlds that the LOD settings name.
    pub world: Vec<String>,
    /// Accept an output folder inside a git working tree.
    pub allow_in_repo: bool,
}

/// What a run would be asked to build.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct LodRequest {
    /// The Profile.
    pub profile: String,
    /// The request, as the generator reads it.
    pub request: Request,
    /// The plugins that are not in the request because a master of theirs is missing.
    pub left_out: Vec<LeftOut>,
}

/// The worlds of a run in words.
pub(super) fn worlds_text(worlds: &[String]) -> String {
    if worlds.is_empty() {
        "every world with terrain".to_owned()
    } else {
        worlds.join(", ")
    }
}

impl LodRequest {
    fn text(&self) -> String {
        let mut lines = vec![
            format!(
                "Profile `{}`: {}, {}",
                self.profile,
                crate::instance::plural(self.request.plugins.len(), "plugin"),
                worlds_text(&self.request.worlds)
            ),
            format!("  data:   {}", self.request.data_folder),
            format!("  output: {}", self.request.output_dir),
        ];
        lines.extend(self.left_out.iter().map(LeftOut::words));
        lines.join("\n")
    }
}

/// The size and the time that a run is expected to take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct LodExpected {
    /// The Profile.
    pub profile: String,
    /// The figures.
    pub estimate: LodEstimate,
}

/// The size and the time in words.
pub(super) fn estimate_text(estimate: &LodEstimate) -> String {
    format!(
        "about {} MiB and {} min with {}",
        mib(estimate.output_bytes),
        estimate.minutes(),
        plural(estimate.threads, "worker")
    )
}

impl LodExpected {
    fn text(&self) -> String {
        let basis = match self.estimate.basis {
            Basis::FirstEstimate => {
                "a first estimate: no build of this Profile is recorded".to_owned()
            }
            Basis::Measured => format!(
                "from {} recorded builds on this machine",
                self.estimate.runs
            ),
        };
        format!(
            "Profile `{}`, {}: {} ({basis})",
            self.profile,
            worlds_text(&self.estimate.worlds),
            estimate_text(&self.estimate)
        )
    }
}

/// The plugins that a run leaves out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct LodLeftOut {
    /// The Profile.
    pub profile: String,
    /// The plugins, each with the masters that are missing.
    pub left_out: Vec<LeftOut>,
}

impl LodLeftOut {
    fn text(&self) -> String {
        if self.left_out.is_empty() {
            return format!("Profile `{}`: every plugin has its masters", self.profile);
        }
        let mut lines = vec![format!("Profile `{}`:", self.profile)];
        lines.extend(self.left_out.iter().map(|out| format!("  {}", out.words())));
        lines.join("\n")
    }
}

fn mod_text(found: &GeneratedMod) -> String {
    let state = if found.enabled { "enabled" } else { "disabled" };
    let mut text = format!("  {:>3}  {}, {state}", found.position, found.name);
    if found.legacy {
        text.push_str(", an old name that the next `raul lod generate` replaces");
    } else if let Some(version) = &found.lodwright_version {
        text.push_str(", made by lodwright ");
        text.push_str(version);
    }
    if let Some(made) = found.generated_at {
        text.push_str(", ");
        text.push_str(&utc_minute(made));
    }
    if let Some(files) = found.files {
        let _ = write!(text, ", files: {files}");
    }
    if let Some(stale) = &found.stale {
        text.push_str(match stale.state {
            StaleState::Unknown => ", not known whether it is up to date: ",
            StaleState::Current => ", up to date",
            StaleState::May => ", may be out of date: ",
            StaleState::Must => ", out of date: ",
        });
        text.push_str(&stale.reason);
    }
    text
}

fn mods_text(found: &LodMods) -> String {
    if found.mods.is_empty() {
        return format!(
            "Profile `{}` has no generated LOD; `raul lod generate` makes the mod `{}`",
            found.profile, found.own_name
        );
    }
    let mut lines = vec![format!("Profile `{}`:", found.profile)];
    lines.extend(found.mods.iter().map(mod_text));
    lines.join("\n")
}

/// A job that only reads a Profile.
fn reading<R, O>(
    env: &Env,
    path: &[&str],
    summary: &str,
    help: &str,
    text: fn(&O) -> String,
    run: fn(&Env, &R) -> Result<O, Failure>,
) -> Result<Arc<dyn Job>, SpecError>
where
    R: JsonSchema + DeserializeOwned + 'static,
    O: JsonSchema + Serialize + 'static,
{
    let spec = JobSpec::of::<R, O>(path, summary, help, PAGE).finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: R, _: &mut dyn ProgressSink, _: &CancelToken| -> Outcome<O, Failure> {
            read(run(&env, &request))
        },
        text,
        |_: &O| Verdict::Clean,
    )))
}

fn request(env: &Env, asked: &LodRunIn) -> Result<LodRequest, Failure> {
    let profile = opened_staged(env, asked.instance.as_deref(), asked.profile.as_deref())?;
    let plan = profile
        .plan(&asked.world, asked.allow_in_repo)
        .map_err(Failure::refused)?;
    Ok(LodRequest {
        profile: profile.profile().to_owned(),
        request: serde_json::from_value(plan.request)
            .map_err(|error| Failure::internal(format!("the request does not read: {error}")))?,
        left_out: plan.left_out,
    })
}

fn estimate(env: &Env, asked: &LodRunIn) -> Result<LodExpected, Failure> {
    let profile = opened_staged(env, asked.instance.as_deref(), asked.profile.as_deref())?;
    Ok(LodExpected {
        estimate: profile
            .estimate(&asked.world, asked.allow_in_repo)
            .map_err(Failure::refused)?,
        profile: profile.profile().to_owned(),
    })
}

fn masters(env: &Env, asked: &LodIn) -> Result<LodLeftOut, Failure> {
    let profile = opened_staged(env, asked.instance.as_deref(), asked.profile.as_deref())?;
    Ok(LodLeftOut {
        left_out: profile.left_out().map_err(Failure::refused)?,
        profile: profile.profile().to_owned(),
    })
}

fn mods(env: &Env, asked: &LodIn) -> Result<LodMods, Failure> {
    opened(env, asked.instance.as_deref(), asked.profile.as_deref()).map(|profile| profile.mods())
}

/// The jobs of this file.
pub(super) fn jobs(env: &Env) -> Result<[Arc<dyn Job>; 4], SpecError> {
    Ok([
        reading(
            env,
            &["lod", "request"],
            "Show what `lod generate` would ask the generator to build.",
            "Shows the request that `raul lod generate` makes of the active plugins of a Profile, its prepared mods and \
             its LOD settings. The request is checked, and nothing is run or written. With --json it is the whole \
             request. A plugin with a missing master is left out, and is named.",
            LodRequest::text,
            request,
        )?,
        reading(
            env,
            &["lod", "estimate"],
            "Estimate the size and the time of `lod generate`.",
            "Says how large the LOD of a Profile will be and how long it takes. The figures come from the builds that \
             were recorded on this machine, or from a plan of the terrain when there are none yet. It builds nothing. \
             It keeps its figures in the folder `.raul` of the Instance, so that the next answer is quick.",
            LodExpected::text,
            estimate,
        )?,
        reading(
            env,
            &["lod", "masters"],
            "Show the plugins that LOD leaves out because a master is missing.",
            "Lists the active plugins that `raul lod generate` leaves out because a master they need is not installed, \
             is not active or is left out itself. Such a plugin cannot load in the game either.",
            LodLeftOut::text,
            masters,
        )?,
        reading(
            env,
            &["lod", "mods"],
            "Show the generated LOD in the mods of a Profile.",
            "Lists the mods of a Profile that hold generated LOD, with their place, when they were made and whether \
             they are out of date.",
            mods_text,
            mods,
        )?,
    ])
}
