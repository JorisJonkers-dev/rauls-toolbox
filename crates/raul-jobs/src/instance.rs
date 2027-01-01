// SPDX-License-Identifier: GPL-3.0-only

//! Instances: `raul instance`. The packages add `undo` and `trash` to the group.
//!
//! The first half of this file is what the jobs over `nvmod-api` of the mod manager share: how one that changes an
//! Instance becomes a plan and an apply ([`changing`]), what it returns ([`Changed`]), and how one that only reads is
//! run ([`reading`]). Both carry the job over with [`carry`]. The rules stay in `nvmod-api`; nothing here decides
//! anything about a Mod.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Outcome, ProgressSink};
use nvmod_api::import_mo2::{ImportOutput, ImportRequest, PlanOutput, Report};
use nvmod_api::init::CreateRequest;
use nvmod_api::{JobError, Progress};
use nvmod_instance::{Game, NvmodInstance, is_new_vegas, new_vegas, values};
use raul_job::{Entry, Face, Faces, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::nvmod::carry;
use crate::on_instance::{MakesInstance, NamesInstance, is_there, on_instance, on_new_instance};
use crate::packages::size;

/// How a job of `nvmod-api` ends.
pub(crate) type Ran<T> = Result<nvmod_api::Outcome<T>, JobError>;

/// A count and its noun, with the plural when the count is not one: "1 mod", "2 mods", "2 entries".
/// A noun that ends in a consonant and `y` takes `ies`; any other takes `s`. A count that does not
/// fit a `usize` counts as the largest one.
pub(crate) fn plural(count: impl TryInto<usize>, noun: &str) -> String {
    let count = count.try_into().unwrap_or(usize::MAX);
    if count == 1 {
        return format!("{count} {noun}");
    }
    let mut word = noun.to_owned();
    if word.ends_with('y')
        && word[..word.len() - 1]
            .chars()
            .last()
            .is_some_and(|c| c.is_ascii_alphabetic() && !"aeiou".contains(c))
    {
        word.pop();
        word.push_str("ies");
    } else {
        word.push('s');
    }
    format!("{count} {word}")
}

/// A report of `nvmod-api` as JSON.
pub(crate) fn json<T: Serialize>(report: &T) -> Value {
    serde_json::to_value(report).unwrap_or(Value::Null)
}

/// The game of `instance`. One that cannot be opened is left to the job, which has its own words for it.
pub(crate) fn game_of_instance(instance: &KnownInstance) -> Game {
    NvmodInstance::open_read_only(&instance.folder)
        .map_or(Game::NewVegas, |opened| opened.game().game)
}

/// The command that takes back the last change to an Instance.
pub(crate) const UNDO: &str = "raul instance undo";

/// What a report of a change says to a person: which Profile it was for, what changed (or would) one line each,
/// and whether one undo takes it back.
pub(crate) struct Shown {
    /// The Profile, when the change is to one.
    pub profile: Option<String>,
    /// What changes, one line each. No line when there is nothing to change.
    pub lines: Vec<String>,
    /// Whether the change was written to the journal of the Instance.
    pub undo: bool,
}

/// What a job that changes an Instance did.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Changed {
    /// The Profile that was changed, when the change was to one.
    pub profile: Option<String>,
    /// What was changed, one line each. Empty when there was nothing to change.
    pub changes: Vec<String>,
    /// Whether the change is in the journal of the Instance, so that one undo takes it back.
    pub undo: bool,
    /// The whole report of the change, as the rules of the mod manager return it.
    pub report: Value,
}

impl Changed {
    /// The outcome of a change that `shown` describes and `report` is the report of.
    pub(crate) fn of<T: Serialize>(shown: Shown, report: &T) -> Self {
        Self {
            profile: shown.profile,
            changes: shown.lines,
            undo: shown.undo,
            report: json(report),
        }
    }

    /// The outcome as text: what was done, the first line first and the rest under it, and how to take it back.
    pub(crate) fn text(&self) -> String {
        if self.changes.is_empty() {
            return "nothing to change".to_owned();
        }
        let mut lines: Vec<String> = self
            .changes
            .iter()
            .enumerate()
            .map(|(at, line)| {
                if at == 0 {
                    format!("done: {line}")
                } else {
                    format!("  {line}")
                }
            })
            .collect();
        if self.undo {
            lines.push(format!("undo with `{UNDO}`"));
        }
        lines.join("\n")
    }
}

/// A job that changes an Instance through a job of `nvmod-api` that has a dry run. The plan is the dry run: its
/// lines are what `show` says of the report, and its data is the report, so a plan made before something else
/// changed the Instance is refused. The apply is the same call without the dry run.
///
/// `run` gets the folder of the Instance, the request, and whether this is the dry run.
///
/// # Errors
///
/// Fails when the spec does not fit a job on an Instance (see [`on_instance()`]).
pub(crate) fn changing<R, T>(
    env: &Env,
    spec: JobSpec,
    run: fn(&Path, &R, bool, &mut dyn Progress, &CancelToken) -> Ran<T>,
    show: fn(&T) -> Shown,
) -> Result<Arc<dyn Job>, SpecError>
where
    R: NamesInstance + DeserializeOwned + 'static,
    T: Serialize + 'static,
{
    on_instance(
        env,
        spec,
        move |instance: &KnownInstance, request: &R, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| run(&instance.folder, request, true, progress, cancel),
                |report| Planned {
                    changes: show(&report).lines,
                    data: json(&report),
                },
            )
        },
        move |instance: &KnownInstance, request: R, _found: Value, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| run(&instance.folder, &request, false, progress, cancel),
                |report| Changed::of(show(&report), &report),
            )
        },
        Changed::text,
        |_| Verdict::Clean,
    )
}

