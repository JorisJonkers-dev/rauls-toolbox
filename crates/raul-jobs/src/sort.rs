// SPDX-License-Identifier: GPL-3.0-only

//! The Load order: `raul sort`, and `check`, `files` and `rules` below it.
//!
//! The rules are in `loot-api` and `nvmod-api`. A sort is a plan first: the plan holds the order it found and the order
//! it proposes, and the apply writes exactly that order. The write is in the journal of the Instance.

mod check;
mod files;
mod rules;
mod says;
pub(crate) mod source;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;

use loot_api::api::without_home;
use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::loadorder::{self, SortMode};
use nvmod_api::sort_apply::{self, KeepOrderRequest, Slot, WriteOrderRequest};
use raul_job::{Face, Faces, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::instance::{UNDO, game_of_instance};
use crate::nvmod::{carry, needs_staging};
use crate::on_instance::{NamesInstance, on_instance};
use says::{RulesFrom, RulesSay};
pub(crate) use source::Source;

/// The feature page of every job here.
const PAGE: &str = "load-order-sorting";

/// How `sort` orders the plugins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// The whole sort: the order that LOOT would make.
    #[default]
    Full,
    /// Keep the order there is, and move only the plugins that break a rule.
    Minimal,
    /// Keep the order there is, and only set the file times of the plugins to it.
    Keep,
}

/// What `sort` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SortIn {
    /// The name of the Instance to sort. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile to sort. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// How to order the plugins: `full` for the whole sort, `minimal` to move only the plugins that break a rule,
    /// `keep` to keep the order and only set the file times to it.
    pub mode: Mode,
    /// A masterlist file to sort with. Without it, the one that this Raul pins, downloaded when it is not here yet.
    pub masterlist: Option<PathBuf>,
}

impl NamesInstance for SortIn {
    fn instance(&self) -> Option<&str> {
        self.instance.as_deref()
    }
}

/// A plugin and whether it is active.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Placed {
    /// The plugin.
    pub plugin: String,
    /// Whether it is active.
    pub active: bool,
}

impl From<&Slot> for Placed {
    fn from(slot: &Slot) -> Self {
        Self {
            plugin: slot.name.clone(),
            active: slot.active,
        }
    }
}

/// A plugin that gets another place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MovedPlugin {
    /// The plugin.
    pub plugin: String,
    /// Its place before, counted from 1.
    pub from: usize,
    /// Its place now, counted from 1.
    pub to: usize,
    /// The rule that moves it, when the sort names one.
    pub why: Option<String>,
}

impl MovedPlugin {
    /// The move in one line.
    fn line(&self) -> String {
        let why = self
            .why
            .as_ref()
            .map_or_else(String::new, |why| format!(", {why}"));
        format!(
            "move {} from {} to {}{why}",
            self.plugin, self.from, self.to
        )
    }
}

/// The fewest moves that make `proposed` of `found`, each with the first reason that `explained` has for it.
fn moves(
    found: &[Slot],
    proposed: &[Slot],
    explained: &[loot_api::api::PluginMove],
) -> Vec<MovedPlugin> {
    let why = |plugin: &str| {
        let explained = explained
            .iter()
            .find(|e| e.plugin.eq_ignore_ascii_case(plugin))?;
        let reason = explained.reasons.first()?;
        let side = if reason.later { "after" } else { "before" };
        Some(format!(
            "to load {side} {} ({})",
            reason.other,
            reason.reason.label().replace('-', " ")
        ))
    };
    sort_apply::moved(found, proposed)
        .into_iter()
        .map(|moved| MovedPlugin {
            why: why(&moved.plugin),
            plugin: moved.plugin,
            from: moved.from,
            to: moved.to,
        })
        .collect()
}

/// What a sort would do. It holds the order it found, so a plan is refused when the order is another one by the time
/// it is applied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SortPlan {
    profile: String,
    masterlist: Option<PathBuf>,
    found: Vec<Placed>,
    proposed: Vec<Placed>,
    moved: Vec<MovedPlugin>,
    times_stale: bool,
    says: Option<RulesSay>,
}

