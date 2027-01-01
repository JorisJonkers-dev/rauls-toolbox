// SPDX-License-Identifier: GPL-3.0-only

//! `raul mods install`, `reinstall`, `reconfigure` and `questions`.
//!
//! An installer inside an archive may ask something that nothing here can answer. The job then refuses, because there is
//! no plan yet, and names the questions. `mods questions` gives them one step at a time as data, for a screen.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use nvmod_api::fomod::{self, FomodEvent, NextRequest, PlanEvent, StepEvent};
use nvmod_api::install::{self as api, InstallChoices, InstallOutput, OtherGame, Question, Report};
use nvmod_api::{JobError, Outcome};
use nvmod_instance::values;
use raul_job::{Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::Serialize;

use super::PAGE;
use super::requests::{
    InstallRequest, QuestionsRequest, ReconfigureRequest, ReinstallRequest, answers, placement,
    refused,
};
use super::terminal::{ASKS_FIRST, asking};
use crate::env::Env;
use crate::instance::{Ran, Shown, WITH_PATHS, changing, clean, reading};

/// How many files of a Mod a plan names. The report has all of them.
const NAMED: usize = 8;

const ASKS: &str = "The command shows what it would change and asks first; --yes does not ask and --dry-run only \
shows. `raul instance undo` takes the change back.";

/// For the help of a job that installs a new Mod.
pub(super) const OTHER_GAME: &str = "A Mod of Fallout 3 is refused in an Instance of New Vegas, and the other way round, \
when nothing in it is for the game of the Instance; --other-game installs it all the same.";

const QUESTIONS: &str = "When the installer of the Mod asks something, nothing is installed and the questions are \
listed (exit code 2): answer them with --choose or --answers. At a terminal the command asks them one by one, and can \
keep your answers in a file for --answers; not with --yes or --json.";

/// The first names of `all`, and how many more there are.
pub(crate) fn some_of(all: &[String]) -> String {
    let named = all.iter().take(NAMED).cloned().collect::<Vec<_>>();
    match all.len() - named.len() {
        0 => named.join(", "),
        more => format!("{} and {more} more", named.join(", ")),
    }
}

fn how_many(min: usize, max: usize) -> String {
    match (min, max) {
        (1, 1) => "choose one".to_owned(),
        (0, 1) => "choose one or none".to_owned(),
        (min, max) if min == max => format!("choose {min}"),
        (min, max) => format!("choose {min} to {max}"),
    }
}

/// What an installer asks: a line for each question, with its options.
pub(crate) fn asked(questions: &[Question]) -> Vec<String> {
    let mut lines = Vec::new();
    for question in questions {
        let options = question
            .options
            .iter()
            .map(|option| format!("`{}`", option.name))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!(
            "  {} ({}): {options}",
            question.id,
            how_many(question.min, question.max)
        ));
    }
    lines
}

/// Why nothing is installed yet: what the installer asks, and how to answer.
fn open_questions(questions: &[Question]) -> JobError {
    let mut lines = vec![format!("{ASKS_FIRST}, and nothing was changed:")];
    lines.extend(asked(questions));
    lines.push(
        "answer with --choose \"Step/Group=Option\", once for each option you choose, or with --answers <file>. \
         `raul mods questions` shows one step at a time, with what each option is"
            .to_owned(),
    );
    refused(lines.join("\n"))
}

/// The report of a job that installs. Open questions are a refusal.
pub(super) fn answered(output: Outcome<InstallOutput>) -> Ran<Report> {
    match output {
        Outcome::Cancelled => Ok(Outcome::Cancelled),
        Outcome::Done(InstallOutput::Installed(report)) => Ok(Outcome::Done(report)),
        Outcome::Done(InstallOutput::Questions(questions)) => Err(open_questions(&questions)),
    }
}

/// The line about a Mod of the other game, or with a part that is.
fn of_the_other_game(other: &OtherGame) -> String {
    let both = other.in_both();
    let both = both.map_or_else(String::new, |both| {
        let game = values(other.game).name;
        format!("; the files of {game} are there when {both} is in the Profile")
    });
    format!("note: {other}{both}")
}

/// What the report of an install says.
pub(super) fn shown(report: &Report) -> Shown {
    let Report {
        r#mod: name,
        profile,
        files,
        ..
    } = report;
    let into = format!(
        "the Mod `{name}` in the Profile `{profile}`: {}",
        crate::instance::plural(files.len(), "file")
    );
    let mut lines = vec![match report.conflict {
        Some("replaced") => {
            format!("reinstall {into}; the files that it has now go to the trash")
        }
        Some("merged") => format!("lay the new files over {into}"),
        Some("renamed") => {
            format!("install {into}. It gets this name because there is a Mod of the other name")
        }
        _ => format!("install {into}"),
    }];
    lines.push(format!("files: {}", some_of(files)));
    if !report.plugins.is_empty() {
        lines.push(format!(
            "activate, at the end of the Load order: {}",
            report.plugins.join(", ")
        ));
    }
    if let Some(other) = &report.other_game {
        lines.push(of_the_other_game(other));
    }
    lines.extend(report.inferred.iter().map(|chosen| {
        format!(
            "chosen for you at `{}`: {} ({})",
            chosen.id,
            if chosen.selected.is_empty() {
                "nothing".to_owned()
            } else {
                chosen.selected.join(", ")
            },
            chosen.reason
        )
    }));
    if let Some(files) = report.staged_files {
        lines.push(format!(
            "the mods of the Profile were prepared again: {}",
            crate::instance::plural(files, "file")
        ));
    }
    Shown {
        profile: Some(profile.clone()),
        lines,
        undo: report.journal.is_some(),
    }
}