/// A job that only reads an Instance through a job of `nvmod-api`. It takes no lock. `run` gets the folder of the
/// Instance and the request, and `outcome` makes the outcome out of the request and what it read.
pub(crate) fn reading<R, T, O>(
    env: &Env,
    spec: JobSpec,
    run: fn(&Path, &R, &mut dyn Progress, &CancelToken) -> Ran<T>,
    outcome: fn(&R, T) -> O,
    text: fn(&O) -> String,
    verdict: fn(&O) -> Verdict,
) -> Arc<dyn Job>
where
    R: NamesInstance + DeserializeOwned + 'static,
    T: 'static,
    O: Serialize + 'static,
{
    let env = env.clone();
    Arc::new(Entry::new(
        spec,
        move |request: R, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            let folder = match env.resolve_instance(request.instance()) {
                Ok(instance) => instance.folder.clone(),
                Err(failure) => return Outcome::Failed(failure),
            };
            carry(
                progress,
                cancel,
                |progress, cancel| run(&folder, &request, progress, cancel),
                |read| outcome(&request, read),
            )
        },
        text,
        verdict,
    ))
}

/// Says that each of these request types names its Instance in the field `instance`.
macro_rules! names_instance {
    ($($request:ty),+ $(,)?) => {
        $(impl $crate::on_instance::NamesInstance for $request {
            fn instance(&self) -> Option<&str> {
                self.instance.as_deref()
            }
        })+
    };
}
pub(crate) use names_instance;

/// A verdict for an outcome that is never a problem.
pub(crate) fn clean<O>(_: &O) -> Verdict {
    Verdict::Clean
}

/// The faces that may pass a path: the command line and the window. A tool server never gets a path.
pub(crate) const WITH_PATHS: Faces = Faces::only(Face::Cli).with(Face::Window);

/// What `instance init` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InitRequest {
    /// The name of the Instance to make. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The folder where a new Instance goes, which is added to the settings. Without it, the settings know the Instance.
    #[serde(default)]
    pub folder: Option<PathBuf>,
    /// The folder of the copy of the game that the Instance is for. It is only read.
    pub game: PathBuf,
}

/// The Instance that `instance init` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct InstanceMade {
    /// The name of the Instance.
    pub name: String,
    /// The folder of the Instance.
    pub folder: PathBuf,
    /// The store the copy of the game came from.
    pub storefront: String,
    /// The folder of the copy of the game.
    pub game: PathBuf,
    /// The game that it is a copy of. Left out for New Vegas.
    #[serde(default = "new_vegas", skip_serializing_if = "is_new_vegas")]
    pub of_game: Game,
}

/// What `instance import-mo2` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportMo2Request {
    /// The name of the Instance to make. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The folder where a new Instance goes, which is added to the settings. Without it, the settings know the Instance.
    #[serde(default)]
    pub folder: Option<PathBuf>,
    /// The folder of the Mod Organizer 2 instance. It is only read.
    pub mo2: PathBuf,
    /// The folder of the copy of the game that the new Instance is for. It is only read.
    pub game: PathBuf,
    /// The Profile of Mod Organizer 2 to import. Without it, the one that is selected there, or the only one.
    #[serde(default)]
    pub profile: Option<String>,
    /// Copy every file instead of making hard links.
    #[serde(default)]
    pub copy: bool,
}

names_instance!(InitRequest, ImportMo2Request);

impl MakesInstance for InitRequest {
    fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    fn game(&self) -> Option<&Path> {
        Some(&self.game)
    }
}

impl MakesInstance for ImportMo2Request {
    fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    fn game(&self) -> Option<&Path> {
        Some(&self.game)
    }
}

/// Something that the import does not bring over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ImportFinding {
    /// The stable identifier of the finding.
    pub code: String,
    /// How serious it is: `info` or `warning`.
    pub severity: String,
    /// What it is about: a file, a Mod or a plugin.
    pub subject: String,
    /// What was found.
    pub message: String,
}

/// What `instance import-mo2` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Mo2Imported {
    /// The name of the new Instance.
    pub name: String,
    /// The folder of the new Instance.
    pub folder: PathBuf,
    /// The Profile that was imported.
    pub profile: String,
    /// How many Mod folders were brought over.
    pub mods: u64,
    /// The enabled Mods, the highest priority first.
    pub enabled_mods: Vec<String>,
    /// Every plugin, in the Load order.
    pub load_order: Vec<String>,
    /// How many files are hard links to the files of Mod Organizer 2.
    pub linked: u64,
    /// How many files were copied.
    pub copied: u64,
    /// What was left out.
    pub findings: Vec<ImportFinding>,
}

