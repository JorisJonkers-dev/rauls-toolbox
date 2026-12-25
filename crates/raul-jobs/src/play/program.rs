// SPDX-License-Identifier: GPL-3.0-only

//! `raul run`: starts a program that works on the merged view of the Mods, such as an editor, and waits until it has
//! ended.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{Failure, Outcome, Part};
use nvmod_api::run::{self, PlanRequest, PrepareRequest, RunPlan};
use raul_job::{Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::session::{self, Around, around, lists, profile_of, staging, then, words};
use crate::engine::EngineName;
use crate::env::{Env, KnownInstance};
use crate::instance::{WITH_PATHS, names_instance};
use crate::nvmod::carry;
use crate::on_instance::on_instance;

/// What `run` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunRequest {
    /// The program: a title from `raul exec list`, or a path.
    pub program: String,
    /// The arguments of the program, after its own from the list. Put `--` before one that starts with a hyphen.
    #[serde(default)]
    pub args: Vec<String>,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Proton program that starts a Windows program. Without it, `proton` on the search path.
    #[serde(default)]
    pub proton: Option<PathBuf>,
    /// Build the Staging tree again even when it is current.
    #[serde(default)]
    pub restage: bool,
    /// Leave the Staging tree as it is, also when it is old.
    #[serde(default)]
    pub no_stage: bool,
}

names_instance!(RunRequest);

/// What came of a program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ProgramRan {
    /// The program, by its title or its path.
    pub program: String,
    /// The Profile.
    pub profile: String,
    /// The exit code of the program. None when it was asked to stop.
    pub exit_code: Option<i32>,
    /// What happened around it.
    #[serde(flatten)]
    pub around: Around,
}

/// What `run` starts, as far as a plan has to know it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct StartPlan {
    profile: String,
    command: Vec<String>,
    /// The digest of the Mod list and the Load order.
    lists: String,
}

/// Why `program` is not for this command.
fn not_a_program(program: &str) -> Option<Failure> {
    let engine = match program.to_ascii_lowercase().as_str() {
        "game" => EngineName::Original,
        "nv-rs" => EngineName::NvRs,
        "nvengine" => EngineName::NvEngine,
        _ => return None,
    };
    let engine = engine.word();
    Some(Failure::refused(format!(
        "`{program}` is the game and not a program of the list: `raul play --engine {engine}` starts it"
    )))
}

/// The run plan of `nvmod-api` for `request`.
fn plan_of(
    env: &Env,
    instance: &KnownInstance,
    request: &RunRequest,
    progress: &mut dyn nvbase_jobs::ProgressSink,
    cancel: &nvbase_jobs::CancelToken,
) -> Outcome<RunPlan, Failure> {
    if let Some(failure) = not_a_program(&request.program) {
        return Outcome::Failed(failure);
    }
    if let Err(failure) = env.programs() {
        return Outcome::Failed(failure);
    }
    let asked = PlanRequest {
        instance: instance.folder.clone(),
        profile: request.profile.clone(),
        target: request.program.clone(),
        args: request.args.clone(),
        proton: request.proton.as_ref().map(|p| p.display().to_string()),
        steam_client: env.steam_client.clone(),
        via_proton: false,
        viewer: None,
        restage: request.restage,
        no_stage: request.no_stage,
    };
    carry(
        progress,
        cancel,
        |progress, cancel| run::plan(&asked, progress, cancel),
        |plan| plan,
    )
}

fn planned(plan: &RunPlan, restage: bool, lists: String) -> Planned<StartPlan> {
    let profile = profile_of(plan);
    let mut changes: Vec<String> = staging(plan, restage).1.into_iter().collect();
    if plan.via_proton {
        changes.push(format!(
            "place the Profile `{profile}` in the Wine prefix of the Instance"
        ));
    }
    let command = words(plan);
    changes.push(format!(
        "start `{}` in {}: {}",
        plan.entry,
        plan.command.working_dir.display(),
        command.join(" ")
    ));
    changes.push(format!(
        "note: the merged Mods are in {}, which the program gets as `%DATA%` in its arguments and as `NVMOD_DATA_DIR`",
        plan.data_dir.display()
    ));
    Planned {
        changes,
        data: StartPlan {
            profile,
            command,
            lists,
        },
    }
}

