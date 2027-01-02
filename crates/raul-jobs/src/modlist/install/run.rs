// SPDX-License-Identifier: GPL-3.0-only

//! The install of a list: what a stopped run left, then each Mod in the order of the list, then the groups,
//! the sort and the picks.
//! Before a step begins, what it does is on the disk, so that the next run knows it after a stop at any point.

use std::path::{Path, PathBuf};

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvmod_api::downloads::{self, InstallChoices};
use nvmod_api::install::{
    InstallOutput, LimitOverrides, OnConflict, Placement, RollbackRequest, rollback,
};
use nvmod_api::mods::{self, AdoptRequest, Change};
use nvmod_api::profile::{self, CreateRequest};
use nvmod_instance::NvmodInstance;
use raul_drivers::ttw::MOD_NAME as TTW;
use raul_modlist::archives::check;
use raul_modlist::fomod::Answers;
use raul_modlist::picks::LaidPicks;
use raul_modlist::progress::{Doing, Progress};
use raul_modlist::watch::want_of;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::super::completed;
use super::super::get::NotGot;
use super::super::scope::{NamesScope, Scope};
use super::after::{Grouped, change, groups, sort};
use super::installers::{Answer, Installers};
use super::todo::{How, Step, Todo, cut_off, lay, look, put_back};
use crate::env::Env;
use crate::nvmod::carry;

/// A mod that went in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WentIn {
    /// The name of the mod in the list.
    pub id: String,
    /// The name of its folder in the Instance.
    pub name: String,
    /// The mod list below that brings it, when that is another one than the list itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The archive that it came from.
    pub archive: String,
    /// Whether it is new in the Profile and switched off, as the list says.
    pub off: bool,
}

/// What came of installing a list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Installed {
    /// The name of the list.
    pub list: String,
    /// The Profile.
    pub profile: String,
    /// The downloads folder.
    pub downloads: PathBuf,
    /// How many mods of the list the Profile had already.
    pub present: usize,
    /// What was put right before the first mod, one line each.
    pub first: Vec<String>,
    /// The mods that went in, in this order.
    pub went_in: Vec<WentIn>,
    /// The mods whose installer asks something that nobody answered.
    pub waiting: Vec<NotGot>,
    /// The mods that could not be installed.
    pub failed: Vec<NotGot>,
    /// The mods whose folder is there although the Profile does not list it.
    pub left: Vec<NotGot>,
    /// The mods without an archive.
    pub missing: Vec<NotGot>,
    /// The mods that something else makes.
    pub elsewhere: Vec<NotGot>,
    /// What came of putting the mods into the groups of the list. None when nothing was due.
    pub groups: Option<Grouped>,
    /// Whether the Load order was sorted.
    pub sorted: bool,
    /// What became of the picks of the list. None when nothing was due.
    pub picks: Option<LaidPicks>,
    /// What a person has to know about the groups, the sort or the picks, such as why one of them did not come.
    pub remarks: Vec<String>,
    /// Whether the groups, the sort or the picks did not come. The next run tries them again.
    pub unfinished: bool,
    /// What the list asks for and Raul does not do here, one sentence each.
    pub by_hand: Vec<String>,
}

/// Why a Mod is not in.
enum Out {
    Waits(String),
    Failed(String),
}

/// What a run works with.
struct Run<'a> {
    env: &'a Env,
    how: &'a How<'a>,
    installers: &'a Installers,
    scope: Scope,
    known: Progress,
}

/// Installs the list that `request` names, as `how` says. A stop leaves every Mod that is in, and the next run goes on.
pub fn install(
    env: &Env,
    folder: &Path,
    request: &impl NamesScope,
    how: &How,
    installers: &Installers,
    (progress, cancel): (&mut dyn ProgressSink, &CancelToken),
) -> Outcome<Installed, Failure> {
    let mut count = None;
    let ended = all(
        env,
        folder,
        request,
        how,
        installers,
        &mut count,
        (progress, cancel),
    );
    if matches!(ended, Outcome::Cancelled) {
        let said = match count {
            Some((there, all)) => {
                let verb = if there == 1 { "is" } else { "are" };
                let all = crate::instance::plural(all, "mod");
                format!("stopped; {there} of {all} {verb} in, and the same command goes on")
            }
            None => "stopped; the same command goes on".to_owned(),
        };
        progress.report(&Event::new(said, 0, 0));
    }
    ended
}