impl SortPlan {
    /// The changes, one line each. None when the order is sorted and the file times follow it.
    fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self.moved.iter().map(MovedPlugin::line).collect();
        if self.found != self.proposed {
            lines.push(format!(
                "write plugins.txt and loadorder.txt of the Profile `{}`",
                self.profile
            ));
        }
        if self.found != self.proposed || self.times_stale {
            lines.push("set the file times of the plugins to their place in the order".to_owned());
        }
        lines
    }
}

/// What `sort` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Sorted {
    /// The Profile.
    pub profile: String,
    /// The masterlist file that it was sorted with. None when the order was kept.
    pub masterlist: Option<PathBuf>,
    /// The Load order now.
    pub order: Vec<Placed>,
    /// The plugins that were moved: the fewest that make the new order of the old one.
    pub moved: Vec<MovedPlugin>,
    /// Whether `plugins.txt` or `loadorder.txt` was written.
    pub lists_written: bool,
    /// How many plugins got a new file time.
    pub times_set: usize,
    /// Whether the change is in the journal of the Instance, so that one undo takes it back.
    pub undo: bool,
    /// What the rules say about the plugins. None when the order was kept.
    pub says: Option<RulesSay>,
}

impl Sorted {
    fn text(&self) -> String {
        let mut lines = vec![format!(
            "Profile `{}`: {} plugins, {}",
            self.profile,
            self.order.len(),
            if self.undo {
                format!("{} moved", self.moved.len())
            } else {
                "nothing to change".to_owned()
            }
        )];
        lines.extend(self.moved.iter().map(MovedPlugin::line));
        if self.times_set > 0 {
            lines.push(format!("{} plugin file times set", self.times_set));
        }
        if let (Some(says), Some(masterlist)) = (&self.says, &self.masterlist) {
            lines.extend(says.lines(masterlist));
        }
        if self.undo {
            lines.push(format!("undo with `{UNDO}`"));
        }
        without_home(&lines.join("\n"))
    }
}