fn ran_text(ran: &ProgramRan) -> String {
    let (program, time) = (&ran.program, ran.around.time());
    let mut lines = vec![match ran.exit_code {
        Some(0) => format!("`{program}` ended after {time}"),
        Some(code) => format!("`{program}` ended after {time} with the exit code {code}"),
        None => format!("`{program}` was stopped as asked, after {time}"),
    }];
    lines.extend(ran.around.lines());
    lines.join("\n")
}

fn ran_verdict(ran: &ProgramRan) -> Verdict {
    if ran.exit_code.is_some_and(|code| code != 0) || !ran.around.warnings.is_empty() {
        Verdict::Problem
    } else {
        Verdict::Clean
    }
}

/// `run`.
pub(super) fn run(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<RunRequest, ProgramRan>(
        &["run"],
        "Start a program on the merged view of the Mods.",
        "Starts a program from the list of the Instance (`raul exec list`) or by its path, and waits until it has \
         ended. Before the start it brings the Staging tree up to date, so that the program sees the Mods as the game \
         would: the folder is `%DATA%` in the arguments of the list and `NVMOD_DATA_DIR` in the environment. A Windows \
         program runs through Proton where that is needed, and gets the Profile in the Wine prefix. What the program \
         prints is shown. Afterwards the command says how the program ended and which saves changed; it makes no \
         backup of them. It ends as a problem when the program does. The command shows what it does and asks before it starts; --yes does not ask, \
         and --dry-run only shows it. The game itself starts with `raul play`.",
        super::PAGE,
    )
    .positional("program")
    .positional("args")
    .path_param("proton")
    .faces(WITH_PATHS)
    .changes(true)
    .finish()?;
    let (planning, running) = (env.clone(), env.clone());
    on_instance(
        env,
        spec,
        move |instance: &KnownInstance, request: &RunRequest, progress, cancel| {
            let plan = plan_of(&planning, instance, request, progress, cancel);
            then(plan, |plan| {
                lists(instance, &profile_of(&plan), progress, cancel)
                    .map(|lists| planned(&plan, request.restage, lists.digest))
            })
        },
        move |instance: &KnownInstance, request: RunRequest, start: StartPlan, progress, cancel| {
            let plan = plan_of(&running, instance, &request, progress, cancel);
            then(plan, |plan| {
                let programs = match running.programs() {
                    Ok(programs) => programs,
                    Err(failure) => return Outcome::Failed(failure),
                };
                let prepare = PrepareRequest {
                    instance: instance.folder.clone(),
                    profile: Some(start.profile.clone()),
                    staging: staging(&plan, request.restage).0,
                    place: plan.via_proton,
                    back_up_saves: false,
                };
                let program = session::program(&plan.entry, &plan);
                let ran = around(&prepare, progress, cancel, |progress| {
                    let mut line = |line: &str| {
                        progress.part(Part {
                            text: line,
                            json: &json!({ "line": line }).to_string(),
                        });
                    };
                    programs.run(&program, &mut line, cancel)
                });
                then(ran, |(around, ended)| {
                    let exit_code = match ended {
                        Outcome::Completed(code) => Some(code),
                        Outcome::Cancelled => None,
                        Outcome::Failed(failure) => return Outcome::Failed(failure),
                    };
                    Outcome::Completed(ProgramRan {
                        program: plan.entry,
                        profile: start.profile,
                        exit_code,
                        around,
                    })
                })
            })
        },
        ran_text,
        ran_verdict,
    )
}
