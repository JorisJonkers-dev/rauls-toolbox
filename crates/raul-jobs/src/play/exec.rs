// SPDX-License-Identifier: GPL-3.0-only

//! The list of programs that an Instance knows: `raul exec`. `raul run` starts one by its title.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvmod_api::JobError;
use nvmod_api::run::{self, Executable, Patch, ProgramChange, ProgramsReport};
use raul_job::{Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::Env;
use crate::family::Family;
use crate::instance::{Changed, Shown, WITH_PATHS, changing, clean, names_instance, reading};

const PAGE: &str = super::PAGE;

/// How each command that changes the list asks.
const ASKS: &str = "The command shows what it would change and asks before it does; --yes does not ask, and --dry-run \
                    changes nothing.";

/// What `exec list` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ExecListRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// List also the programs that are hidden.
    pub all: bool,
}

/// What `exec add` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecAddRequest {
    /// The title, which `raul run` takes.
    pub title: String,
    /// The program.
    pub binary: PathBuf,
    /// Its arguments as one text, with double quotes around words with a space. `%DATA%` is the folder of the merged
    /// mods, `%INSTANCE%` that of the Instance, and `%PROFILE%` the name of the Profile.
    #[serde(default)]
    pub arguments: String,
    /// The folder to run it in. Without it, the program's own.
    #[serde(default)]
    pub working_directory: Option<PathBuf>,
    /// The Steam app id for a program that runs through Proton. Without it, that of the game.
    #[serde(default)]
    pub steam_app_id: Option<u32>,
    /// Leave the program out of the lists.
    #[serde(default)]
    pub hidden: bool,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
}

/// What `exec edit` is asked. What is not given stays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecEditRequest {
    /// The title of the program.
    pub title: String,
    /// Another title.
    #[serde(default)]
    pub new_title: Option<String>,
    /// Another program file.
    #[serde(default)]
    pub binary: Option<PathBuf>,
    /// Other arguments. An empty text takes them away.
    #[serde(default)]
    pub arguments: Option<String>,
    /// Another folder to run it in. With an empty text, the program runs in its own folder.
    #[serde(default)]
    pub working_directory: Option<PathBuf>,
    /// Another Steam app id. With 0, the game's app id is used.
    #[serde(default)]
    pub steam_app_id: Option<u32>,
    /// Leave the program out of the lists.
    #[serde(default)]
    pub hidden: bool,
    /// Show the program in the lists again.
    #[serde(default)]
    pub visible: bool,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
}

/// What `exec remove` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecRemoveRequest {
    /// The title of the program.
    pub title: String,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
}

/// What `exec import` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecImportRequest {
    /// The folder of the Mod Organizer 2 instance.
    pub mo2: PathBuf,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
}

names_instance!(
    ExecListRequest,
    ExecAddRequest,
    ExecEditRequest,
    ExecRemoveRequest,
    ExecImportRequest,
);

/// One program of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ProgramLine {
    /// The title.
    pub title: String,
    /// The program.
    pub binary: String,
    /// Its arguments as one text.
    pub arguments: String,
    /// The folder it runs in, when it is not its own.
    pub working_directory: Option<String>,
    /// Its Steam app id, when it is not that of the game.
    pub steam_app_id: Option<u32>,
    /// Whether it is left out of the lists.
    pub hidden: bool,
}

/// The programs that an Instance knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Programs {
    /// The programs, in the order of the list.
    pub programs: Vec<ProgramLine>,
    /// How many hidden ones are not in it.
    pub hidden: u64,
}

fn line_of(program: &Executable) -> ProgramLine {
    ProgramLine {
        title: program.title.clone(),
        binary: program.binary.clone(),
        arguments: program.arguments.clone(),
        working_directory: program.working_directory.clone(),
        steam_app_id: program.steam_app_id,
        hidden: program.hidden,
    }
}

/// A program in one line.
fn words(program: &ProgramLine) -> String {
    let mut words = format!("`{}`: {}", program.title, program.binary);
    for more in [
        Some(program.arguments.clone()).filter(|a| !a.is_empty()),
        program
            .working_directory
            .as_ref()
            .map(|w| format!("(in {w})")),
        program.steam_app_id.map(|id| format!("(app id {id})")),
        program.hidden.then(|| "(hidden)".to_owned()),
    ]
    .into_iter()
    .flatten()
    {
        words.push(' ');
        words.push_str(&more);
    }
    words
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the shape that `reading` calls"
)]
fn listed(request: &ExecListRequest, programs: Vec<Executable>) -> Programs {
    let all = programs.len();
    let programs: Vec<ProgramLine> = programs
        .iter()
        .filter(|program| request.all || !program.hidden)
        .map(line_of)
        .collect();
    Programs {
        hidden: (all - programs.len()) as u64,
        programs,
    }
}

fn listed_text(listed: &Programs) -> String {
    let mut lines: Vec<String> = listed.programs.iter().map(words).collect();
    if lines.is_empty() {
        lines.push("no program is in the list; add one with `raul exec add`".to_owned());
    }
    if listed.hidden > 0 {
        lines.push(format!("{} hidden; --all lists them too", listed.hidden));
    }
    lines.join("\n")
}

