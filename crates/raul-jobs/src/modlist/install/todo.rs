// SPDX-License-Identifier: GPL-3.0-only

//! What an install of a list has to do in a Profile, also after a run that was stopped. To look writes nothing.

use std::path::Path;

use loot_api::api::Masterlist;
use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvmod_api::install::{NextUndo, RollbackRequest, next_undo};
use nvmod_api::picks::{self, Target};
use nvmod_api::uniform::failure_of;
use nvmod_api::{ErrorKind, Outcome as Ended};
use nvmod_install::journal;
use nvmod_instance::{NvmodInstance, find_ci};
use raul_drivers::ttw::MOD_NAME as TTW;
use raul_modlist::install::{Place, plan_install_with};
use raul_modlist::picks::{LaidPicks, lay_picks};
use raul_modlist::progress::{Doing, Progress};
use raul_modlist::{ModEntry, Source};
use serde::{Deserialize, Serialize};

use super::super::completed;
use super::super::get::NotGot;
use super::super::scope::{NamesScope, Scope, scope_of};
use super::installers::{Answer, Installers};
use crate::env::Env;
use crate::nvmod::carry;

/// How a person wants the list installed.
#[derive(Debug, Clone, Copy)]
pub struct How<'a> {
    /// Only this mod of the list, by its id.
    pub only: Option<&'a str>,
    /// Install that Mod again when it is there.
    pub again: bool,
    /// The answers of the list do not count, only those of the person.
    pub ask: bool,
    /// Sort the Load order at the end.
    pub sort: bool,
    /// The masterlist for the sort, when the person named one.
    pub masterlist: Option<&'a Path>,
}

/// A Mod to install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    /// Its id in the list.
    pub id: String,
    /// The name of its folder.
    pub name: String,
    /// The list below that brings it, when that is another one than the list itself.
    pub from: Option<String>,
    /// Its archive in the downloads folder.
    pub archive: String,
    /// The Mod that it goes right below in the Mod list. None for the top.
    pub below: Option<String>,
    /// Whether the list has it switched on.
    pub enabled: bool,
    /// Whether the Profile lists it already. It then keeps its place, and stays on or off as it is.
    pub keeps: bool,
    /// Whether a folder or a line of it is there that the install takes the place of.
    pub replaces: bool,
    /// What its installer is answered.
    pub answer: Answer,
}

impl Step {
    /// Whether it can go in as far as anybody knows now.
    pub fn goes(&self) -> bool {
        matches!(self.answer, Answer::Nothing | Answer::With(_))
    }
}

/// What comes when the Mods are in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct After {
    /// Whether the groups and the sort of an earlier run have still to come.
    pub due: bool,
    /// Whether the list has groups.
    pub groups: bool,
    /// Whether the Load order is sorted.
    pub sort: bool,
}

/// What an install has to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Todo {
    /// The Profile.
    pub profile: String,
    /// The list, in the words of another command.
    pub called: String,
    /// The downloads folder.
    pub downloads: String,
    /// The last change to the Instance when it was cut off before its end. It is put back first.
    pub undo: Option<NextUndo>,
    /// Whether the Profile is made first.
    pub new_profile: bool,
    /// Whether the Profile has to list Tale of Two Wastelands, which the Instance has.
    pub adopt: bool,
    /// The Mod that a stopped run put in, and whether it has to be switched off still.
    pub done_before: Option<(String, bool)>,
    /// The Mods to install, in this order.
    pub steps: Vec<Step>,
    /// The mods whose folder is there although the Profile does not list it. Nobody said that it is the list's.
    pub left: Vec<NotGot>,
    /// The mods without an archive.
    pub missing: Vec<NotGot>,
    /// The mods that something else makes.
    pub elsewhere: Vec<NotGot>,
    /// How many mods of the list the Profile has.
    pub present: usize,
    /// What comes when the Mods are in.
    pub after: After,
    /// What becomes of the picks of the list when they are.
    pub picks: LaidPicks,
    /// What the list asks for and Raul does not do here, one sentence each.
    pub by_hand: Vec<String>,
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn not_in(entry: &ModEntry, why: impl Into<String>) -> NotGot {
    NotGot {
        id: entry.id.clone(),
        name: entry.name.clone(),
        why: why.into(),
    }
}