fn create_request(instance: &KnownInstance, request: &InitRequest) -> CreateRequest {
    CreateRequest {
        instance: instance.folder.clone(),
        base: request.game.clone(),
    }
}

/// The copy of `game` in words. New Vegas is "the game", as it was when Raul knew no other.
fn copy_of(game: Game) -> String {
    let named = if is_new_vegas(&game) {
        "the game"
    } else {
        values(game).name
    };
    format!("copy of {named}")
}

/// What `instance init` would do.
pub(crate) fn init_line(instance: &KnownInstance, found: &nvmod_api::init::PlanOutput) -> String {
    format!(
        "make the Instance `{}` in {} for the {} {} in {}",
        instance.name,
        found.instance.display(),
        found.storefront,
        copy_of(found.game),
        found.base.display()
    )
}

fn made_text(made: &InstanceMade) -> String {
    format!(
        "made the Instance `{}` in {} for the {} {} in {}\nnext: `raul profile create`",
        made.name,
        made.folder.display(),
        made.storefront,
        copy_of(made.of_game),
        made.game.display()
    )
}

const INIT_HELP: &str = "Makes an Instance: the folder that holds the Mods and the Profiles for one copy of the game. \
A new one needs a name and a folder, which must not exist yet: --instance main --folder <folder>. It is added to the \
settings and becomes the current Instance. Without --folder the command makes the Instance that the settings give for the \
name, or the current one. --game is the folder of a Steam or GOG copy of New Vegas or of Fallout 3; the program in it says \
which game the Instance is for, and it is only read, never changed. The command shows what it \
would make and asks first; --yes does not ask and --dry-run only shows. Exit code 2 when the folders do not allow it: \
nothing was written then.";

/// `instance init`: make an Instance for a copy of the game.
fn init(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<InitRequest, InstanceMade>(
        &["instance", "init"],
        "Make an Instance for a copy of the game.",
        INIT_HELP,
        "profiles",
    )
    .path_param("folder")
    .path_param("game")
    .faces(WITH_PATHS)
    .changes(true)
    .finish()?;
    on_new_instance(
        env,
        spec,
        is_there,
        |instance, request: &InitRequest, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| {
                    nvmod_api::init::plan(&create_request(instance, request), progress, cancel)
                },
                |found| Planned {
                    changes: vec![init_line(instance, &found)],
                    data: json(&found),
                },
            )
        },
        |instance, request: InitRequest, _found: Value, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| {
                    nvmod_api::init::create(&create_request(instance, &request), progress, cancel)
                },
                |made| InstanceMade {
                    name: instance.name.clone(),
                    folder: made.instance,
                    storefront: made.storefront,
                    game: made.base,
                    of_game: made.game,
                },
            )
        },
        made_text,
        clean,
    )
}

fn finding(found: &nvmod_api::import_mo2::Finding) -> ImportFinding {
    ImportFinding {
        code: found.code.to_owned(),
        severity: found.severity.as_str().to_owned(),
        subject: found.subject.clone(),
        message: found.message.clone(),
    }
}

fn imported(instance: &KnownInstance, report: Report) -> Mo2Imported {
    Mo2Imported {
        name: instance.name.clone(),
        folder: instance.folder.clone(),
        profile: report.profile,
        mods: report.mods as u64,
        enabled_mods: report.enabled_mods,
        load_order: report.load_order,
        linked: report.linked as u64,
        copied: report.copied as u64,
        findings: report.unmapped.iter().map(finding).collect(),
    }
}

/// What the import leaves out, or does in another way, one line each.
fn left_out(found: &[ImportFinding]) -> impl Iterator<Item = String> + '_ {
    found.iter().map(|found| {
        format!(
            "[{}] {}: {} ({})",
            found.severity, found.subject, found.message, found.code
        )
    })
}

fn imported_text(done: &Mo2Imported) -> String {
    let mut lines = vec![format!(
        "imported the Profile `{}` into the Instance `{}` in {}: {}, {} enabled, {} in the Load \
         order ({}, {} copied)",
        done.profile,
        done.name,
        done.folder.display(),
        plural(done.mods, "Mod folder"),
        done.enabled_mods.len(),
        plural(done.load_order.len(), "plugin"),
        plural(done.linked, "hard link"),
        done.copied
    )];
    lines.extend(left_out(&done.findings).map(|line| format!("  {line}")));
    lines.join("\n")
}

/// How many contradictions a refusal names.
const CONTRADICTIONS: usize = 8;

/// Why nothing is imported: `found` is where the files of the Profile contradict each other.
pub(crate) fn contradicts(found: &[nvmod_api::import_mo2::Finding]) -> JobError {
    let mut named: Vec<String> = found
        .iter()
        .take(CONTRADICTIONS)
        .map(|one| format!("{}: {} ({})", one.subject, one.message, one.code))
        .collect();
    if found.len() > CONTRADICTIONS {
        named.push(format!("and {} more", found.len() - CONTRADICTIONS));
    }
    JobError::new(
        nvmod_api::ErrorKind::Refused,
        "instance.import-mo2",
        format!(
            "the files of the Profile contradict each other, so nothing was written; open it in Mod Organizer 2 and refresh \
             the lists: {}",
            named.join("; ")
        ),
    )
}

