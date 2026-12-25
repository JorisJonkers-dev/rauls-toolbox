// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist choices`: what the installers of a list's Mods are answered, and by whom.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

use nvmod_api::{JobError, Outcome, Progress};
use raul_job::{Job, JobSpec, Planned, SpecError, Verdict};
use raul_modlist::ModEntry;
use raul_modlist::fomod::{Answers, Choices, ExploredGroup, ExploredStep, Problem, ProblemKind};
use raul_modlist::fomod::{explore, problems};
use raul_modlist::installed::{save_own_choices, saved_answers};
use raul_modlist::overrides::{AnsweredBy, Overrides, answered_by};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::scope::Scope;
use super::{PAGE, done, names_scope, refused, with_list};
use crate::env::Env;
use crate::instance::{Ran, WITH_PATHS};
use crate::nvmod::carry;
use crate::on_instance::on_instance_beside;
use crate::packages::answers;

/// What `modlist choices` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ChoicesRequest {
    /// The name of the list, as `raul modlist list` shows it.
    pub list: Option<String>,
    /// A file with the list, in the place of its name.
    pub file: Option<PathBuf>,
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Another downloads folder than `downloads` of the Instance.
    pub downloads: Option<PathBuf>,
    /// Compare the answers with the installers in the archives that are there.
    pub check: bool,
    /// One Mod of the list, by its id: shows its questions, its options and what is chosen.
    pub r#mod: Option<String>,
    /// Your answer for the Mod: `Step/Group=Option`. Give it once for each option that you choose.
    pub choose: Vec<String>,
    /// A file with your answers for the Mod, as an install keeps them.
    pub answers: Option<PathBuf>,
    /// Drop your answers for the Mod, so those of the list count again.
    pub clear: bool,
}

names_scope!(ChoicesRequest);

/// A Mod whose installer asks something.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ModChoices {
    /// Its name in the list, which the commands take.
    pub id: String,
    /// The name of its folder in an Instance.
    pub name: String,
    /// Who answers its installer.
    pub answered_by: AnsweredBy,
    /// What the list says about the answers.
    pub message: Option<String>,
    /// Its archive in the downloads folder.
    pub archive: Option<String>,
    /// Whether the Instance has the Mod.
    pub installed: bool,
    /// What is wrong with the answers. Only a check looks for it.
    pub problems: Vec<Problem>,
}

/// The answers for the installers of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListChoices {
    /// The name of the list.
    pub list: String,
    /// The Profile.
    pub profile: String,
    /// The Mods whose installer asks something, or the one Mod that was asked for.
    pub mods: Vec<ModChoices>,
    /// The questions of the one Mod, as they follow from the answers.
    pub steps: Vec<ExploredStep>,
    /// What changed.
    pub changed: Option<String>,
}

/// What a plan holds: the answer, and the answers of the person when they change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Plan {
    shown: ListChoices,
    own: Option<Overrides>,
}

fn row(scope: &Scope, entry: &ModEntry, check: bool) -> Option<ModChoices> {
    let archive = scope.archive(&entry.id);
    // A damaged file says as little as none.
    let installed = saved_answers(&scope.root, &entry.name).unwrap_or_default();
    let who = answered_by(
        scope.own.mods.contains_key(&entry.id),
        entry.fomod.as_ref(),
        installed.as_ref(),
        || {
            let asked = archive.as_deref().map(|archive| scope.ask(archive));
            asked.is_some_and(|asked| asked.is_ok_and(|asked| asked.asks()))
        },
    )?;
    let choices = scope.choices(entry);
    let problems = match &archive {
        Some(archive) if check => match scope.ask(archive) {
            Ok(mut asked) => problems(choices.unwrap_or(&Choices::default()), &mut asked),
            Err(detail) => vec![Problem {
                kind: ProblemKind::Unreadable,
                question: None,
                detail,
            }],
        },
        _ => Vec::new(),
    };
    let chosen = scope.staged.chosen.get(&entry.id);
    Some(ModChoices {
        id: entry.id.clone(),
        name: entry.name.clone(),
        answered_by: who,
        message: choices.and_then(|choices| choices.message.clone()),
        archive: chosen.map(|chosen| chosen.archive.clone()),
        installed: scope
            .present
            .iter()
            .any(|name| name.eq_ignore_ascii_case(&entry.name)),
        problems,
    })
}

/// The questions of the Mod `entry` as they follow from its answers, and what is wrong with those. Both are empty when
/// its archive is not there.
fn questions(
    scope: &Scope,
    entry: &ModEntry,
) -> Result<(Vec<ExploredStep>, Vec<Problem>), JobError> {
    let Some(archive) = scope.archive(&entry.id) else {
        return Ok(Default::default());
    };
    let mut asked = scope.ask(&archive).map_err(refused)?;
    if !asked.asks() {
        return Err(refused(format!(
            "`{}` has no installer that asks something",
            entry.name
        )));
    }
    let choices = scope.choices(entry).cloned().unwrap_or_default();
    let steps = explore(&choices, &mut asked).map_err(refused)?;
    Ok((steps, problems(&choices, &mut asked)))
}

