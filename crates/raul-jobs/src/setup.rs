// SPDX-License-Identifier: GPL-3.0-only

//! The setup of a new Instance in one run: `raul setup`. The steps, their order and the journal that a stopped run goes
//! on from are those of `raul_core::setup` and `raul_core::journal`; what is here is the plan, the words, and the lock
//! of an Instance that is not there yet when the run begins.

mod plan;
mod run;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{Failure, Outcome};
use nvmod_api::run::nv_rs_runs;
use nvmod_instance::{Game, game_of, values};
use raul_core::setup::{Request, Ttw, start};
use raul_job::{Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::engine::EngineName;
use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::instance::{WITH_PATHS, names_instance};
use crate::on_instance::{MakesInstance, on_new_instance};
use crate::sort::source::Source;
use crate::ttw::only_copy;

/// What `setup` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "one for each switch of the command line"
)]
pub(crate) struct SetupRequest {
    /// The name of the Instance to set up. Without it, the current Instance.
    pub instance: Option<String>,
    /// The folder where a new Instance goes, which is added to the settings. Without it, the settings know the Instance.
    pub folder: Option<PathBuf>,
    /// The folder of the copy of the game that the Instance is for, New Vegas or Fallout 3. It is only read. A new setup
    /// needs it.
    pub game: Option<PathBuf>,
    /// The folder of a Mod Organizer 2 instance to import, instead of making an empty Instance. It is only read.
    pub mo2: Option<PathBuf>,
    /// The name of the Profile to make, or of the Profile of Mod Organizer 2 to import. Without it, `Default`, or the
    /// Profile that is selected there.
    pub profile: Option<String>,
    /// The package of Tale of Two Wastelands to install: the `.mpi` file, or the download that holds it.
    pub package: Option<PathBuf>,
    /// The Fallout 3 folder for the package. Without it, the one copy that this machine has.
    pub fallout3: Option<PathBuf>,
    /// An archive or a folder to install as a mod. Give it once for each mod, in the order of the installs: a later one
    /// goes above an earlier one.
    #[serde(rename = "mod")]
    pub mods: Vec<PathBuf>,
    /// A JSON file with the answers to the questions of the installers.
    pub answers: Option<PathBuf>,
    /// The engine that plays the Instance: `nv-rs`, or `original`, the game's own. Without it, `nv-rs` for New Vegas and
    /// `original` for Fallout 3, which `nv-rs` does not play.
    pub engine: Option<EngineName>,
    /// Sort the Load order of an imported Instance too. Without it, the order of Mod Organizer 2 stays.
    pub sort: bool,
    /// Copy every file instead of making hard links.
    pub copy: bool,
    /// A masterlist file to sort and to check with. Without it, the one that this Raul pins, downloaded when it is not here
    /// yet.
    pub masterlist: Option<PathBuf>,
    /// A catalogue file of script extender plugins for the check at the end, instead of the built-in one.
    pub catalog: Option<PathBuf>,
    /// Go on with the setup of this Instance that stopped, with the step that is next.
    pub resume: bool,
    /// Remove what a setup that stopped has made, the whole Instance, to start again.
    pub restart: bool,
}

names_instance!(SetupRequest);

impl MakesInstance for SetupRequest {
    fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    fn game(&self) -> Option<&Path> {
        self.game.as_deref()
    }

    fn begins(&self) -> bool {
        !(self.resume || self.restart)
    }
}

/// Whether a setup that did not end left an Instance to go on with: a step has ended, or another command works in it. What
/// a first step that was cut off left is not one, and the message says to delete it.
fn stays(env: &Env, instance: &KnownInstance) -> bool {
    let folder = &instance.folder;
    start::is_made(folder)
        && (start::journal(folder).is_ok_and(|journal| !journal.finished().is_empty())
            || env.lock(folder, "setup").is_err())
}

/// A step of the setup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct StepEnded {
    /// The step: `init`, `import-mo2`, `profile`, `target`, `ttw`, `mod:<file name>`, `stage`, `sort`, `stamp` or
    /// `verify`.
    pub step: String,
    /// What it does.
    pub what: String,
    /// How it ended.
    pub state: StepState,
}