/// What the import would do, one line each.
pub(crate) fn import_lines(
    instance: &KnownInstance,
    request: &ImportMo2Request,
    folders: &nvmod_api::init::PlanOutput,
    plan: &nvmod_api::import_mo2::Plan,
) -> Vec<String> {
    let mut lines = vec![
        format!(
            "import the Profile `{}` of the Mod Organizer 2 instance in {} into a new Instance `{}` in {}, for the {} \
             {} in {}",
            plan.profile,
            request.mo2.display(),
            instance.name,
            folders.instance.display(),
            folders.storefront,
            copy_of(folders.game),
            folders.base.display(),
        ),
        format!(
            "bring over {} with {}, {} ({})",
            plural(plan.mods.len(), "Mod folder"),
            plural(plan.files, "file"),
            size(plan.bytes),
            if request.copy {
                "every file is copied"
            } else {
                "hard links where the disk allows it"
            }
        ),
        format!(
            "the Mod list has {}, {} enabled; the Load order has {}, {} active",
            plural(plan.listed_mods, "Mod"),
            plan.enabled_mods.len(),
            plural(plan.load_order.len(), "plugin"),
            plan.plugins.len()
        ),
    ];
    let findings: Vec<ImportFinding> = plan.unmapped.iter().map(finding).collect();
    lines.extend(left_out(&findings));
    lines
}

const IMPORT_HELP: &str = "Makes an Instance from one Profile of a Mod Organizer 2 instance: its Mods, its Mod list \
and its Load order. The Mod Organizer 2 instance (--mo2) and the copy of the game (--game) are only read, and must be of the same game, New Vegas or Fallout 3. A new Instance \
needs a name and a folder: --instance main --folder <folder>. It is added to the settings and becomes the current one. \
Without --folder it is the one that the settings give for the name, or the current one. The folder must not exist yet and \
must not lie inside the Mod Organizer 2 instance. Files become hard links where the disk allows it, and \
copies otherwise or with --copy. The command first reads the Profile and shows what it would bring over and what not, \
and asks; --yes does not ask and --dry-run only shows. Exit code 2 when the files of the Profile contradict each other, \
which the command names before it asks, or when the folders do not allow it; nothing was written in both cases. \
`raul doctor --mo2` looks at the folder first, and finds more.";

fn import_request(instance: &KnownInstance, request: &ImportMo2Request) -> ImportRequest {
    ImportRequest {
        mo2: request.mo2.clone(),
        instance: instance.folder.clone(),
        base: request.game.clone(),
        profile: request.profile.clone(),
        copy_only: request.copy,
    }
}

/// `instance import-mo2`: make an Instance from a Profile of Mod Organizer 2.
fn import_mo2(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ImportMo2Request, Mo2Imported>(
        &["instance", "import-mo2"],
        "Make an Instance from a Profile of Mod Organizer 2.",
        IMPORT_HELP,
        "mo2-import",
    )
    .path_param("folder")
    .path_param("mo2")
    .path_param("game")
    .faces(WITH_PATHS)
    .changes(true)
    .finish()?;
    on_new_instance(
        env,
        spec,
        is_there,
        |instance, request: &ImportMo2Request, progress, cancel| {
            let import = import_request(instance, request);
            carry(
                progress,
                cancel,
                |progress, cancel| match nvmod_api::import_mo2::plan(&import, progress, cancel)? {
                    nvmod_api::Outcome::Done(PlanOutput::Ready { folders, plan }) => {
                        Ok(nvmod_api::Outcome::Done((folders, plan)))
                    }
                    nvmod_api::Outcome::Done(PlanOutput::Disagreements(found)) => {
                        Err(contradicts(&found))
                    }
                    nvmod_api::Outcome::Cancelled => Ok(nvmod_api::Outcome::Cancelled),
                },
                |(folders, plan)| Planned {
                    changes: import_lines(instance, request, &folders, &plan),
                    data: json(&(folders, plan)),
                },
            )
        },
        |instance, request: ImportMo2Request, _found: Value, progress, cancel| {
            let import = import_request(instance, &request);
            carry(
                progress,
                cancel,
                |progress, cancel| match nvmod_api::import_mo2::import(&import, progress, cancel)? {
                    nvmod_api::Outcome::Done(ImportOutput::Imported(report)) => {
                        Ok(nvmod_api::Outcome::Done(report))
                    }
                    nvmod_api::Outcome::Done(ImportOutput::Disagreements(found)) => {
                        Err(contradicts(&found))
                    }
                    nvmod_api::Outcome::Cancelled => Ok(nvmod_api::Outcome::Cancelled),
                },
                |report| imported(instance, report),
            )
        },
        imported_text,
        clean,
    )
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(
            &["instance"],
            "Make or import an Instance, and undo changes to it.",
        )
        .job(init(env)?)
        .job(import_mo2(env)?))
}