/// `mods install`.
pub(super) fn install(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let help = format!(
        "Installs a Mod from an archive (zip, 7z, rar or tar), or from a folder, into a Profile: its files become a Mod \
         folder, the Mod is enabled at the top of the Mod list or at the place you give, its plugins are active, and the \
         mods of the Profile are prepared again. The archive is only read. {OTHER_GAME} {QUESTIONS} {ASKS}"
    );
    let spec = JobSpec::of::<InstallRequest, crate::instance::Changed>(
        &["mods", "install"],
        "Install a Mod from an archive.",
        &help,
        PAGE,
    )
    .positional("archive")
    .path_param("archive")
    .path_param("answers")
    .faces(WITH_PATHS)
    .changes(true)
    .finish()?;
    let job = changing(
        env,
        spec,
        |folder, request: &InstallRequest, dry_run, progress, cancel| {
            let install = api::InstallRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                archive: request.archive.clone(),
                name: request.name.clone(),
                dry_run,
                answers: None,
                fomod_answers: Some(answers(request.answers.as_deref(), &request.choose)?),
                on_conflict: request.on_conflict.into(),
                placement: placement(request.after.as_ref(), request.position)?,
                max_extract_bytes: None,
                extract_limits: request.limits(),
            };
            let choices = InstallChoices {
                other_game: request.other_game,
            };
            answered(api::install_with(&install, choices, progress, cancel)?)
        },
        shown,
    )?;
    let installer = |folder: &Path, request: &InstallRequest| {
        Ok(NextRequest {
            instance: folder.to_owned(),
            profile: request.profile.clone(),
            archive: Some(request.archive.clone()),
            answers: answers(request.answers.as_deref(), &request.choose)?,
            previous: BTreeMap::new(),
            every_choice: false,
            reconfigure: None,
            max_extract_bytes: None,
            extract_limits: request.limits(),
        })
    };
    Ok(asking(env, job, installer, |_| false))
}

/// `mods reinstall`.
pub(super) fn reinstall(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let help = format!(
        "Reinstalls a Mod from the archive that it came from, with the answers its installer got then. The Mod keeps \
         its place in the Mod list, its plugins their state, and it keeps its notes. Changes that you made to its files \
         go to the trash with the old folder. {ASKS}"
    );
    let spec = JobSpec::of::<ReinstallRequest, crate::instance::Changed>(
        &["mods", "reinstall"],
        "Reinstall a Mod, with the same answers.",
        &help,
        PAGE,
    )
    .positional("name")
    .path_param("archive")
    .param_faces("archive", WITH_PATHS)
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ReinstallRequest, dry_run, progress, cancel| {
            let again = api::ReinstallRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                r#mod: request.name.clone(),
                archive: request.archive.clone(),
                answers: None,
                dry_run,
                max_extract_bytes: None,
                extract_limits: request.limits(),
            };
            answered(api::reinstall(&again, progress, cancel)?)
        },
        shown,
    )
}

/// `mods reconfigure`.
pub(super) fn reconfigure(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let help = format!(
        "Reinstalls a Mod with other answers to the questions of its installer. `raul mods questions --installed \
         <name> --every-choice` shows the questions and what was chosen. A question without a new answer keeps the old \
         one. {QUESTIONS} {ASKS}"
    );
    let spec = JobSpec::of::<ReconfigureRequest, crate::instance::Changed>(
        &["mods", "reconfigure"],
        "Reinstall a Mod, with other answers.",
        &help,
        PAGE,
    )
    .positional("name")
    .path_param("answers")
    .path_param("archive")
    .param_faces("answers", WITH_PATHS)
    .param_faces("archive", WITH_PATHS)
    .changes(true)
    .finish()?;
    let job = changing(
        env,
        spec,
        |folder, request: &ReconfigureRequest, dry_run, progress, cancel| {
            let again = api::ReinstallRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                r#mod: request.name.clone(),
                archive: request.archive.clone(),
                answers: Some(answers(request.answers.as_deref(), &request.choose)?),
                dry_run,
                max_extract_bytes: None,
                extract_limits: request.limits(),
            };
            answered(api::reconfigure(&again, progress, cancel)?)
        },
        shown,
    )?;
    let installer = |folder: &Path, request: &ReconfigureRequest| {
        let given = answers(request.answers.as_deref(), &request.choose)?;
        Ok(NextRequest {
            instance: folder.to_owned(),
            profile: request.profile.clone(),
            archive: request.archive.clone(),
            every_choice: given.is_empty(),
            answers: given,
            previous: BTreeMap::new(),
            reconfigure: Some(request.name.clone()),
            max_extract_bytes: None,
            extract_limits: request.limits(),
        })
    };
    // Without a new answer there is nothing to do, so a person at a terminal is asked for each one.
    Ok(asking(env, job, installer, |request| {
        request.choose.is_empty() && request.answers.is_none()
    }))
}