/// What a report says: what goes, what comes, and what an import left out.
fn shown(report: &ProgramsReport) -> Shown {
    let was = |title: &str| {
        let same = |p: &&Executable| p.title.eq_ignore_ascii_case(title);
        report.before.iter().find(same)
    };
    // An edit that gives another title is one program that goes and one that comes.
    let edited = report.before.len() == 1 && report.after.len() == 1;
    let mut lines = Vec::new();
    for program in &report.after {
        let now = words(&line_of(program));
        let old = was(&program.title).or_else(|| report.before.first().filter(|_| edited));
        lines.push(match old {
            Some(old) => format!("change {} to {now}", words(&line_of(old))),
            None => format!("add {now}"),
        });
    }
    if report.after.is_empty() {
        let gone = report.before.iter();
        lines.extend(gone.map(|p| format!("take {} off the list", words(&line_of(p)))));
    }
    if !lines.is_empty() {
        let left_out = report.findings.iter();
        lines.extend(left_out.map(|f| format!("note: `{}`: {}", f.subject, f.message)));
    }
    Shown {
        profile: None,
        lines,
        undo: false,
    }
}

/// `path` as the list holds it. A relative path means the folder the person is in, and the list outlives that.
fn absolute(path: &Path) -> String {
    let whole = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
    whole.display().to_string()
}

/// `exec list`.
fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ExecListRequest, Programs>(
        &["exec", "list"],
        "List the programs that an Instance knows.",
        "Lists the programs that `raul run` starts by their title, with their arguments. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, _: &ExecListRequest, progress, cancel| run::programs(folder, progress, cancel),
        listed,
        listed_text,
        clean,
    ))
}

/// `exec add`.
fn add(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ExecAddRequest, Changed>(
        &["exec", "add"],
        "Add a program to the list of an Instance.",
        &format!(
            "Adds a program with a title, which `raul run` starts then. The program itself stays where it is. {ASKS}"
        ),
        PAGE,
    )
    .positional("title")
    .positional("binary")
    .path_param("binary")
    .path_param("working_directory")
    .faces(WITH_PATHS)
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ExecAddRequest, dry_run, progress, cancel| {
            let working_directory = request.working_directory.as_deref().map(absolute);
            let change = ProgramChange::Add(Executable {
                title: request.title.clone(),
                binary: absolute(&request.binary),
                arguments: request.arguments.clone(),
                working_directory,
                steam_app_id: request.steam_app_id.filter(|id| *id != 0),
                hidden: request.hidden,
            });
            run::change_programs(folder, &change, dry_run, progress, cancel)
        },
        shown,
    )
}

/// `exec edit`.
fn edit(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ExecEditRequest, Changed>(
        &["exec", "edit"],
        "Change a program in the list of an Instance.",
        &format!("Changes what is given of a program in the list, and leaves the rest. {ASKS}"),
        PAGE,
    )
    .positional("title")
    .path_param("binary")
    .path_param("working_directory")
    .faces(WITH_PATHS)
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ExecEditRequest, dry_run, progress, cancel| {
            let hidden = match (request.hidden, request.visible) {
                (true, true) => {
                    return Err(JobError::new(
                        nvmod_api::ErrorKind::Refused,
                        "run.change-programs",
                        "--hidden and --visible exclude each other",
                    ));
                }
                (false, false) => None,
                (hidden, _) => Some(hidden),
            };
            let folder_text = |path: &PathBuf| {
                // An empty text means the program's own folder, and is no path.
                if path.as_os_str().is_empty() {
                    String::new()
                } else {
                    absolute(path)
                }
            };
            let change = ProgramChange::Edit {
                title: request.title.clone(),
                patch: Patch {
                    title: request.new_title.clone(),
                    binary: request.binary.as_deref().map(absolute),
                    arguments: request.arguments.clone(),
                    working_directory: request.working_directory.as_ref().map(folder_text),
                    steam_app_id: request.steam_app_id,
                    hidden,
                },
            };
            run::change_programs(folder, &change, dry_run, progress, cancel)
        },
        shown,
    )
}

/// `exec remove`.
fn remove(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ExecRemoveRequest, Changed>(
        &["exec", "remove"],
        "Take a program off the list of an Instance.",
        &format!("Takes a program off the list. The program itself stays where it is. {ASKS}"),
        PAGE,
    )
    .positional("title")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ExecRemoveRequest, dry_run, progress, cancel| {
            let change = ProgramChange::Remove {
                title: request.title.clone(),
            };
            run::change_programs(folder, &change, dry_run, progress, cancel)
        },
        shown,
    )
}

/// `exec import`.
fn import(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ExecImportRequest, Changed>(
        &["exec", "import"],
        "Add the programs of a Mod Organizer 2 instance to the list.",
        &format!(
            "Reads the programs that a Mod Organizer 2 instance has in its list, and adds those that are on a drive of this \
             machine and whose title is free. The Mod Organizer 2 instance is only read. {ASKS}"
        ),
        PAGE,
    )
    .positional("mo2")
    .path_param("mo2")
    .faces(WITH_PATHS)
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ExecImportRequest, dry_run, progress, cancel| {
            let change = ProgramChange::Import {
                mo2: request.mo2.clone(),
            };
            run::change_programs(folder, &change, dry_run, progress, cancel)
        },
        shown,
    )
}

/// `exec list`, `add`, `edit`, `remove` and `import`, put into `family`.
pub(super) fn jobs(env: &Env, family: Family) -> Result<Family, SpecError> {
    Ok(family
        .group(
            &["exec"],
            "The programs that an Instance knows, for `raul run`.",
        )
        .job(list(env)?)
        .job(add(env)?)
        .job(edit(env)?)
        .job(remove(env)?)
        .job(import(env)?))
}
