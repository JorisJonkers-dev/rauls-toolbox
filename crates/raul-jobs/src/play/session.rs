// SPDX-License-Identifier: GPL-3.0-only

//! What `raul play` and `raul run` do around the program they start. The steps are those of `nvmod-api`; here is only
//! their order: prepare, start and wait, and then always finish, however the program ended.

use nvbase_digest::Sha256;
use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvbase_time::{Clock, SystemClock};
use nvmod_api::run::{self, PrepareRequest, RunPlan, Staging};
use nvmod_api::{mods, plugins};
use raul_core::game_ini::ttw;
use raul_core::playtime::duration_text;
use schemars::JsonSchema;
use serde::Serialize;

use crate::env::KnownInstance;
use crate::instance::json;
use crate::nvmod::carry;
use crate::seams::Program;

/// Goes on with what `outcome` completed with, and passes a cancel or a failure on.
pub(super) fn then<T, U>(
    outcome: Outcome<T, Failure>,
    next: impl FnOnce(T) -> Outcome<U, Failure>,
) -> Outcome<U, Failure> {
    match outcome {
        Outcome::Completed(done) => next(done),
        Outcome::Cancelled => Outcome::Cancelled,
        Outcome::Failed(failure) => Outcome::Failed(failure),
    }
}

/// The program of a run plan, with the whole environment of this one, which holds the display and the home folder.
pub(super) fn program(name: &str, plan: &RunPlan) -> Program {
    let command = &plan.command;
    Program {
        name: name.to_owned(),
        file: command.program.clone().into(),
        args: command.args.iter().map(Into::into).collect(),
        folder: Some(command.working_dir.clone()),
        env: command.env.clone(),
        whole_env: true,
        sha256: None,
        logged: false,
        // A game runs as long as somebody plays, and a program as long as somebody works in it.
        time_limit: None,
    }
}

/// The words of the command of `plan`.
pub(super) fn words(plan: &RunPlan) -> Vec<String> {
    let command = &plan.command;
    std::iter::once(&command.program)
        .chain(&command.args)
        .cloned()
        .collect()
}

/// The Profile that `plan` is for, which every program gets in its environment.
pub(super) fn profile_of(plan: &RunPlan) -> String {
    let named = plan.command.env.get("NVMOD_PROFILE");
    named.cloned().unwrap_or_default()
}

/// The Mod list and the Load order of a Profile, as a plan needs them.
pub(super) struct Lists {
    /// Their digest. It is in the plan of a start, which is out of date when one of them changed since.
    pub digest: String,
    /// How many plugins are active.
    pub active: usize,
    /// Whether the master of Tale of Two Wastelands is one of them, and there.
    pub ttw: bool,
}

/// The lists of `profile`.
pub(super) fn lists(
    instance: &KnownInstance,
    profile: &str,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Lists, Failure> {
    let mods = mods::ListRequest {
        instance: instance.folder.clone(),
        profile: Some(profile.to_owned()),
        category: None,
    };
    let plugins = plugins::ListRequest {
        instance: instance.folder.clone(),
        profile: Some(profile.to_owned()),
    };
    let mods = carry(
        progress,
        cancel,
        |progress, cancel| mods::list(&mods, progress, cancel),
        |listed| json(&listed).to_string(),
    );
    then(mods, |mods| {
        carry(
            progress,
            cancel,
            |progress, cancel| plugins::list(&plugins, progress, cancel),
            |listed| Lists {
                active: listed.plugins.iter().filter(|p| p.active).count(),
                ttw: listed
                    .plugins
                    .iter()
                    .any(|p| p.active && p.installed && p.name.eq_ignore_ascii_case(ttw::MASTER)),
                digest: Sha256::of(format!("{mods}\n{}", json(&listed)).as_bytes()).to_hex(),
            },
        )
    })
}

/// What happens to the prepared mods before `plan`, and in words when something does.
pub(super) fn staging(plan: &RunPlan, again: bool) -> (Staging, Option<String>) {
    if !plan.staging.builds() {
        return (Staging::Leave, None);
    }
    let staging = if again {
        Staging::Again
    } else {
        Staging::WhenOld
    };
    let tree = plan.staging.describe(&profile_of(plan));
    (staging, Some(tree))
}

/// A save file that is another one after the program ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SaveChange {
    /// The name of the file.
    pub name: String,
    /// `added`, `modified` or `removed`.
    pub change: String,
    /// The folder: `active` for the one the Profile saves to, `shared`, or `profile` and a name.
    pub folder: String,
    /// Whether the Profile was meant to change there.
    pub expected: bool,
}