/// Refuses an answer that the installer does not take. One that is still missing is no reason to refuse.
fn fits(
    entry: &ModEntry,
    given: &Answers,
    steps: &[ExploredStep],
    found: &[Problem],
) -> Result<(), JobError> {
    let groups: Vec<&ExploredGroup> = steps.iter().flat_map(|step| &step.groups).collect();
    let named = |names: Vec<&String>| {
        let names = names.iter().map(|name| format!("`{name}`"));
        names.collect::<Vec<_>>().join(", ")
    };
    for question in given.keys().filter(|_| !groups.is_empty()) {
        let asked = |group: &&&ExploredGroup| group.id.trim().eq_ignore_ascii_case(question.trim());
        let Some(group) = groups.iter().find(asked) else {
            return Err(refused(format!(
                "with these answers the installer of `{}` does not ask `{question}`, and nothing was changed. It asks {}",
                entry.name,
                named(groups.iter().map(|group| &group.id).collect())
            )));
        };
        if !group.missing.is_empty() {
            return Err(refused(format!(
                "`{question}` has no option {}, and nothing was changed. It has {}",
                named(group.missing.iter().collect()),
                named(group.options.iter().map(|option| &option.name).collect())
            )));
        }
    }
    match found
        .iter()
        .find(|found| found.kind == ProblemKind::Refused)
    {
        Some(found) => Err(refused(format!("{}; nothing was changed", found.detail))),
        None => Ok(()),
    }
}

fn plan(
    env: &Env,
    folder: &std::path::Path,
    request: &ChoicesRequest,
    progress: &mut dyn Progress,
    cancel: &nvbase_jobs::CancelToken,
) -> Ran<Plan> {
    let changes = request.clear || !request.choose.is_empty() || request.answers.is_some();
    if changes && request.r#mod.is_none() {
        return Err(refused("say with --mod for which Mod of the list this is"));
    }
    if request.clear && (!request.choose.is_empty() || request.answers.is_some()) {
        return Err(refused("give answers or --clear, not both"));
    }
    let mut scope = done!(Scope::open(env, folder, request, progress, cancel)?);
    let mut shown = ListChoices {
        list: scope.list.id.clone(),
        profile: scope.profile.clone(),
        mods: Vec::new(),
        steps: Vec::new(),
        changed: None,
    };
    let Some(id) = &request.r#mod else {
        for entry in &scope.list.mods {
            if cancel.is_cancelled() {
                return Ok(Outcome::Cancelled);
            }
            progress.report(&nvmod_api::Event::step(
                "choices",
                "modlist.choices.reading",
            ));
            shown.mods.extend(row(&scope, entry, request.check));
        }
        return Ok(Outcome::Done(Plan { shown, own: None }));
    };
    let entry = scope.entry(id)?.clone();
    let mut own = None;
    let found;
    if request.clear {
        if !scope.own.clear(id) {
            return Err(refused(format!(
                "you chose nothing for `{}`, so there is nothing to clear",
                entry.name
            )));
        }
        (shown.steps, found) = questions(&scope, &entry).unwrap_or_default();
        shown.changed = Some(format!(
            "drop your answers for `{}` in the Profile `{}`",
            entry.name, scope.profile
        ));
        own = Some(scope.own.clone());
    } else if changes {
        let given = answers(request.answers.as_deref(), &request.choose)?;
        // What is not answered now stays as it was.
        let mut all = scope
            .choices(&entry)
            .map_or_else(Answers::new, Choices::answers);
        all.extend(given.clone());
        scope.own.set(id, &all, entry.fomod.as_ref());
        (shown.steps, found) = questions(&scope, &entry)?;
        fits(&entry, &given, &shown.steps, &found)?;
        let compared = if shown.steps.is_empty() {
            ". Its archive is not in the downloads folder, so nothing says whether its installer takes them"
        } else {
            ""
        };
        shown.changed = Some(format!(
            "keep your answers for `{}` in the Profile `{}`, for the next install from the list{compared}",
            entry.name, scope.profile
        ));
        own = Some(scope.own.clone());
    } else {
        if scope.archive(id).is_none() {
            return Err(refused(format!(
                "the archive of `{}` is not in {}, so its questions cannot be read. `raul modlist fetch {}` says where it \
                 comes from",
                entry.name,
                scope.downloads.display(),
                scope.called
            )));
        }
        (shown.steps, found) = questions(&scope, &entry)?;
    }
    shown
        .mods
        .extend(row(&scope, &entry, false).map(|row| ModChoices {
            problems: found,
            ..row
        }));
    Ok(Outcome::Done(Plan { shown, own }))
}

