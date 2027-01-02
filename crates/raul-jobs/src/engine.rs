// SPDX-License-Identifier: GPL-3.0-only

//! The engine that plays an Instance: `raul engine`. The choice is in the file of the Instance; what an engine can do
//! is what its description says, in the contract of the launch plan. The versions of nv-rs on this machine are in
//! `versions`.

mod known;
mod versions;

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::run::{self, PlanRequest};
use nvmod_api::{plugins, target};
use raul_job::{Entry, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::instance::{clean, game_of_instance, names_instance};
use crate::nvmod::carry;
use crate::on_instance::on_instance;
pub(crate) use known::{EngineName, ask, cannot_play, program_of};
use versions::{EngineVersions, PERSON, Releases};

const PAGE: &str = "launch-and-run";

/// What `engine status` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct EngineStatusRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// Look on the release page of nv-rs which version `raul engine update` would get, and what is new in it.
    pub check: bool,
}

/// What `engine use` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineUseRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The engine: `nvengine`, `nv-rs` or `original`, the game's own.
    pub engine: EngineName,
}

names_instance!(EngineStatusRequest, EngineUseRequest);

/// What is known of one engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct EngineLine {
    /// The engine.
    pub engine: EngineName,
    /// Whether the Instance is played with it.
    pub chosen: bool,
    /// Whether it can start the game on this machine now.
    pub ready: bool,
    /// Its program, when there is one.
    pub program: Option<PathBuf>,
    /// The version it gives.
    pub version: Option<String>,
    /// The most plugins it takes. None is no limit, or not known.
    pub plugin_limit: Option<u32>,
    /// Why it cannot start the game, or what to know about it.
    pub note: Option<String>,
}

/// The engine of an Instance, and what is known of each.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct EngineState {
    /// The name of the Instance.
    pub instance: String,
    /// The engine that plays it.
    pub engine: EngineName,
    /// How many plugins are active in its Profile, when one can be chosen.
    pub plugins: Option<u64>,
    /// Every engine Raul knows.
    pub engines: Vec<EngineLine>,
    /// The versions of nv-rs on this machine. None when the machine has no place for them, or they cannot be read.
    pub nv_rs: Option<EngineVersions>,
    /// Why no version of nv-rs is offered, when that was looked up.
    pub nv_rs_note: Option<String>,
}

/// What `engine use` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct EngineChosen {
    /// The name of the Instance.
    pub instance: String,
    /// The engine that plays it now.
    pub engine: EngineName,
    /// The engine that played it before.
    pub before: EngineName,
    /// Why the engine cannot start the game now, when it cannot.
    pub note: Option<String>,
}