/// What the installer of a Mod asks next, or what it would install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct InstallerAsks {
    /// The next step with a question. None when every question has an answer.
    pub step: Option<StepEvent>,
    /// What would be installed. None while there is a question.
    pub plan: Option<PlanEvent>,
    /// The answers so far, by question (`step/group`). A file with this result can be given to --answers.
    pub answers: BTreeMap<String, Vec<String>>,
}

fn asks(given: BTreeMap<String, Vec<String>>, event: FomodEvent) -> InstallerAsks {
    match event {
        FomodEvent::Step(step) => InstallerAsks {
            step: Some(step),
            plan: None,
            answers: given,
        },
        FomodEvent::Plan(plan) => InstallerAsks {
            step: None,
            answers: plan.answers.clone(),
            plan: Some(plan),
        },
    }
}

fn step_text(step: &StepEvent) -> String {
    let mut lines = vec![format!("step {}: {}", step.index + 1, step.step)];
    for group in &step.groups {
        let state = match (&group.decided, group.answered) {
            (Some(decided), _) => format!("decided: {}", decided.reason),
            (None, true) => "answered".to_owned(),
            (None, false) => how_many(group.min, group.max),
        };
        lines.push(format!("  {} ({state})", group.id));
        for option in &group.options {
            let mark = if option.selected { '*' } else { ' ' };
            let note = if option.usable {
                ""
            } else {
                " (cannot be chosen)"
            };
            // The words of an author may have several lines; the first says what it is.
            let about = option
                .description
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .map_or_default(|line| format!(": {line}"));
            lines.push(format!("    {mark} {}{note}{about}", option.name));
        }
    }
    lines.push("`*` marks what is chosen, or what the installer suggests".to_owned());
    if let Some(group) = step
        .groups
        .iter()
        .find(|group| group.decided.is_none() && !group.answered)
        && let Some(option) = group.options.iter().find(|option| option.usable)
    {
        lines.push(format!(
            "answer with --choose \"{}={}\", here for the next step and at `raul mods install`",
            group.id, option.name
        ));
    }
    lines.join("\n")
}

fn asks_text(asked: &InstallerAsks) -> String {
    if let Some(step) = &asked.step {
        return step_text(step);
    }
    let files = asked.plan.as_ref().map_or(&[][..], |plan| &plan.files);
    let mut lines = vec![format!(
        "no question is open: the Mod has {}",
        crate::instance::plural(files.len(), "file")
    )];
    lines.extend(
        asked
            .answers
            .iter()
            .map(|(question, chosen)| format!("  {question}: {}", chosen.join(", "))),
    );
    if let Some(plan) = &asked.plan {
        lines.extend(plan.inferred.iter().map(|chosen| {
            format!(
                "  {}: {} ({})",
                chosen.id,
                chosen.selected.join(", "),
                chosen.reason
            )
        }));
    }
    lines.join("\n")
}

/// `mods questions`.
pub(super) fn questions(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<QuestionsRequest, InstallerAsks>(
        &["mods", "questions"],
        "Show what the installer of a Mod asks.",
        "Shows the next step of the installer inside an archive that has a question, with its options. Give the answers \
         with --choose and run it again for the step after it, until no question is open. The result with --json is a \
         file that `raul mods install --answers` takes. With --installed it asks about a Mod that is installed. It reads \
         only.",
        PAGE,
    )
    .positional("archive")
    .path_param("archive")
    .path_param("answers")
    .param_faces("archive", WITH_PATHS)
    .param_faces("answers", WITH_PATHS)
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &QuestionsRequest, progress, cancel| {
            if request.archive.is_none() && request.installed.is_none() {
                return Err(refused(
                    "say which Mod: give its archive, or --installed with the name of a Mod of the Instance",
                ));
            }
            let given = answers(request.answers.as_deref(), &request.choose)?;
            let next = NextRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                archive: request.archive.clone(),
                answers: given.clone(),
                previous: BTreeMap::new(),
                every_choice: request.every_choice,
                reconfigure: request.installed.clone(),
                max_extract_bytes: None,
                extract_limits: request.limits(),
            };
            Ok(match fomod::next(&next, progress, cancel)? {
                Outcome::Done(event) => Outcome::Done(asks(given, event)),
                Outcome::Cancelled => Outcome::Cancelled,
            })
        },
        |_, asked| asked,
        asks_text,
        clean,
    ))
}