fn failed(why: String) -> Failure {
    Failure::failed(why)
}

fn all(
    env: &Env,
    folder: &Path,
    request: &impl NamesScope,
    how: &How,
    installers: &Installers,
    count: &mut Option<(usize, usize)>,
    (progress, cancel): (&mut dyn ProgressSink, &CancelToken),
) -> Outcome<Installed, Failure> {
    let look = |progress: &mut dyn ProgressSink| {
        look(env, folder, request, how, installers, (progress, cancel))
    };
    let mut done = Installed::default();
    let (mut scope, mut todo) = completed!(look(progress));
    while let Some(undo) = &todo.undo {
        let request = RollbackRequest {
            instance: scope.root.clone(),
        };
        let back = |progress: &mut dyn nvmod_api::Progress, cancel: &CancelToken| {
            rollback(&request, progress, cancel)
        };
        completed!(carry(progress, cancel, back, |_| ()));
        done.first.push(put_back(undo));
        // What is there now is known only when it is looked at again.
        (scope, todo) = completed!(look(progress));
    }
    if todo.new_profile && todo.changes() {
        let make = CreateRequest {
            instance: scope.root.clone(),
            name: Some(scope.profile.clone()),
        };
        let run = |progress: &mut dyn nvmod_api::Progress, cancel: &CancelToken| {
            profile::create(&make, progress, cancel)
        };
        completed!(carry(progress, cancel, run, |_| ()));
        let name = &scope.profile;
        let active = NvmodInstance::open_read_only(&scope.root)
            .is_ok_and(|instance| instance.active_profile().as_ref() == Some(name));
        // The name comes from the list, so it is in no command that a person may copy into a shell.
        let select = if active {
            ""
        } else {
            "; `raul profile select` makes it the active one"
        };
        done.first
            .push(format!("the Profile `{name}` is made{select}"));
        (scope, todo) = completed!(look(progress));
    }
    let known = match Progress::load(&scope.root, &scope.list.id, &scope.profile) {
        Ok(known) => known,
        Err(why) => return Outcome::Failed(Failure::refused(why)),
    };
    let mut run = Run {
        env,
        how,
        installers,
        scope,
        known,
    };
    let total = todo.present + todo.steps.len();
    *count = Some((todo.present, total));
    completed!(run.first(&todo, &mut done, progress, cancel));
    for (at, step) in todo.steps.iter().enumerate() {
        if cancel.is_cancelled() {
            return Outcome::Cancelled;
        }
        let label = format!("installing {}", step.name);
        progress.report(&Event::new(label, at as u64, todo.steps.len() as u64));
        let not_in = |why| NotGot {
            id: step.id.clone(),
            name: step.name.clone(),
            why,
        };
        match completed!(run.step(step, progress, cancel)) {
            Ok(()) => {
                done.went_in.push(WentIn {
                    id: step.id.clone(),
                    name: step.name.clone(),
                    from: step.from.clone(),
                    archive: step.archive.clone(),
                    off: !step.enabled && !step.keeps,
                });
                *count = Some((todo.present + done.went_in.len(), total));
            }
            Err(Out::Waits(why)) => done.waiting.push(not_in(why)),
            Err(Out::Failed(why)) => done.failed.push(not_in(why)),
        }
    }
    completed!(run.last(&todo, &mut done, progress, cancel));
    done.list = run.scope.list.id;
    done.profile = run.scope.profile;
    done.downloads = run.scope.downloads;
    done.present = todo.present;
    done.left = todo.left;
    done.missing = todo.missing;
    done.elsewhere = todo.elsewhere;
    done.by_hand = todo.by_hand;
    Outcome::Completed(done)
}