/// The engine that the file of `instance` names.
pub(crate) fn chosen(
    instance: &KnownInstance,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<EngineName, Failure> {
    let request = target::GetRequest {
        instance: instance.folder.clone(),
    };
    carry(
        progress,
        cancel,
        |progress, cancel| target::get(&request, progress, cancel),
        EngineName::of,
    )
}

/// What the original engine does not do yet, said wherever it is about to start.
pub(crate) const ORIGINAL_READS_ITS_OWN: &str = "the original engine reads the `Data` folder of the game itself, so \
                                                 the mods of the Profile are not in the game yet";

/// How many plugins are active in the Profile that would be played. None when none can be chosen or read, which the
/// start says in its own words.
fn active_plugins(instance: &KnownInstance, cancel: &CancelToken) -> Option<u64> {
    let request = plugins::ListRequest {
        instance: instance.folder.clone(),
        profile: None,
    };
    let listed = plugins::list(&request, &mut nvmod_api::NoProgress, cancel);
    let listed = listed.ok()?.done()?;
    Some(listed.plugins.iter().filter(|p| p.active).count() as u64)
}

/// The plan of a start of the original engine, which goes through Proton where that is needed.
pub(crate) fn original_request(
    instance: &KnownInstance,
    profile: Option<String>,
    proton: Option<PathBuf>,
) -> PlanRequest {
    PlanRequest {
        instance: instance.folder.clone(),
        profile,
        target: "game".to_owned(),
        args: Vec::new(),
        proton: proton.map(|path| path.display().to_string()),
        steam_client: None,
        // The Instance may have another engine, and this asks for the original one.
        via_proton: true,
        viewer: None,
        restage: false,
        no_stage: false,
    }
}

/// Whether the engine `name` plays the game of `instance` at all, or why not.
pub(crate) fn plays(instance: &KnownInstance, name: EngineName) -> Result<(), String> {
    match name {
        EngineName::NvRs => run::nv_rs_runs(game_of_instance(instance)),
        _ => Ok(()),
    }
}

/// What is known of `name` for `instance`.
fn look(env: &Env, instance: &KnownInstance, name: EngineName, cancel: &CancelToken) -> EngineLine {
    let mut line = EngineLine {
        engine: name,
        chosen: false,
        ready: false,
        program: None,
        version: None,
        plugin_limit: None,
        note: None,
    };
    if let Err(why) = plays(instance, name) {
        line.note = Some(why);
        return line;
    }
    if name == EngineName::Original {
        line.plugin_limit = raul_engine::original("").limits.plugins;
        let request = original_request(instance, None, None);
        match run::plan(&request, &mut nvmod_api::NoProgress, cancel) {
            Ok(nvmod_api::Outcome::Done(_)) => {
                line.ready = true;
                line.note = Some(ORIGINAL_READS_ITS_OWN.to_owned());
            }
            Ok(nvmod_api::Outcome::Cancelled) => {}
            Err(error) => line.note = Some(error.summary),
        }
        return line;
    }
    let said = program_of(env, name).and_then(|program| {
        line.program = Some(program.clone());
        ask(env, &program)
    });
    match said {
        Ok((_, description)) => {
            line.note = cannot_play(name, &description);
            line.ready = line.note.is_none();
            line.plugin_limit = description.limits.plugins;
            line.version = Some(description.engine_version);
        }
        Err(why) => line.note = Some(why),
    }
    line
}

fn line_text(line: &EngineLine) -> String {
    let mark = if line.chosen { '*' } else { ' ' };
    let mut facts = vec![if line.ready { "ready" } else { "not ready" }.to_owned()];
    facts.extend(line.version.as_ref().map(|v| format!("version {v}")));
    facts.extend(
        line.plugin_limit
            .map(|most| format!("takes {} at most", crate::instance::plural(most, "plugin"))),
    );
    let note = line
        .note
        .as_ref()
        .map_or_else(String::new, |n| format!(": {n}"));
    format!("{mark} {}  {}{note}", line.engine.word(), facts.join(", "))
}

fn state_text(state: &EngineState) -> String {
    let mut lines = vec![format!(
        "the Instance `{}` is played with `{}`{}",
        state.instance,
        state.engine.word(),
        state.plugins.map_or_else(String::new, |n| {
            let verb = if n == 1 { "is" } else { "are" };
            format!("; {} {verb} active", crate::instance::plural(n, "plugin"))
        })
    )];
    lines.extend(state.engines.iter().map(line_text));
    lines.extend(state.nv_rs.iter().flat_map(EngineVersions::lines));
    lines.extend(state.nv_rs_note.clone());
    lines.push("choose another one with `raul engine use`".to_owned());
    lines.join("\n")
}

/// Whether the chosen engine can start the game.
fn state_verdict(state: &EngineState) -> Verdict {
    if state.engines.iter().any(|line| line.chosen && line.ready) {
        Verdict::Clean
    } else {
        Verdict::Problem
    }
}

/// `engine status`.
fn status(env: &Env, releases: &Releases) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<EngineStatusRequest, EngineState>(
        &["engine", "status"],
        "Show the engine that plays an Instance, and what each engine can do.",
        "Shows which engine plays the Instance and what is known of each: whether it can start the game on this \
         machine, its version, and how many plugins it takes. An engine that is a program of its own is asked for \
         that. It also shows which versions of nv-rs are on this machine, and with --check which one `raul engine \
         update` would get. Ends as a problem when the chosen engine cannot start the game. It reads only.",
        PAGE,
    )
    .param_faces("check", PERSON)
    .finish()?;
    let (env, releases) = (env.clone(), releases.clone());
    Ok(Arc::new(Entry::new(
        spec,
        move |request: EngineStatusRequest,
              progress: &mut dyn ProgressSink,
              cancel: &CancelToken| {
            let instance = match env.resolve_instance(request.instance.as_deref()) {
                Ok(instance) => instance,
                Err(failure) => return Outcome::Failed(failure),
            };
            let _scope = cancel.scope();
            let (nv_rs, nv_rs_note) =
                match versions::versions(&env, request.check.then_some(&releases)) {
                    Ok((versions, note)) => (Some(versions), note),
                    Err(_) if cancel.is_cancelled() => return Outcome::Cancelled,
                    Err(failure) if request.check => return Outcome::Failed(failure),
                    // The line of the engine says why it cannot be used.
                    Err(_) => (None, None),
                };
            chosen(instance, progress, cancel).map(|engine| EngineState {
                instance: instance.name.clone(),
                engine,
                plugins: active_plugins(instance, cancel),
                engines: target::Target::ALL
                    .into_iter()
                    .map(|target| {
                        let name = EngineName::of(target);
                        let line = look(&env, instance, name, cancel);
                        EngineLine {
                            chosen: name == engine,
                            ..line
                        }
                    })
                    .collect(),
                nv_rs,
                nv_rs_note,
            })
        },
        state_text,
        state_verdict,
    )))
}