fn plan(
    source: &Source,
    instance: &KnownInstance,
    request: &SortIn,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Planned<SortPlan>, Failure> {
    let mode = match request.mode {
        Mode::Full => Some(SortMode::Full),
        Mode::Minimal => Some(SortMode::Minimal),
        Mode::Keep => None,
    };
    if mode.is_none() && request.masterlist.is_some() {
        return Outcome::Failed(Failure::invalid(
            "`--mode keep` keeps the order as it is, so it takes no masterlist",
        ));
    }
    if let Err(failure) = needs_staging(instance, request.profile.as_deref()) {
        return Outcome::Failed(failure);
    }
    let of_profile = KeepOrderRequest {
        instance: instance.folder.clone(),
        profile: request.profile.clone(),
    };
    let found = match carry(
        progress,
        cancel,
        |_, _| sort_apply::order(&of_profile).map(nvmod_api::Outcome::Done),
        |found| found,
    ) {
        Outcome::Completed(found) => found,
        Outcome::Cancelled => return Outcome::Cancelled,
        Outcome::Failed(failure) => return Outcome::Failed(failure),
    };
    let placed = |slots: &[Slot]| slots.iter().map(Placed::from).collect::<Vec<_>>();
    let mut plan = SortPlan {
        masterlist: None,
        found: placed(&found.slots),
        proposed: placed(&found.slots),
        moved: Vec::new(),
        times_stale: found.times_stale,
        says: None,
        profile: found.profile,
    };
    if let Some(mode) = mode {
        let source = source.for_game(game_of_instance(instance));
        let (masterlist, older) =
            match source.masterlist(request.masterlist.as_deref(), &instance.folder, progress) {
                Ok(found) => found,
                Err(failure) => return Outcome::Failed(failure),
            };
        let sort = loadorder::SortRequest {
            instance: instance.folder.clone(),
            profile: Some(plan.profile.clone()),
            masterlist: masterlist.clone(),
            apply: false,
            mode,
        };
        let proposal = match carry(
            progress,
            cancel,
            |progress, cancel| loadorder::sort(&sort, progress, cancel),
            |sorted| sorted.proposal,
        ) {
            Outcome::Completed(proposal) => proposal,
            Outcome::Cancelled => return Outcome::Cancelled,
            Outcome::Failed(failure) => return Outcome::Failed(failure),
        };
        let from = RulesFrom::new(proposal.masterlist, source.version_of(&masterlist));
        plan.masterlist = Some(masterlist);
        plan.moved = moves(
            &proposal.current,
            &proposal.proposed,
            &proposal.output.explanations,
        );
        plan.proposed = placed(&proposal.proposed);
        plan.says = Some(RulesSay::of_sort(&proposal.output, from).noting(older));
    }
    Outcome::Completed(Planned {
        changes: plan.lines(),
        data: plan,
    })
}

fn apply(
    instance: &KnownInstance,
    plan: SortPlan,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Sorted, Failure> {
    let mut sorted = Sorted {
        lists_written: false,
        times_set: 0,
        undo: false,
        profile: plan.profile.clone(),
        masterlist: plan.masterlist.clone(),
        order: plan.proposed.clone(),
        moved: plan.moved.clone(),
        says: plan.says.clone(),
    };
    // A plan without a line was not shown to anybody, so it writes nothing either.
    if plan.lines().is_empty() {
        return Outcome::Completed(sorted);
    }
    let request = WriteOrderRequest {
        instance: instance.folder.clone(),
        profile: Some(plan.profile),
        order: plan
            .proposed
            .into_iter()
            .map(|placed| Slot {
                name: placed.plugin,
                active: placed.active,
            })
            .collect(),
    };
    carry(
        progress,
        cancel,
        |progress, cancel| sort_apply::write_order(&request, progress, cancel),
        |written| {
            sorted.lists_written = written.applied.lists_written;
            sorted.times_set = written.applied.stamped;
            sorted.undo = written.applied.journal.is_some();
            sorted
        },
    )
}

const HELP: &str = "Sorts the plugins of a Profile by the rules of the masterlist and by the masters that each plugin \
names. It shows the moves first and writes nothing without a yes; --dry-run only shows them. The masterlist is the \
one of the game of the Instance, New Vegas or Fallout 3, in the version that this Raul pins. It is downloaded when it is not on this machine yet; when that fails, an older one that is \
here is used, and a line says so. The Profile must have prepared mods, because the plugins are read from there. After \
a sort the file times of the plugins in the prepared mods follow the order. One undo takes the whole sort back.";

fn sort(env: &Env, source: &Source) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SortIn, Sorted>(
        &["sort"],
        "Sort the Load order of a Profile by the rules of the masterlist.",
        HELP,
        PAGE,
    )
    .changes(true)
    .path_param("masterlist")
    .param_faces("masterlist", files_faces())
    .finish()?;
    let source = source.clone();
    on_instance(
        env,
        spec,
        move |instance, request: &SortIn, progress, cancel| {
            hide_home(plan(&source, instance, request, progress, cancel))
        },
        |instance, _request: SortIn, data: SortPlan, progress, cancel| {
            hide_home(apply(instance, data, progress, cancel))
        },
        Sorted::text,
        |_| Verdict::Clean,
    )
}

/// The parameters that name the files of a Load order and of its rules.
const FILE_PARAMS: [&str; 7] = [
    "masterlist",
    "plugins",
    "data",
    "game_dir",
    "extra_data",
    "prelude",
    "userlist",
];

/// `outcome` with a failure that can be copied into a report: the home folder in it is a `~`.
fn hide_home<T>(outcome: Outcome<T, Failure>) -> Outcome<T, Failure> {
    match outcome {
        Outcome::Failed(mut failure) => {
            failure.summary = without_home(&failure.summary);
            Outcome::Failed(failure)
        }
        other => other,
    }
}

/// Who may name a file of this machine: a person, and no agent.
fn files_faces() -> Faces {
    Faces::only(Face::Cli).with(Face::Window)
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    family_with(env, &Source::of(env))
}

fn family_with(env: &Env, source: &Source) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(
            &["sort", "rules"],
            "The rules that a sort uses: the masterlist that this Raul pins.",
        )
        .job(sort(env, source)?)
        .job(check::check(env, source)?)
        .job(files::files()?)
        .job(rules::update(env, source)?)
        .job(rules::status(env, source)?))
}