/// How a step ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum StepState {
    /// It ran to its end.
    Done,
    /// An earlier run had done it.
    DoneBefore,
    /// It is not needed: an imported Instance keeps its Load order.
    NotNeeded,
    /// It ran, and the Instance does not pass. Only the check at the end can end so.
    Failed,
}

/// Something that the check of the finished Instance found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct SetupFinding {
    /// The stable identifier of the finding.
    pub code: String,
    /// How serious it is: `info`, `warning` or `error`.
    pub severity: String,
    /// What it is about: a file, a mod or a plugin.
    pub subject: String,
    /// What was found.
    pub message: String,
}

/// What `setup` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct SetupOutcome {
    /// The Instance.
    pub instance: String,
    /// Its folder.
    pub folder: PathBuf,
    /// Its Profile. None when the Instance was removed.
    pub profile: Option<String>,
    /// Whether the Instance was removed, for a setup to start again.
    pub removed: bool,
    /// The steps, in their order. Empty when the Instance was removed.
    pub steps: Vec<StepEnded>,
    /// Whether the finished Instance passes the check. None when the Instance was removed.
    pub verified: Option<bool>,
    /// What the check found.
    pub findings: Vec<SetupFinding>,
    /// What the steps did beside their own work, such as an add-on of Raul that was added.
    pub notes: Vec<String>,
}

/// What a request asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asked {
    /// A new setup. The masterlist is empty when none was named.
    New(Box<Request>),
    /// To go on with one.
    Resume,
    /// To remove one.
    Restart,
}

/// The command that goes on with the setup of `instance`, or removes it.
fn command(instance: &KnownInstance, option: &str) -> String {
    format!("`raul setup --instance {} --{option}`", instance.name)
}

/// `path` from the root of the disk: the journal keeps it, and a later run may be started in another folder.
fn absolute(path: &Path) -> Result<PathBuf, Failure> {
    std::path::absolute(path)
        .map_err(|error| Failure::refused(format!("{}: {error}", path.display())))
}

/// What `request` asks for, as the steps take it, with absolute paths.
///
/// # Errors
///
/// The options do not go together, or something is not named that nobody can guess.
fn asked(env: &Env, instance: &KnownInstance, request: &SetupRequest) -> Result<Asked, Failure> {
    if request.resume || request.restart {
        let alone = SetupRequest {
            instance: request.instance.clone(),
            resume: request.resume,
            restart: request.restart,
            ..SetupRequest::default()
        };
        return match (request.resume, request.restart) {
            _ if *request != alone => Err(Failure::invalid(
                "--resume and --restart take the Instance and nothing else: the setup that stopped knows what it was asked",
            )),
            (true, true) => Err(Failure::invalid(
                "--resume goes on with a setup and --restart removes it; give one of them",
            )),
            (true, _) => Ok(Asked::Resume),
            _ => Ok(Asked::Restart),
        };
    }
    let Some(game) = &request.game else {
        return Err(Failure::invalid(format!(
            "say which copy of the game the Instance is for with --game <folder> (`raul game find` lists them). {} goes on \
             with a setup that stopped",
            command(instance, "resume")
        )));
    };
    let base = absolute(game)?;
    let game = game_of(&base);
    let on_nv_rs = nv_rs_runs(game).is_ok();
    let engine = match request.engine {
        Some(EngineName::NvRs) if !on_nv_rs => {
            return Err(Failure::refused(format!(
                "nv-rs does not play {}, and {} is a copy of it. Leave --engine out, or give --engine original; nothing was \
                 changed",
                values(game).name,
                base.display()
            )));
        }
        None | Some(EngineName::NvRs) => on_nv_rs,
        Some(EngineName::Original) => false,
        Some(EngineName::NvEngine) => {
            return Err(Failure::refused(
                "a setup makes an Instance for `nv-rs` or `original`; choose `nvengine` afterwards with `raul engine use \
                 nvengine`",
            ));
        }
    };
    if request.package.is_some() && game != Game::NewVegas {
        return Err(Failure::invalid(format!(
            "Tale of Two Wastelands is played in {}: give its folder with --game, and the one of {} with --fallout3. {} \
             is a copy of {1}",
            values(Game::NewVegas).name,
            values(Game::Fallout3).name,
            base.display()
        )));
    }
    let full = |path: &Option<PathBuf>| path.as_deref().map(absolute).transpose();
    let ttw = match (&request.package, &request.fallout3) {
        (None, None) => None,
        (None, Some(_)) => {
            return Err(Failure::invalid(
                "--fallout3 is for the package of Tale of Two Wastelands; name it with --package <file>",
            ));
        }
        (Some(package), named) => Some(Ttw {
            fallout3: match named {
                Some(folder) => absolute(folder)?,
                None => only_copy(env, Game::Fallout3, "--fallout3")?,
            },
            newvegas: None,
            package: Some(absolute(package)?),
            resume: false,
            timeout: None,
        }),
    };
    Ok(Asked::New(Box::new(Request {
        base,
        instance: instance.folder.clone(),
        masterlist: full(&request.masterlist)?.unwrap_or_default(),
        profile: request.profile.clone(),
        import_mo2: full(&request.mo2)?,
        copy: request.copy,
        engine,
        ttw,
        mods: request
            .mods
            .iter()
            .map(|one| absolute(one))
            .collect::<Result<_, _>>()?,
        answers: full(&request.answers)?,
        sort: request.sort,
        catalog: full(&request.catalog)?,
        done: Vec::new(),
    })))
}