/// The last change to the Instance in `root`, when it was cut off before its end.
pub fn cut_off(
    root: &Path,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Option<NextUndo>, Failure> {
    let request = RollbackRequest {
        instance: root.to_owned(),
    };
    let look = |progress: &mut dyn nvmod_api::Progress, cancel: &CancelToken| {
        match next_undo(&request, progress, cancel) {
            Ok(Ended::Done(next)) => Ok(Ended::Done(Some(next).filter(|next| next.cut_off))),
            Ok(Ended::Cancelled) => Ok(Ended::Cancelled),
            // There was never a change.
            Err(error) if error.kind == ErrorKind::Refused => Ok(Ended::Done(None)),
            Err(error) => Err(error),
        }
    };
    carry(progress, cancel, look, |found| found)
}

/// Whether the install of the Mod `name` was cut off, and another change was made after it. An undo of the last change
/// does not get to it then.
fn half(scope: &Scope, name: &str) -> bool {
    NvmodInstance::open_read_only(&scope.root).is_ok_and(|instance| {
        journal::list(&instance, &scope.profile)
            .iter()
            .any(|entry| entry.status == "in-progress" && same(&entry.mod_name, name))
    })
}

/// Whether the Profile has to list Tale of Two Wastelands. A list that needs it is refused when it is not there.
fn needs_ttw(scope: &Scope) -> Result<bool, Failure> {
    let tool = |entry: &ModEntry| entry.enabled && matches!(entry.source, Source::Tool { .. });
    if !scope.list.mods.iter().any(tool) {
        return Ok(false);
    }
    if find_ci(&scope.root.join("mods"), TTW).is_none() {
        return Err(Failure::refused(format!(
            "the list `{}` needs {TTW}, and the Instance does not have it. Nothing was changed; `raul ttw install` makes \
             it from your own copies of the games",
            scope.list.id
        )));
    }
    Ok(!scope.rows.iter().any(|row| same(&row.row.name, TTW)))
}

/// What earlier runs left, and what of it counts as there.
struct Before {
    undo: Option<NextUndo>,
    /// The new Mod that is taken out when `undo` is put back. Empty when there is none.
    undone: String,
    adopt: bool,
    /// The Mod that the last run was at, which is whole.
    whole: Option<Doing>,
    /// The Mod that the last run was at, which is half there.
    half: Option<Doing>,
    due: bool,
}

fn has(names: &[String], name: &str) -> bool {
    names.iter().any(|there| same(there, name))
}

impl Before {
    /// What earlier runs left in the Profile of `scope`. The Mods that `scope` says are there are then those that are
    /// there when it is put right.
    fn find(scope: &mut Scope, undo: Option<NextUndo>) -> Result<Self, Failure> {
        let adopt = needs_ttw(scope)?;
        let known = Progress::load(&scope.root, &scope.list.id, &scope.profile)
            .map_err(Failure::refused)?
            .unfinished()
            .cloned()
            .unwrap_or_default();
        let undone = undo.as_ref().filter(|undo| undo.kind == "install");
        let undone = undone.map_or_default(|undo| undo.r#mod.clone());
        scope.present.retain(|name| !same(name, &undone));
        if adopt {
            scope.present.push(TTW.to_owned());
        }
        let doing = known.doing.filter(|doing| !same(&doing.name, &undone));
        let (half, whole) = match doing {
            Some(doing) if half(scope, &doing.name) => (Some(doing), None),
            doing => (None, doing.filter(|doing| has(&scope.present, &doing.name))),
        };
        Ok(Self {
            undo,
            undone,
            adopt,
            due: known.due || whole.is_some(),
            whole,
            half,
        })
    }

    /// The Mod that the last run put in, and whether it has to be switched off still.
    fn done(&self, scope: &Scope) -> Option<(String, bool)> {
        let doing = self.whole.as_ref()?;
        let on = scope
            .rows
            .iter()
            .any(|row| same(&row.row.name, &doing.name) && row.row.state == "enabled");
        Some((doing.name.clone(), on && !doing.keeps && !doing.enabled))
    }

    /// Whether the Mod `entry` is half there.
    fn is_half(&self, entry: &ModEntry) -> bool {
        self.half.as_ref().is_some_and(|half| half.id == entry.id)
    }

    /// Whether the Profile lists the Mod `name`.
    fn lists(&self, scope: &Scope, name: &str) -> bool {
        !same(name, &self.undone) && scope.rows.iter().any(|row| same(&row.row.name, name))
    }

    /// Whether the Instance has a folder of the Mod `name`.
    fn has_folder(&self, scope: &Scope, name: &str) -> bool {
        !same(name, &self.undone) && find_ci(&scope.root.join("mods"), name).is_some()
    }
}

/// What `request` names, and what an install has to do there.
pub fn look(
    env: &Env,
    folder: &Path,
    request: &impl NamesScope,
    how: &How,
    installers: &Installers,
    (progress, cancel): (&mut dyn ProgressSink, &CancelToken),
) -> Outcome<(Scope, Todo), Failure> {
    // The sort comes last, so a masterlist that nobody can read has to be known before all the rest.
    if let Some(file) = how.masterlist.filter(|_| how.sort)
        && let Err(why) = Masterlist::from_file(file)
    {
        return Outcome::Failed(Failure::refused(format!(
            "the masterlist {} cannot be read: {why}. Nothing was changed",
            file.display()
        )));
    }
    let mut scope = completed!(scope_of(env, folder, request, how.only, progress, cancel));
    let undo = completed!(cut_off(&scope.root, progress, cancel));
    let before = match Before::find(&mut scope, undo) {
        Ok(before) => before,
        Err(failure) => return Outcome::Failed(failure),
    };
    // These are installed although they are there.
    let again = |entry: &ModEntry| {
        before.is_half(entry) || how.again && how.only == Some(entry.id.as_str())
    };
    let done_before = before.done(&scope);
    let once_more = scope.list.mods.iter().filter(|entry| again(entry));
    let once_more: Vec<String> = once_more.map(|entry| entry.name.clone()).collect();
    scope.present.retain(|name| !has(&once_more, name));

    let mut todo = Todo {
        profile: scope.profile.clone(),
        called: scope.called.clone(),
        downloads: scope.downloads.display().to_string(),
        undo: before.undo.clone(),
        new_profile: scope.new_profile,
        adopt: before.adopt,
        after: After {
            due: before.due,
            groups: !scope.list.groups.is_empty(),
            sort: how.sort,
        },
        done_before,
        steps: Vec::new(),
        left: Vec::new(),
        missing: Vec::new(),
        elsewhere: Vec::new(),
        present: 0,
        picks: LaidPicks::default(),
        by_hand: by_hand(&scope),
    };
    let plan = plan_install_with(&scope.list, &scope.present, &scope.staged.chosen);
    let mut read = 0;
    let asked = |entry: &&ModEntry| how.only.is_none_or(|only| only == entry.id);
    for entry in scope.list.mods.iter().filter(asked) {
        if cancel.is_cancelled() {
            return Outcome::Cancelled;
        }
        let step = plan.steps.iter().find(|step| step.id == entry.id);
        let missing = plan.missing.iter().any(|missing| missing.id == entry.id);
        let listed = before.lists(&scope, &entry.name);
        let there = before.has_folder(&scope, &entry.name);
        if has(&scope.present, &entry.name) {
            todo.present += 1;
        } else if (step.is_some() || missing) && there && !listed && !again(entry) {
            todo.left.push(not_in(
                entry,
                "a folder of this name is in the Instance, and the Profile does not list it",
            ));
        } else if let Some(step) = step {
            let label = format!("reading the archive of {}", entry.name);
            progress.report(&Event::new(label, read, plan.steps.len() as u64));
            read += 1;
            let archive = scope.downloads.join(&step.archive);
            let new = before.half.as_ref().filter(|half| !half.keeps);
            todo.steps.push(Step {
                id: step.id.clone(),
                name: step.name.clone(),
                from: scope.from.get(&step.id).cloned(),
                archive: step.archive.clone(),
                below: match &step.place {
                    Place::Top => None,
                    Place::After(other) => Some(other.clone()),
                },
                enabled: step.enabled,
                keeps: listed && new.is_none_or(|half| half.id != entry.id),
                replaces: listed || there,
                answer: installers.answer(&scope, entry, &archive, how.ask),
            });
        } else if missing {
            todo.missing.push(not_in(entry, why_missing(&scope, entry)));
        } else if let Some(who) = maker(&entry.source).filter(|_| entry.enabled) {
            todo.elsewhere.push(not_in(entry, who));
        }
    }
    let coming = todo.steps.iter().filter(|step| step.goes() && step.enabled);
    let coming: Vec<String> = coming.map(|step| step.name.clone()).collect();
    todo.picks = match lay(&scope, &coming, false) {
        Ok(picks) => picks,
        Err(failure) => return Outcome::Failed(failure),
    };
    if !todo.changes() && !todo.picks.set.is_empty() {
        todo.by_hand.push(format!(
            "the list picks the mods that win these groups of files, and the Profile does not have the picks; `raul picks \
             set` sets one: {}",
            todo.picks.set.join(", ")
        ));
    }
    Outcome::Completed((scope, todo))
}

fn why_missing(scope: &Scope, entry: &ModEntry) -> String {
    let mut unfit = scope.staged.unfit.iter();
    match (
        unfit.find(|file| file.id == entry.id),
        entry.source.file_name(),
    ) {
        (Some(file), _) => format!("`{}` is another file: {}", file.archive, file.why),
        (None, Some(file)) => format!("`{file}` is not there"),
        (None, None) => "its archive is not there".to_owned(),
    }
}

/// What makes a Mod that has no archive.
fn maker(source: &Source) -> Option<String> {
    match source {
        Source::Tool { .. } => Some("`raul ttw install` makes it".to_owned()),
        Source::Generated { .. } => {
            Some("`raul lod generate` makes it when the other mods are in".to_owned())
        }
        Source::Addon { id } => Some(format!("it is the add-on `{id}`")),
        Source::Nexus { .. } | Source::Url { .. } | Source::Manual { .. } => None,
    }
}

/// Puts the picks of the list into the Profile, or with `write` off says what would become of them once the Mods
/// `coming` are in, too.
pub fn lay(scope: &Scope, coming: &[String], write: bool) -> Result<LaidPicks, Failure> {
    if scope.list.picks.is_empty() {
        return Ok(LaidPicks::default());
    }
    let target = Target {
        instance: scope.root.clone(),
        profile: Some(scope.profile.clone()),
    };
    let now = if scope.new_profile {
        Ok(picks::Now::of_new_profile(&scope.root))
    } else {
        picks::now(&target)
    };
    let mut now = now.map_err(|error| failure_of(&error))?;
    now.mods.extend_from_slice(coming);
    let (laid, says) = lay_picks(&scope.list, &now.picks, &now.rules, &now.mods)
        .map_err(|error| Failure::refused(error.to_string()))?;
    if write {
        picks::replace(&target, &laid).map_err(|error| failure_of(&error))?;
    }
    Ok(says)
}

/// How a plan says that the Profile is made.
pub fn makes_profile(name: &str) -> String {
    format!("make the Profile `{name}` for the list")
}

fn by_hand(scope: &Scope) -> Vec<String> {
    let mut says = scope.notes.clone();
    let hides = scope
        .list
        .mods
        .iter()
        .filter(|entry| !entry.hide.is_empty());
    let hides: Vec<String> = hides.map(|entry| entry.name.clone()).collect();
    if !hides.is_empty() {
        says.push(format!(
            "the list hides files of {}, and they are not hidden; `raul mods hide` hides one: {}",
            crate::instance::plural(hides.len(), "mod"),
            crate::packages::some_of(&hides)
        ));
    }
    says
}

impl Todo {
    /// How many of the new Mods each list below brings, in one line. None for a list on no other one.
    fn lists_below(&self) -> Option<String> {
        let new = self
            .steps
            .iter()
            .filter(|step| step.goes() && !step.replaces);
        let mut lists: Vec<(&str, usize)> = Vec::new();
        for from in new.filter_map(|step| step.from.as_deref()) {
            match lists.iter_mut().find(|(list, _)| *list == from) {
                Some((_, count)) => *count += 1,
                None => lists.push((from, 1)),
            }
        }
        let counted: Vec<String> = lists
            .iter()
            .map(|(list, count)| format!("{count} from `{list}`"))
            .collect();
        (!counted.is_empty()).then(|| {
            format!(
                "of them, the lists that this one is based on add {}",
                counted.join(", ")
            )
        })
    }

    /// Whether there is anything to change.
    pub fn changes(&self) -> bool {
        self.undo.is_some() || self.adopt || self.after.due || self.steps.iter().any(Step::goes)
    }

    /// What an install changes, one line each. None when it changes nothing.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(undo) = &self.undo {
            lines.push(put_back(undo));
        }
        if self.new_profile && self.changes() {
            lines.push(makes_profile(&self.profile));
        }
        if self.adopt {
            lines.push(format!(
                "list {TTW} in the Profile `{}`, switched on, because the list needs it",
                self.profile
            ));
        }
        if let Some((name, true)) = &self.done_before {
            lines.push(format!(
                "switch the mod `{name}` off, as the list says; the last run stopped before that"
            ));
        }
        let named = |wanted: &dyn Fn(&Step) -> bool| {
            let steps = self.steps.iter().filter(|step| step.goes() && wanted(step));
            steps.map(|step| step.name.clone()).collect::<Vec<_>>()
        };
        let some_of = crate::packages::some_of;
        let new = named(&|step| !step.replaces);
        if !new.is_empty() {
            lines.push(format!(
                "install {} into the Profile `{}`, in the order of the list: {}",
                crate::instance::plural(new.len(), "mod"),
                self.profile,
                some_of(&new)
            ));
            lines.extend(self.lists_below());
        }
        for step in self
            .steps
            .iter()
            .filter(|step| step.goes() && step.replaces)
        {
            lines.push(format!(
                "reinstall the mod `{}`; the files that it has now go to the trash",
                step.name
            ));
        }
        let off = named(&|step| !step.enabled && !step.keeps);
        if !off.is_empty() {
            lines.push(format!(
                "leave {} of them switched off, as the list says: {}",
                off.len(),
                some_of(&off)
            ));
        }
        let answered = named(&|step| matches!(step.answer, Answer::With(_)));
        if !answered.is_empty() {
            lines.push(format!(
                "answer the installers of {} of them as `raul modlist choices {}` shows: {}",
                answered.len(),
                self.called,
                some_of(&answered)
            ));
        }
        if self.changes() && self.after.groups {
            lines.push("put what is new into the groups of the list".to_owned());
        }
        if self.changes() && self.after.sort {
            lines.push("sort the Load order by the rules of the masterlist".to_owned());
        }
        if self.changes() && !self.picks.set.is_empty() {
            lines.push(format!(
                "let the mods that the list picks win these groups of files: {}",
                self.picks.set.join(", ")
            ));
        }
        lines
    }

    /// What an install leaves out as far as anybody knows now, one line each, for a person who looks at the plan.
    pub fn notes(&self) -> Vec<String> {
        let mut notes = Vec::new();
        for step in &self.steps {
            match &step.answer {
                Answer::Nothing | Answer::With(_) => {}
                Answer::Waits(why) => notes.push(format!(
                    "`{}` stays out as long as nobody answers its installer: {why}. `raul modlist choices {} --mod {}` \
                     shows the questions and keeps your answers",
                    step.name, self.called, step.id
                )),
                Answer::Unread(why) => notes.push(format!(
                    "`{}` stays out, because its archive cannot be read: {why}",
                    step.name
                )),
            }
        }
        notes.extend(self.left.iter().map(|left| {
            format!(
                "`{}` is left as it is: {}. {}",
                left.name,
                left.why,
                self.taken_over(left)
            )
        }));
        if !self.picks.kept.is_empty() {
            notes.push(format!(
                "your own picks stay for these groups of files, where the list picks another mod: {}",
                self.picks.kept.join(", ")
            ));
        }
        notes.extend(self.by_hand.iter().cloned());
        notes
    }

    /// The Mods that have no archive, in one line.
    pub fn without_archive(&self) -> Option<String> {
        let names: Vec<String> = self.missing.iter().map(|gone| gone.name.clone()).collect();
        (!names.is_empty()).then(|| {
            format!(
                "{} {} no archive in {}, and `raul modlist fetch {}` gets {}: {}",
                crate::instance::plural(names.len(), "mod"),
                if names.len() == 1 { "has" } else { "have" },
                self.downloads,
                self.called,
                if names.len() == 1 { "it" } else { "them" },
                crate::packages::some_of(&names)
            )
        })
    }

    /// How a Mod whose folder is there becomes one of the Profile. Its name is not in the command: a shell could run a part
    /// of a name that somebody else chose.
    fn taken_over(&self, left: &NotGot) -> String {
        format!(
            "`raul mods adopt` with its name lists it, and `raul modlist install {} --only {} --again` puts the one of the \
             list in its place",
            self.called, left.id
        )
    }
}

/// What becomes of a change that was cut off.
pub fn put_back(undo: &NextUndo) -> String {
    match undo.kind.as_str() {
        "install" => format!(
            "take the mod `{}` out again, whose install was cut off before its end",
            undo.r#mod
        ),
        _ if !undo.r#mod.is_empty() => format!(
            "restore the mod `{}` as it was; its last change was cut off before its end",
            undo.r#mod
        ),
        _ if undo.profile.is_empty() => {
            "restore the Instance as it was before its last change, which was cut off before its end".to_owned()
        }
        _ => format!(
            "restore the Profile `{}` as it was before its last change, which was cut off before its end",
            undo.profile
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_to_a_mod_that_was_cut_off_is_named_with_the_mod() {
        let undo = NextUndo {
            journal: "1".to_owned(),
            kind: "lifecycle".to_owned(),
            r#mod: "Roads".to_owned(),
            profile: "Default".to_owned(),
            label: String::new(),
            at_ms: 0,
            cut_off: true,
        };
        assert_eq!(
            put_back(&undo),
            "restore the mod `Roads` as it was; its last change was cut off before its end"
        );
    }
}