/// The value of a write to the state file, or the end of the function.
macro_rules! kept {
    ($written:expr) => {
        if let Err(why) = $written {
            return Outcome::Failed(failed(format!(
                "how far the install is cannot be written: {why}. What is in stays, and the same command goes on"
            )));
        }
    };
}

impl Run<'_> {
    /// What comes before the first Mod.
    fn first(
        &mut self,
        todo: &Todo,
        done: &mut Installed,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<(), Failure> {
        if todo.adopt {
            kept!(self.known.is_due());
            let adopt = AdoptRequest {
                instance: self.scope.root.clone(),
                profile: Some(self.scope.profile.clone()),
                name: TTW.to_owned(),
                enabled: true,
                to: None,
                dry_run: false,
            };
            let run = |progress: &mut dyn nvmod_api::Progress, cancel: &CancelToken| {
                mods::adopt(&adopt, progress, cancel)
            };
            match carry(progress, cancel, run, |_| ()) {
                Outcome::Failed(_) if cancel.is_cancelled() => return Outcome::Cancelled,
                ended => completed!(ended),
            }
            done.first.push(format!("the Profile lists {TTW} now"));
        }
        if let Some((name, off)) = &todo.done_before {
            if *off {
                completed!(self.switch_off(name, progress, cancel));
                done.first.push(format!(
                    "the mod `{name}` is switched off, as the list says"
                ));
            }
            kept!(self.known.is_in());
        }
        Outcome::Completed(())
    }

    fn switch_off(
        &self,
        name: &str,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<(), Failure> {
        let mods = vec![name.to_owned()];
        let (root, profile) = (&self.scope.root, &self.scope.profile);
        match change(root, profile, Change::Disable { mods }, progress, cancel) {
            // The next run knows that this is what is left, so this one goes no further.
            Outcome::Failed(why) => Outcome::Failed(failed(format!(
                "the mod `{name}` is in, and it could not be switched off as the list says: {}. The same command goes on",
                why.summary
            ))),
            ended => ended,
        }
    }

    /// Installs one Mod. What it does is written before it begins and after it ended.
    fn step(
        &mut self,
        step: &Step,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Result<(), Out>, Failure> {
        let out = |why| Outcome::Completed(Err(why));
        let scope = &self.scope;
        let entry = match scope.entry(&step.id) {
            Ok(entry) => entry,
            Err(error) => return out(Out::Failed(error.summary)),
        };
        let archive = scope.downloads.join(&step.archive);
        if let Some(Err(why)) = want_of(entry).map(|want| check(&archive, &want)) {
            let why = format!(
                "`{}` is not the file that the list means: {why}",
                step.archive
            );
            return out(Out::Failed(why));
        }
        // A Mod that went in before this one can change what the installer asks.
        let answers = match self.installers.answer(scope, entry, &archive, self.how.ask) {
            Answer::Nothing => None,
            Answer::With(answers) => Some(answers),
            Answer::Waits(why) => return out(Out::Waits(why)),
            Answer::Unread(why) => return out(Out::Failed(why)),
        };
        let choices = entry
            .fomod
            .as_ref()
            .zip(answers.as_ref())
            .map(|(list, answers)| {
                let custom = scope.own.mods.contains_key(&entry.id) && list.is_custom(answers);
                if custom { "custom" } else { "recommended" }.to_owned()
            });
        kept!(self.known.begin(Doing {
            id: step.id.clone(),
            name: step.name.clone(),
            archive: step.archive.clone(),
            enabled: step.enabled,
            choices,
            keeps: step.keeps,
        }));
        match self.put(step, answers, progress, cancel) {
            Outcome::Completed(InstallOutput::Installed(_)) => {}
            Outcome::Completed(InstallOutput::Questions(open)) => {
                kept!(self.known.is_out());
                let open: Vec<String> = open.iter().map(|open| format!("`{}`", open.id)).collect();
                let why = format!("its installer asks {}", open.join(", "));
                return out(Out::Waits(why));
            }
            Outcome::Cancelled => return Outcome::Cancelled,
            Outcome::Failed(_) if cancel.is_cancelled() => return Outcome::Cancelled,
            Outcome::Failed(why) => {
                // A Mod that is half there is put back by the next run. Another change on top of it would be in the way.
                if completed!(cut_off(&self.scope.root, progress, cancel)).is_some() {
                    return Outcome::Failed(failed(format!(
                        "the install of `{}` failed: {}. The same command undoes that first and then goes on",
                        step.name, why.summary
                    )));
                }
                kept!(self.known.is_out());
                return out(Out::Failed(why.summary));
            }
        }
        if !step.enabled && !step.keeps {
            completed!(self.switch_off(&step.name, progress, cancel));
        }
        kept!(self.known.is_in());
        Outcome::Completed(Ok(()))
    }

    fn put(
        &self,
        step: &Step,
        answers: Option<Answers>,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<InstallOutput, Failure> {
        let request = downloads::InstallRequest {
            instance: self.scope.root.clone(),
            downloads: Some(self.scope.downloads.clone()),
            archive: step.archive.clone(),
            profile: Some(self.scope.profile.clone()),
            name: Some(step.name.clone()),
            dry_run: false,
            answers: None,
            placement: match &step.below {
                None => Placement::Top,
                Some(other) => Placement::After(other.clone()),
            },
            max_extract_bytes: None,
            extract_limits: LimitOverrides::default(),
        };
        let choices = InstallChoices {
            fomod_answers: answers,
            on_conflict: if step.replaces {
                OnConflict::Replace
            } else {
                OnConflict::Refuse
            },
            // Whoever made the list had the Mod in it.
            other_game: true,
        };
        let run = |progress: &mut dyn nvmod_api::Progress, cancel: &CancelToken| {
            downloads::install_with(&request, &choices, progress, cancel)
        };
        carry(progress, cancel, run, |done| done.install)
    }

    /// The groups, the sort and the picks, when something went in since they were done. The picks come last, because the
    /// first pick of a Profile records its Load order.
    fn last(
        &mut self,
        todo: &Todo,
        done: &mut Installed,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<(), Failure> {
        let Some(unfinished) = self.known.unfinished().cloned() else {
            return Outcome::Completed(());
        };
        if unfinished.due {
            let (root, profile) = (&self.scope.root, &self.scope.profile);
            if todo.after.groups {
                let list = &self.scope.list;
                match groups(root, profile, list, &unfinished.fresh, progress, cancel) {
                    Outcome::Completed(grouped) => done.groups = Some(grouped),
                    Outcome::Cancelled => return Outcome::Cancelled,
                    Outcome::Failed(why) => {
                        done.unfinished = true;
                        done.remarks.push(format!(
                            "the mods are not in the groups of the list: {}",
                            why.summary
                        ));
                    }
                }
            }
            if cancel.is_cancelled() {
                return Outcome::Cancelled;
            }
            if todo.after.sort {
                let given = self.how.masterlist;
                match sort(self.env, root, profile, given, progress, cancel) {
                    Outcome::Completed(note) => {
                        done.sorted = true;
                        done.remarks.extend(note);
                    }
                    Outcome::Cancelled => return Outcome::Cancelled,
                    Outcome::Failed(why) => {
                        done.unfinished = true;
                        done.remarks
                            .push(format!("the Load order is not sorted: {}", why.summary));
                    }
                }
            }
        }
        if unfinished.due && !self.scope.list.picks.is_empty() {
            if cancel.is_cancelled() {
                return Outcome::Cancelled;
            }
            match lay(&self.scope, &[], true) {
                Ok(picks) => done.picks = Some(picks),
                Err(why) => {
                    done.unfinished = true;
                    done.remarks.push(format!(
                        "the picks of the list are not set: {}",
                        why.summary
                    ));
                }
            }
        }
        if !done.unfinished {
            kept!(self.known.finish());
        }
        Outcome::Completed(())
    }
}