const HELP: &str = "Makes an Instance that is ready to play in one run, from a copy of New Vegas or of Fallout 3 (--game), \
which is only read; the program in the folder says which game it is. In this order it makes the Instance and its first Profile, or imports a Profile of Mod Organizer 2 (--mo2), \
installs Tale of Two Wastelands (--package), installs mods (--mod, once for each), prepares the mods of the Profile, sorts the Load \
order and checks the result. A new Instance needs a name and a folder, which must not exist yet: --instance main --folder \
<folder>. It is added to the settings and becomes the current one; when the first step does not end, it is taken out again. \
Without --folder it is the one that the settings give for the name, or the current one. The command first reads \
everything it was given, shows what it will do and asks; --yes does not ask and --dry-run only shows. A run that stops or \
fails keeps what it made: --resume goes on with the step that is next, and --restart removes the Instance. --restart \
refuses when something in the Instance was changed since, and it never touches the game or Mod Organizer 2. The exit code \
is 0 when the Instance is ready, 2 when it was refused before anything changed, 3 when the Instance does not pass the \
check at the end, 4 when a step failed or the run was stopped, and 5 when the options do not go together.";

/// `setup`, with the masterlist from `source`.
fn setup_with(env: &Env, source: &Source) -> Result<Arc<dyn Job>, SpecError> {
    let mut spec = JobSpec::of::<SetupRequest, SetupOutcome>(
        &["setup"],
        "Set up an Instance that is ready to play, in one run.",
        HELP,
        "setup-pipeline",
    );
    for path in [
        "folder",
        "game",
        "mo2",
        "package",
        "fallout3",
        "mod",
        "answers",
        "masterlist",
        "catalog",
    ] {
        spec = spec.path_param(path);
    }
    let spec = spec.faces(WITH_PATHS).changes(true).finish()?;
    let (planning, planned_with) = (env.clone(), source.clone());
    let (running, run_with) = (env.clone(), source.clone());
    on_new_instance(
        env,
        spec,
        stays,
        move |instance, request: &SetupRequest, progress, cancel| match asked(
            &planning, instance, request,
        ) {
            Ok(asked) => plan::plan(&planned_with, instance, asked, progress, cancel),
            Err(failure) => Outcome::Failed(failure),
        },
        move |instance, _request: SetupRequest, plan: plan::SetupPlan, progress, cancel| {
            run::run(&running, &run_with, instance, plan, progress, cancel)
        },
        run::text,
        |done| match done.verified {
            Some(false) => Verdict::Unverified,
            _ => Verdict::Clean,
        },
    )
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new().job(setup_with(env, &Source::of(env))?))
}
