// SPDX-License-Identifier: GPL-3.0-only

//! What comes when the Mods of a list are in: the groups of the list, and the sort. Both can be done again, so a stop
//! costs nothing but the time.

use std::path::Path;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvmod_api::loadorder::{self, SortMode, SortRequest};
use nvmod_api::mods::{self, Change, ChangeRequest, Place, SeparatorOp, SeparatorRequest};
use raul_modlist::ModList;
use raul_modlist::groups::{Entry, Step, plan_groups};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::super::{completed, mods_of};
use crate::env::Env;
use crate::nvmod::carry;
use crate::sort::Source;

/// What came of putting the Mods into the groups of the list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Grouped {
    /// How many groups were made.
    pub made: usize,
    /// How many Mods got a place in one.
    pub moved: usize,
}

/// Switches a Mod of `profile` on or off, or moves it.
pub fn change(
    root: &Path,
    profile: &str,
    change: Change,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<(), Failure> {
    let request = ChangeRequest {
        instance: root.to_owned(),
        profile: Some(profile.to_owned()),
        change,
        dry_run: false,
    };
    let run = |progress: &mut dyn nvmod_api::Progress, cancel: &CancelToken| {
        mods::change(&request, progress, cancel)
    };
    match carry(progress, cancel, run, |_| ()) {
        // A change that a stop ended was put back.
        Outcome::Failed(_) if cancel.is_cancelled() => Outcome::Cancelled,
        ended => ended,
    }
}

/// The nearest Mod before `name` in the list that is in the group of both. A Mod whose archive came late then gets the
/// place above it that it would have if all had come at once.
fn below<'a>(list: &ModList, entries: &'a [Entry], name: &str) -> Option<&'a Entry> {
    let at = list
        .mods
        .iter()
        .position(|entry| entry.name.eq_ignore_ascii_case(name))?;
    let of = list.mods[at].group.as_deref()?;
    let group = list.groups.iter().find(|group| group.id == of)?;
    let same = list.mods[..at].iter().rev();
    same.filter(|other| other.group.as_deref() == Some(of))
        .find_map(|other| {
            entries.iter().find(|entry| {
                let there = entry.group.as_deref();
                !entry.separator
                    && entry.name.eq_ignore_ascii_case(&other.name)
                    && there.is_some_and(|there| there.eq_ignore_ascii_case(&group.title))
            })
        })
}

/// Puts the Mods of `list` into its groups: those called `fresh`, which an install just put in, and those in no group.
/// A Mod that the person put into a group stays there.
pub fn groups(
    root: &Path,
    profile: &str,
    list: &ModList,
    fresh: &[String],
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Grouped, Failure> {
    let rows = |progress: &mut dyn nvmod_api::Progress, cancel: &CancelToken| {
        mods_of(root, Some(profile), progress, cancel)
    };
    let rows = completed!(carry(progress, cancel, rows, |rows| rows.mods));
    let there = rows
        .iter()
        .map(|row| &row.row)
        .filter(|row| row.state != "foreign" && (row.installed || row.kind == "separator"));
    let entries: Vec<Entry> = there
        .map(|row| Entry {
            name: row.name.clone(),
            separator: row.kind == "separator",
            group: row.group.clone(),
        })
        .collect();
    let loose = entries
        .iter()
        .filter(|entry| !entry.separator && entry.group.is_none());
    let movable: Vec<String> = fresh
        .iter()
        .cloned()
        .chain(loose.map(|entry| entry.name.clone()))
        .collect();
    let steps = plan_groups(list, &entries, &movable);
    let total = steps.len() as u64;
    let mut done = Grouped::default();
    for (at, step) in steps.into_iter().enumerate() {
        progress.report(&Event::new(
            "putting the Mods into the groups of the list",
            at as u64,
            total,
        ));
        match step {
            Step::AddSeparator { label, after } => {
                let request = SeparatorRequest {
                    instance: root.to_owned(),
                    profile: Some(profile.to_owned()),
                    op: SeparatorOp::Add {
                        label,
                        to: after.map_or(Place::Top, Place::After),
                    },
                    all_profiles: false,
                    dry_run: false,
                };
                let run = |progress: &mut dyn nvmod_api::Progress, cancel: &CancelToken| {
                    mods::separator(&request, progress, cancel)
                };
                match carry(progress, cancel, run, |_| ()) {
                    Outcome::Failed(_) if cancel.is_cancelled() => return Outcome::Cancelled,
                    ended => completed!(ended),
                }
                done.made += 1;
            }
            Step::Move { name, separator } => {
                let below = below(list, &entries, &name);
                let to = Place::Before(below.map_or(separator, |below| below.name.clone()));
                completed!(change(
                    root,
                    profile,
                    Change::Move { name, to },
                    progress,
                    cancel
                ));
                done.moved += 1;
            }
        }
    }
    Outcome::Completed(done)
}

/// Sorts the Load order of `profile` by the rules of the masterlist, `given` or the one that Raul pins. Returns what a
/// person has to know about that one.
pub fn sort(
    env: &Env,
    root: &Path,
    profile: &str,
    given: Option<&Path>,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Option<String>, Failure> {
    let (masterlist, note) = match Source::of(env).masterlist(given, root, progress) {
        Ok(found) => found,
        Err(_) if cancel.is_cancelled() => return Outcome::Cancelled,
        Err(failure) => return Outcome::Failed(failure),
    };
    let request = SortRequest {
        instance: root.to_owned(),
        profile: Some(profile.to_owned()),
        masterlist,
        apply: true,
        mode: SortMode::Full,
    };
    let run = |progress: &mut dyn nvmod_api::Progress, cancel: &CancelToken| {
        loadorder::sort(&request, progress, cancel)
    };
    match carry(progress, cancel, run, |_| note) {
        Outcome::Failed(_) if cancel.is_cancelled() => Outcome::Cancelled,
        ended => ended,
    }
}