#[cfg(test)]
pub(crate) mod tests {
    //! A made-up Instance on disk for the tests of the jobs of the mod manager, and the tests of `raul instance`.

    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    use nvbase_jobs::{CancelToken, Failure, FailureKind, NoProgress, Outcome};
    use nvmod_testkit::{BaseBuilder, Mo2Builder, ModSpec, snapshot};
    use raul_core::instance_lock::stop::Holding;
    use raul_job::{Done, ExitCode, Job, Plan, Verdict};
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn a_count_and_its_noun_take_the_right_plural() {
        assert_eq!(plural(0, "mod"), "0 mods");
        assert_eq!(plural(1, "mod"), "1 mod");
        assert_eq!(plural(2, "mod"), "2 mods");
        assert_eq!(plural(0, "entry"), "0 entries");
        assert_eq!(plural(1, "entry"), "1 entry");
        assert_eq!(plural(2, "entry"), "2 entries");
        assert_eq!(plural(2, "copy"), "2 copies");
        assert_eq!(plural(2, "library"), "2 libraries");
        assert_eq!(plural(2, "day"), "2 days");
        assert_eq!(plural(2, "Mod folder"), "2 Mod folders");
    }
    use crate::seams::{Held, InstanceLocks};

    /// Locks in memory: one holder for each folder.
    #[derive(Debug, Default)]
    struct Locks(Arc<Mutex<Vec<PathBuf>>>);

    struct Guard(Arc<Mutex<Vec<PathBuf>>>, PathBuf);

    impl Drop for Guard {
        fn drop(&mut self) {
            self.0.lock().unwrap().retain(|held| *held != self.1);
        }
    }

    impl InstanceLocks for Locks {
        fn lock(&self, folder: &Path, _command: &str) -> Result<Box<dyn Held>, Failure> {
            let mut held = self.0.lock().unwrap();
            if held.iter().any(|other| other == folder) {
                return Err(Failure::refused("the Instance is in use"));
            }
            held.push(folder.to_owned());
            Ok(Box::new(Guard(Arc::clone(&self.0), folder.to_owned())))
        }

        fn holding(&self, folder: &Path) -> Result<Option<Holding>, Failure> {
            let is_held = self.0.lock().unwrap().iter().any(|held| held == folder);
            Ok(is_held.then(|| held_by(0, "test")))
        }
    }

    /// The holder that made-up locks tell of.
    pub(crate) fn held_by(pid: u32, command: &str) -> Holding {
        Holding {
            pid,
            mark: "early".to_owned(),
            command: command.to_owned(),
            since: 1,
        }
    }

    /// A made-up copy of the game, a made-up Mod Organizer 2 instance, and the settings of a machine that knows two
    /// Instances: `main`, the current one, and `second`.
    pub(crate) struct World {
        temp: tempfile::TempDir,
        /// What the jobs are built for.
        pub env: Env,
    }