fn who(answered: AnsweredBy) -> &'static str {
    match answered {
        AnsweredBy::List => "the list answers",
        AnsweredBy::Person => "you answered",
        AnsweredBy::Installed => "installed with other answers",
        AnsweredBy::Nobody => "nobody answered yet",
    }
}

fn group_text(group: &ExploredGroup) -> String {
    let choose = match (group.decided, group.one) {
        (true, _) => "settled by the installer",
        (_, true) => "choose one",
        _ => "choose any",
    };
    let mut text = format!("  {} ({choose})", group.id);
    for option in &group.options {
        let mark = if option.chosen { 'x' } else { ' ' };
        let _ = write!(text, "\n    [{mark}] {}", option.name);
        if !option.description.trim().is_empty() {
            let words: Vec<&str> = option.description.split_whitespace().collect();
            let _ = write!(text, ": {}", words.join(" "));
        }
        if let Some(why) = &option.why {
            let _ = write!(text, " (chosen because: {why})");
        }
        if let Some(lock) = &option.lock {
            let _ = write!(text, " (the list needs this one: {})", lock.reason);
        }
        if !option.usable {
            text.push_str(" (cannot be chosen here)");
        }
    }
    text
}

fn text(shown: &ListChoices) -> String {
    let mut lines: Vec<String> = shown
        .changed
        .iter()
        .map(|what| format!("done: {what}"))
        .collect();
    if shown.mods.is_empty() {
        lines.push(format!(
            "no Mod of `{}` that is there has an installer that asks something",
            shown.list
        ));
    }
    for entry in &shown.mods {
        lines.push(format!(
            "{} ({}): {}",
            entry.name,
            entry.id,
            who(entry.answered_by)
        ));
        lines.extend(entry.message.iter().map(|message| format!("  {message}")));
        lines.extend(
            entry
                .problems
                .iter()
                .map(|found| format!("  problem: {}", found.detail)),
        );
    }
    lines.extend(
        shown
            .steps
            .iter()
            .flat_map(|step| &step.groups)
            .map(group_text),
    );
    lines.join("\n")
}

fn verdict(shown: &ListChoices) -> Verdict {
    // Answers that were kept are kept, also when one is still missing.
    let counts = |found: &Problem| shown.changed.is_none() || found.kind != ProblemKind::Unanswered;
    if shown
        .mods
        .iter()
        .flat_map(|entry| &entry.problems)
        .any(counts)
    {
        Verdict::Problem
    } else {
        Verdict::Clean
    }
}

/// Whether `request` only asks. Its answer takes no lock then, and it can be asked while a game runs.
fn is_question(request: &Value) -> bool {
    let asked = serde_json::from_value::<ChoicesRequest>(request.clone());
    asked.is_ok_and(|asked| asked.choose.is_empty() && asked.answers.is_none() && !asked.clear)
}

/// `modlist choices`.
pub(super) fn choices(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<ChoicesRequest, ListChoices>(
        &["modlist", "choices"],
        "Show and change what the installers of a list's Mods are answered.",
        "Shows each Mod of a list whose installer asks something, and who answers it: the list, you, or nobody yet. \
         --check compares the answers with the installers (exit code 1 when one does not fit). --mod shows the questions \
         and the options of one Mod; with --choose or --answers it keeps your own answers for this Profile, and with \
         --clear those of the list count again. No Mod is installed here: the answers count when the list is \
         installed. A change is shown first and asks; --yes does not ask and --dry-run only shows.",
        PAGE,
    ))
    .path_param("downloads")
    .path_param("answers")
    .param_faces("downloads", WITH_PATHS)
    .param_faces("answers", WITH_PATHS)
    .changes(true)
    .report(true)
    .finish()?;
    let planning = env.clone();
    on_instance_beside(
        env,
        spec,
        |_, request| is_question(request),
        move |instance, request: &ChoicesRequest, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| plan(&planning, &instance.folder, request, progress, cancel),
                |data| Planned {
                    changes: data.shown.changed.iter().cloned().collect(),
                    data,
                },
            )
        },
        |instance, _: ChoicesRequest, plan: Plan, _, _| {
            let Plan { shown, own } = plan;
            let saved = own.iter().try_for_each(|own| {
                save_own_choices(&instance.folder, &shown.profile, &shown.list, own)
            });
            nvbase_jobs::Outcome::from_result(
                saved
                    .map(|()| shown)
                    .map_err(|error| nvbase_jobs::Failure::failed(error.to_string())),
            )
        },
        text,
        verdict,
    )
}
