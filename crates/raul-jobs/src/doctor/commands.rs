// SPDX-License-Identifier: GPL-3.0-only

//! What the commands with needs of their own can do on an Instance: play, sort and build the LOD. Each is asked for its
//! plan the way the command makes it, with nothing written and nothing started. Only a problem of the Instance itself
//! is a finding of the Doctor; that a command has to wait for something is not.

use nvbase_jobs::{CancelToken, Failure, First, Outcome, ProgressSink};
use nvmod_api::describe_open_error;
use nvmod_api::sort_apply::{KeepOrderRequest, order};
use nvmod_api::uniform::failure_of;
use nvmod_instance::NvmodInstance;
use raul_drivers::lod::on_folder::ProfileLod;
use schemars::JsonSchema;
use serde::Serialize;

use crate::env::{Env, KnownInstance};
use crate::nvmod::not_staged;
use crate::play;

/// Whether a command can do its work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum CommandState {
    /// It can.
    Ready,
    /// It would refuse, and `says` is why.
    Refused,
    /// Only the command itself can tell.
    NotChecked,
}

/// One command, and what it can do on this Instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CommandReady {
    /// The command, as a person types it.
    pub command: String,
    /// Whether it can do its work.
    pub state: CommandState,
    /// What it would work with, or why it cannot.
    pub says: String,
    /// The job that makes it ready, when there is one with a known request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<First>,
}

impl CommandReady {
    fn of(command: &str, can: Result<String, Failure>) -> Self {
        let (state, says, first) = match can {
            Ok(says) => (CommandState::Ready, says, None),
            Err(failure) => (CommandState::Refused, failure.summary, failure.first),
        };
        Self {
            command: command.to_owned(),
            state,
            says,
            first,
        }
    }

    pub(super) fn line(&self) -> String {
        let state = match self.state {
            CommandState::Ready => "ready",
            CommandState::Refused => "not ready",
            CommandState::NotChecked => "not checked",
        };
        format!("  {}: {state}: {}", self.command, self.says)
    }
}

/// What the commands can do on `instance` with `profile`. None when it was cancelled.
pub(super) fn commands(
    env: &Env,
    instance: &KnownInstance,
    profile: Option<&str>,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Option<Vec<CommandReady>> {
    let playing = match play::can_play(env, instance, profile, progress, cancel) {
        Outcome::Completed(Some(says)) => CommandReady::of("raul play", Ok(says)),
        Outcome::Completed(None) => CommandReady {
            command: "raul play".to_owned(),
            state: CommandState::NotChecked,
            says: "the Doctor starts no engine to ask it; `raul play --dry-run` does".to_owned(),
            first: None,
        },
        Outcome::Failed(failure) => CommandReady::of("raul play", Err(failure)),
        Outcome::Cancelled => return None,
    };
    Some(vec![
        playing,
        CommandReady::of("raul sort", sorting(instance, profile)),
        CommandReady::of("raul lod generate", building(instance, profile)),
    ])
}

fn plugins(count: usize) -> String {
    crate::instance::plural(count, "plugin")
}

/// Whether the Profile has its mods prepared, which a sort and a LOD run read.
fn staged(instance: &KnownInstance, profile: Option<&str>) -> Result<(), Failure> {
    let refused = |why: String| Failure::refused(why);
    let opened = NvmodInstance::open_read_only(&instance.folder)
        .map_err(|error| refused(describe_open_error(&instance.folder, &error)))?;
    let profile = opened
        .resolve_profile(profile)
        .map_err(|error| refused(error.to_string()))?;
    let Err(missing) = opened.staged_data(&profile) else {
        return Ok(());
    };
    let mut failure = not_staged(&instance.name, &missing);
    // Here it is one line of a report, which has no place for a command of its own.
    failure
        .summary
        .push_str("; `raul profile stage` prepares them");
    Err(failure)
}

fn sorting(instance: &KnownInstance, profile: Option<&str>) -> Result<String, Failure> {
    staged(instance, profile)?;
    let asked = KeepOrderRequest {
        instance: instance.folder.clone(),
        profile: profile.map(str::to_owned),
    };
    let order = order(&asked).map_err(|error| failure_of(&error))?;
    Ok(plugins(order.slots.len()))
}

fn building(instance: &KnownInstance, profile: Option<&str>) -> Result<String, Failure> {
    staged(instance, profile)?;
    let plan = ProfileLod::open(&instance.folder, profile)
        .and_then(|lod| lod.plan_of_run(&[], false))
        .map_err(Failure::refused)?;
    Ok(plugins(plan.plugins.len()))
}