    /// What Mod Organizer 2 calls `game` in the made-up instances. That of New Vegas is one of Tale of Two Wastelands.
    fn name_in_organizer(game: Game) -> &'static str {
        match game {
            Game::NewVegas => "TTW",
            Game::Fallout3 => "Fallout 3",
        }
    }

    impl World {
        /// A machine whose Instances do not exist yet. The game is a Steam copy of New Vegas in `game`.
        pub fn empty() -> Self {
            Self::empty_of(Game::NewVegas)
        }

        /// [`World::empty`] with a copy of `game`.
        pub fn empty_of(game: Game) -> Self {
            let temp = tempfile::tempdir().unwrap();
            // A folder with a short name of its own: the temporary folder may be a link, and a job says the real path.
            let root = temp.path().canonicalize().unwrap();
            BaseBuilder::steam().of(game).write(&root.join("game"));
            let known = |name: &str| KnownInstance {
                name: name.to_owned(),
                folder: root.join("instances").join(name),
            };
            let env = Env {
                instances: vec![known("main"), known("second")],
                current_instance: Some("main".to_owned()),
                locks: Some(Arc::new(Locks::default())),
                ..Env::default()
            };
            Self { temp, env }
        }

        /// A machine with the Instance `main`, imported from a made-up Mod Organizer 2 instance. Its Profile `Default`
        /// lists the Mods `Alpha` (enabled, the highest priority), `Beta` (enabled) and `Gamma` (disabled). `Alpha` and
        /// `Beta` both have `textures/shared.txt`; each Mod has a plugin of its own name.
        pub fn new() -> Self {
            Self::of(Game::NewVegas)
        }

        /// [`World::new`] with an Instance of `game`.
        pub fn of(game: Game) -> Self {
            let world = Self::empty_of(game);
            let values = nvmod_instance::values(game);
            let a_mod = |name: &str| {
                ModSpec::new(name)
                    .file(&format!("{name}.esp"), b"made up")
                    .file(&format!("textures/{}.txt", name.to_lowercase()), b"own")
            };
            Mo2Builder::new(&world.game())
                .game_name(name_in_organizer(game))
                .mod_dir(a_mod("Alpha").file("textures/shared.txt", b"from alpha"))
                .mod_dir(a_mod("Beta").file("textures/shared.txt", b"from beta"))
                .mod_dir(a_mod("Gamma"))
                .profile(
                    "Default",
                    &["+Alpha", "+Beta", "-Gamma"],
                    &[values.main_file, "Beta.esp", "Alpha.esp"],
                )
                .write(&world.root().join("mo2"));
            let request =
                json!({"mo2": world.root().join("mo2"), "game": world.game(), "copy": true});
            world.ok(&["instance", "import-mo2"], request);
            world
        }

        /// The folder everything is in.
        pub fn root(&self) -> PathBuf {
            self.temp.path().canonicalize().unwrap()
        }

        /// The folder of the copy of the game.
        pub fn game(&self) -> PathBuf {
            self.root().join("game")
        }

        /// The folder of the Instance `main`.
        pub fn folder(&self) -> PathBuf {
            self.root().join("instances/main")
        }

        /// The text of a file of the Instance `main`, with the line ends of this machine's text.
        pub fn text(&self, file: &str) -> String {
            std::fs::read_to_string(self.folder().join(file))
                .unwrap_or_default()
                .replace("\r\n", "\n")
        }

        /// Writes a file of the Instance `main`.
        pub fn write(&self, file: &str, bytes: &[u8]) {
            let path = self.folder().join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }

        /// The job at the command path `path`, from the registry of this build.
        pub fn job(&self, path: &[&str]) -> Arc<dyn Job> {
            let registry = crate::registry(&self.env).unwrap();
            let Some(job) = registry.by_path(path) else {
                panic!("no command `{}`", path.join(" "));
            };
            Arc::clone(job)
        }

        /// Runs the job at `path` as `--yes` does: plan and apply under one lock.
        pub fn run(&self, path: &[&str], request: Value) -> Outcome<Done, Failure> {
            raul_job::run_guarded(
                self.job(path).as_ref(),
                request,
                &mut NoProgress,
                &CancelToken::new(),
            )
        }

        /// Runs the job at `path`, which completes.
        pub fn ok(&self, path: &[&str], request: Value) -> Done {
            match self.run(path, request) {
                Outcome::Completed(done) => done,
                other => panic!("`{}` did not complete: {other:?}", path.join(" ")),
            }
        }

        /// Runs the job at `path`, which is refused, and returns why. Nothing in the folder of the world has changed.
        pub fn refused(&self, path: &[&str], request: Value) -> String {
            let before = snapshot(&self.root());
            let failure = match self.run(path, request) {
                Outcome::Failed(failure) => failure,
                other => panic!("`{}` was not refused: {other:?}", path.join(" ")),
            };
            assert_eq!(failure.kind, FailureKind::Refused, "{failure}");
            assert_eq!(snapshot(&self.root()), before, "a refusal changed a file");
            failure.summary
        }

        /// The plan of the job at `path`. Making it changes nothing.
        pub fn plan(&self, path: &[&str], request: Value) -> Plan {
            let before = snapshot(&self.root());
            let job = self.job(path);
            let plan = match job.plan(request, &mut NoProgress, &CancelToken::new()) {
                Outcome::Completed(plan) => plan,
                other => panic!("`{}` has no plan: {other:?}", path.join(" ")),
            };
            assert_eq!(snapshot(&self.root()), before, "a plan changed a file");
            plan
        }

        /// Why the job at `path` makes no plan. Asking for it changes nothing.
        pub fn no_plan(&self, path: &[&str], request: Value) -> String {
            let before = snapshot(&self.root());
            let failure = match self
                .job(path)
                .plan(request, &mut NoProgress, &CancelToken::new())
            {
                Outcome::Failed(failure) => failure,
                other => panic!("`{}` was not refused: {other:?}", path.join(" ")),
            };
            assert_eq!(failure.kind, FailureKind::Refused, "{failure}");
            assert_eq!(snapshot(&self.root()), before, "a refusal changed a file");
            failure.summary
        }

        /// Applies `plan` with the job at `path`.
        pub fn apply(&self, path: &[&str], plan: Plan) -> Outcome<Done, Failure> {
            self.job(path)
                .apply(plan, &mut NoProgress, &CancelToken::new())
        }

        /// Whether applying `plan` is refused because the Instance changed since the plan was made.
        pub fn out_of_date(&self, path: &[&str], plan: Plan) -> bool {
            matches!(self.apply(path, plan), Outcome::Failed(failure)
            if failure.kind == FailureKind::Refused && failure.summary.contains("the plan is out of date"))
        }
    }

    #[test]
    fn the_text_of_a_change_lists_it_and_says_how_to_undo_it() {
        let changed = |lines: &[&str], undo| Changed {
            profile: None,
            changes: lines.iter().map(|line| (*line).to_owned()).collect(),
            undo,
            report: Value::Null,
        };
        assert_eq!(changed(&[], false).text(), "nothing to change");
        assert_eq!(changed(&["one", "two"], false).text(), "done: one\n  two");
        assert_eq!(
            changed(&["one"], true).text(),
            format!("done: one\nundo with `{UNDO}`")
        );
    }

    #[test]
    fn init_shows_its_plan_and_makes_the_instance_in_the_folder_of_the_settings() {
        let world = World::empty();
        let request = json!({"game": world.game()});
        let plan = world.plan(&["instance", "init"], request);
        assert_eq!(
            plan.changes,
            [format!(
                "make the Instance `main` in {} for the Steam copy of the game in {}",
                world.folder().display(),
                world.game().display()
            )]
        );
        assert!(!world.folder().exists(), "a plan makes nothing");
        let Outcome::Completed(done) = world.apply(&["instance", "init"], plan) else {
            panic!("not applied");
        };
        assert_eq!(done.verdict, Verdict::Clean);
        assert_eq!(done.value["name"], "main");
        assert_eq!(done.value["storefront"], "Steam");
        assert!(done.text.starts_with("made the Instance `main` in "));
        assert!(done.text.ends_with("next: `raul profile create`"));
        assert!(world.folder().join("nvmod-instance.json").is_file());
        assert!(world.folder().join("mods").is_dir());
    }

    #[test]
    fn init_makes_the_named_instance_and_never_touches_the_game() {
        let world = World::empty();
        let game = snapshot(&world.game());
        let request = json!({"instance": "second", "game": world.game()});
        let done = world.ok(&["instance", "init"], request);
        assert_eq!(done.value["name"], "second");
        assert!(world.root().join("instances/second/profiles").is_dir());
        assert!(!world.folder().exists());
        assert_eq!(snapshot(&world.game()), game);
    }

    #[test]
    fn init_refuses_a_folder_that_exists_a_game_that_is_none_and_an_unknown_instance() {
        let world = World::empty();
        let init = &["instance", "init"];
        let why = world.refused(init, json!({"game": world.root().join("nothing")}));
        assert!(why.ends_with("is not a folder"), "{why}");
        let why = world.refused(init, json!({"game": world.root()}));
        assert!(why.contains("could not be recognised"), "{why}");
        let why = world.refused(init, json!({"instance": "x", "game": world.game()}));
        assert!(why.contains("no Instance is called `x`"), "{why}");
        world.ok(init, json!({"game": world.game()}));
        let why = world.refused(init, json!({"game": world.game()}));
        assert!(why.contains("already exists"), "{why}");
    }

    #[test]
    fn an_instance_of_fallout_3_is_made_and_shown_as_one_and_names_no_game_for_new_vegas() {
        for (game, of_game, copy) in [
            (Game::NewVegas, Value::Null, "Steam copy of the game"),
            (Game::Fallout3, json!("fallout3"), "Steam copy of Fallout 3"),
        ] {
            let world = World::empty_of(game);
            let before = snapshot(&world.game());
            let plan = world.plan(&["instance", "init"], json!({"game": world.game()}));
            assert!(plan.changes[0].contains(copy), "{:?}", plan.changes);
            let done = world.ok(&["instance", "init"], json!({"game": world.game()}));
            assert_eq!(done.value["of_game"], of_game);
            let file: Value = serde_json::from_str(&world.text("nvmod-instance.json")).unwrap();
            assert_eq!(file["game"], of_game, "{file}");
            world.ok(&["profile", "create"], json!({}));
            let main_file = nvmod_instance::values(game).main_file;
            let order = world.text("profiles/Default/loadorder.txt");
            assert!(order.ends_with(&format!(".\n{main_file}\n")), "{order}");
            assert_eq!(snapshot(&world.game()), before);
        }
    }

    #[test]
    fn the_schema_says_that_the_game_of_a_new_instance_can_be_missing() {
        let schema = schemars::schema_for!(InstanceMade);
        let required = schema.get("required").unwrap().as_array().unwrap();
        assert!(!required.contains(&json!("of_game")), "{required:?}");
    }

    #[test]
    fn import_mo2_of_another_game_than_the_copy_is_refused_and_names_both() {
        for (game, other) in [
            (Game::NewVegas, Game::Fallout3),
            (Game::Fallout3, Game::NewVegas),
        ] {
            let world = World::empty_of(game);
            Mo2Builder::new(&world.game())
                .game_name(name_in_organizer(other))
                .profile("Default", &[], &[nvmod_instance::values(other).main_file])
                .write(&world.root().join("mo2"));
            let request = json!({"mo2": world.root().join("mo2"), "game": world.game()});
            let why = world.refused(&["instance", "import-mo2"], request);
            for named in Game::ALL {
                assert!(why.contains(nvmod_instance::values(named).name), "{why}");
            }
        }
    }

    #[test]
    fn a_plan_of_init_is_refused_when_the_folder_was_made_since() {
        let world = World::empty();
        let init = &["instance", "init"];
        let plan = world.plan(init, json!({"game": world.game()}));
        world.ok(init, json!({"game": world.game()}));
        let before = snapshot(&world.root());
        let Outcome::Failed(failure) = world.apply(init, plan) else {
            panic!("applied");
        };
        assert_eq!(ExitCode::of_failure(failure.kind), ExitCode::Refused);
        assert!(failure.summary.contains("already exists"), "{failure}");
        assert_eq!(snapshot(&world.root()), before);
    }

    #[test]
    fn init_is_no_tool_of_an_assistant_because_it_needs_a_path() {
        let world = World::empty();
        for path in [["instance", "init"], ["instance", "import-mo2"]] {
            let job = world.job(&path);
            assert!(job.plans() && job.spec().changes);
            assert!(!job.spec().faces.contains(Face::Mcp));
        }
    }

    #[test]
    fn import_mo2_brings_over_the_mods_the_mod_list_and_the_load_order() {
        let world = World::new();
        assert_eq!(
            world.text("profiles/Default/modlist.txt"),
            "# This file was automatically generated by Mod Organizer.\n+Alpha\n+Beta\n-Gamma\n"
        );
        assert_eq!(
            world.text("profiles/Default/loadorder.txt"),
            "FalloutNV.esm\nBeta.esp\nAlpha.esp\n"
        );
        assert_eq!(world.text("mods/Beta/textures/shared.txt"), "from beta");
        let second = json!({
            "instance": "second", "mo2": world.root().join("mo2"), "game": world.game(), "profile": "Default"
        });
        let plan = world.plan(&["instance", "import-mo2"], second.clone());
        assert!(
            plan.changes[0]
                .starts_with("import the Profile `Default` of the Mod Organizer 2 instance in "),
            "{}",
            plan.changes[0]
        );
        assert_eq!(
            &plan.changes[1..3],
            [
                "bring over 3 Mod folders with 8 files, 49 bytes (hard links where the disk allows it)",
                "the Mod list has 3 Mods, 2 enabled; the Load order has 3 plugins, 3 active"
            ]
        );
        let done = world.ok(&["instance", "import-mo2"], second);
        assert_eq!(done.verdict, Verdict::Clean);
        assert_eq!(done.value["profile"], "Default");
        assert_eq!(done.value["mods"], 3);
        assert_eq!(done.value["enabled_mods"], json!(["Alpha", "Beta"]));
        assert!(
            done.text
                .starts_with("imported the Profile `Default` into the Instance `second` in "),
            "{}",
            done.text
        );
        assert!(
            done.text
                .contains("3 Mod folders, 2 enabled, 3 plugins in the Load order"),
            "{}",
            done.text
        );
    }

    #[test]
    fn import_mo2_of_a_profile_that_contradicts_itself_is_refused_before_anyone_is_asked() {
        let world = World::new();
        // An active plugin that the Load order does not list.
        std::fs::write(
            world.root().join("mo2/profiles/Default/plugins.txt"),
            "FalloutNV.esm\r\nElsewhere.esp\r\n",
        )
        .unwrap();
        let request =
            json!({"instance": "second", "mo2": world.root().join("mo2"), "game": world.game()});
        let import = &["instance", "import-mo2"];
        let why = world.no_plan(import, request.clone());
        assert!(
            why.starts_with(
                "the files of the Profile contradict each other, so nothing was written; "
            ) && why.contains("Elsewhere.esp: plugins.txt activates this plugin"),
            "{why}"
        );
        assert_eq!(world.refused(import, request), why);
    }

    #[test]
    fn the_plan_of_an_import_names_what_stays_behind_and_is_out_of_date_when_the_list_changed() {
        let world = World::new();
        let mo2 = world.root().join("mo2");
        let list = mo2.join("profiles/Default/modlist.txt");
        std::fs::write(&list, "+Alpha\r\n+Beta\r\n+Gone\r\n").unwrap();
        let request = json!({"instance": "second", "mo2": mo2, "game": world.game()});
        let import = &["instance", "import-mo2"];
        let plan = world.plan(import, request);
        let gone = "[warning] Gone: listed in modlist.txt but has no folder in the MO2 mods folder";
        assert!(
            plan.changes.iter().any(|line| line.starts_with(gone)),
            "{:?}",
            plan.changes
        );
        std::fs::write(&list, "+Beta\r\n+Alpha\r\n").unwrap();
        assert!(world.out_of_date(import, plan));
        assert!(!world.root().join("instances/second").exists());
    }

    #[test]
    fn import_mo2_refuses_a_folder_that_is_no_mod_organizer_instance_and_an_instance_that_exists() {
        let world = World::new();
        let import = &["instance", "import-mo2"];
        let mo2 = world.root().join("mo2");
        let why = world.refused(
            import,
            json!({"instance": "second", "mo2": world.game(), "game": world.game()}),
        );
        assert!(why.contains("ModOrganizer.ini"), "{why}");
        let gone = world.root().join("no-mo2");
        let why = world.refused(
            import,
            json!({"instance": "second", "mo2": gone, "game": world.game()}),
        );
        assert!(why.contains("no-mo2"), "{why}");
        let why = world.refused(import, json!({"mo2": mo2, "game": world.game()}));
        assert!(why.contains("already exists"), "{why}");
        // The plan says so already: nobody is asked to agree to an import that cannot run.
        for request in [
            json!({"mo2": mo2, "game": world.game()}),
            json!({"instance": "second", "mo2": mo2, "game": world.root().join("no-game")}),
        ] {
            let planned = world.job(import).plan(
                request,
                &mut nvbase_jobs::NoProgress,
                &nvbase_jobs::CancelToken::new(),
            );
            assert!(matches!(planned, Outcome::Failed(_)), "the plan is refused");
        }
    }

    #[test]
    fn a_job_on_an_instance_that_another_program_holds_is_refused() {
        let world = World::empty();
        let held = world.env.lock(&world.folder(), "play").unwrap();
        let why = world.refused(&["instance", "init"], json!({"game": world.game()}));
        assert_eq!(why, "the Instance is in use");
        drop(held);
        world.ok(&["instance", "init"], json!({"game": world.game()}));
    }
}