fn chosen_text(done: &EngineChosen) -> String {
    let (instance, now) = (&done.instance, done.engine.word());
    let mut lines = if done.engine == done.before {
        vec![format!(
            "the Instance `{instance}` is played with `{now}` already; nothing changed"
        )]
    } else {
        vec![
            format!("the Instance `{instance}` is played with `{now}` now"),
            format!("undo with `raul engine use {}`", done.before.word()),
        ]
    };
    lines.extend(
        done.note
            .as_ref()
            .map(|why| format!("note: `{now}` is not ready: {why}")),
    );
    lines.join("\n")
}

/// `engine use`.
fn choose(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<EngineUseRequest, EngineChosen>(
        &["engine", "use"],
        "Choose the engine that plays an Instance.",
        "Writes into the file of the Instance which engine `raul play` starts: `nvengine`, `nv-rs`, or `original`, the \
         game's own engine. `nv-rs` plays New Vegas alone, so it is refused for an Instance of Fallout 3. Mods, Profiles \
         and saves stay as they are. An engine that cannot start the game yet can \
         be chosen, and the answer says so. The command shows what it would change and asks before it does; --yes does \
         not ask, and --dry-run changes nothing.",
        PAGE,
    )
    .positional("engine")
    .changes(true)
    .finish()?;
    let looked = env.clone();
    on_instance(
        env,
        spec,
        |instance: &KnownInstance, request: &EngineUseRequest, progress, cancel| {
            if let Err(why) = plays(instance, request.engine) {
                return Outcome::Failed(Failure::refused(why));
            }
            chosen(instance, progress, cancel).map(|before| Planned {
                changes: if before == request.engine {
                    Vec::new()
                } else {
                    vec![format!(
                        "play the Instance `{}` with `{}` instead of `{}`",
                        instance.name,
                        request.engine.word(),
                        before.word()
                    )]
                },
                data: before,
            })
        },
        move |instance: &KnownInstance,
              request: EngineUseRequest,
              before: EngineName,
              progress,
              cancel| {
            let done = |env: &Env| {
                let line = look(env, instance, request.engine, cancel);
                EngineChosen {
                    instance: instance.name.clone(),
                    engine: request.engine,
                    before,
                    note: line.note.filter(|_| !line.ready),
                }
            };
            if before == request.engine {
                return Outcome::Completed(done(&looked));
            }
            let set = target::SetRequest {
                instance: instance.folder.clone(),
                target: request.engine.target(),
            };
            carry(
                progress,
                cancel,
                |progress, cancel| target::set(&set, progress, cancel),
                |_| done(&looked),
            )
        },
        chosen_text,
        clean,
    )
}

/// The jobs and the groups of this family, with the versions of nv-rs from `releases`.
fn jobs(env: &Env, releases: &Releases) -> Result<Family, SpecError> {
    Ok(versions::jobs(env, releases)?
        .group(
            &["engine"],
            "Show, choose and update the engine that plays an Instance.",
        )
        .job(status(env, releases)?)
        .job(choose(env)?))
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    jobs(env, &Releases::of_this_program())
}

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod versions_tests;