/// What happened around a program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Around {
    /// How many files the prepared mods have, when they were prepared.
    pub staged: Option<u64>,
    /// The backup of the saves that was made before the start, by its id.
    pub backup: Option<String>,
    /// How long the program ran, in seconds.
    pub seconds: u64,
    /// How many files of the Profile the program changed in the Wine prefix. They are in the Profile now.
    pub collected: u64,
    /// The save files that are new, changed or gone.
    pub saves: Vec<SaveChange>,
    /// What to look at.
    pub warnings: Vec<String>,
    /// What was left out, and why.
    pub notes: Vec<String>,
}

/// Prepares as `request` says, calls `start`, which returns when its program has ended, and finishes. The answer has what
/// `start` returned.
pub(super) fn around<E>(
    request: &PrepareRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
    start: impl FnOnce(&mut dyn ProgressSink) -> E,
) -> Outcome<(Around, E), Failure> {
    let prepared = carry(
        progress,
        cancel,
        |progress, cancel| run::prepare(request, &*run::host_processes(), progress, cancel),
        |prepared| prepared,
    );
    let prepared = match prepared {
        Outcome::Completed(prepared) => prepared,
        Outcome::Cancelled => return Outcome::Cancelled,
        Outcome::Failed(failure) => return Outcome::Failed(failure),
    };
    let (staged, backup, notes) = (
        prepared.staged.map(|files| files as u64),
        prepared.backup.clone(),
        prepared.notes.clone(),
    );
    let began = SystemClock.now_secs();
    let ended = start(progress);
    let seconds = u64::try_from(SystemClock.now_secs() - began).unwrap_or(0);
    let finished = prepared.finish();
    let around = Around {
        staged,
        backup,
        seconds,
        collected: finished.collected as u64,
        saves: finished
            .saves
            .into_iter()
            .map(|change| SaveChange {
                name: change.name,
                change: change.kind.to_owned(),
                folder: change.folder,
                expected: change.expected,
            })
            .collect(),
        warnings: finished.warnings,
        notes,
    };
    Outcome::Completed((around, ended))
}

impl Around {
    /// How long the program ran, in words.
    pub(super) fn time(&self) -> String {
        duration_text(self.seconds)
    }

    /// What a person reads of it, one line for each thing that happened.
    pub(super) fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        lines.extend(
            self.backup
                .as_ref()
                .map(|id| format!("the saves of before are in the backup `{id}`")),
        );
        let saved = |change: &str| {
            let of = |c: &&SaveChange| c.expected && c.change == change;
            self.saves.iter().filter(of).count()
        };
        let (new, changed) = (saved("added"), saved("modified"));
        if new + changed > 0 {
            lines.push(format!(
                "saves: {}, {changed} changed",
                crate::instance::plural(new, "new file")
            ));
        }
        if self.collected > 0 {
            lines.push(format!(
                "{} of the INIs and the plugin list {} in the Profile now",
                crate::instance::plural(self.collected, "change"),
                if self.collected == 1 { "is" } else { "are" }
            ));
        }
        lines.extend(self.notes.iter().map(|note| format!("note: {note}")));
        lines.extend(self.warnings.iter().map(|why| format!("warning: {why}")));
        lines
    }
}
