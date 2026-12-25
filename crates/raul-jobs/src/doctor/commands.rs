// SPDX-License-Identifier: GPL-3.0-only

//! What the commands with needs of their own can do on an Instance: play, sort and build the LOD. Each is asked for its
//! plan the way the command makes it, with nothing written and nothing started. Only a problem of the Instance itself
//! is a finding of the Doctor; that a command has to wait for something is not.

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::describe_open_error;
use nvmod_api::sort_apply::{KeepOrderRequest, order};
use nvmod_api::uniform::failure_of;
use nvmod_instance::NvmodInstance;
use raul_drivers::lod::on_folder::ProfileLod;
use schemars::JsonSchema;
use serde::Serialize;

use crate::env::{Env, KnownInstance};
use crate::inspect::staged_data;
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
}

impl CommandReady {
    fn of(command: &str, can: Result<String, Failure>) -> Self {
        let (state, says) = match can {
            Ok(says) => (CommandState::Ready, says),
            Err(failure) => (CommandState::Refused, failure.summary),
        };
        Self {
            command: command.to_owned(),
            state,
            says,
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
    format!("{count} plugin(s)")
}

/// Whether the Profile has a Staging tree, which a sort and a LOD run read.
fn staged(instance: &KnownInstance, profile: Option<&str>) -> Result<(), Failure> {
    let refused = |why: String| Failure::refused(why);
    let opened = NvmodInstance::open_read_only(&instance.folder)
        .map_err(|error| refused(describe_open_error(&instance.folder, &error)))?;
    let profile = opened
        .resolve_profile(profile)
        .map_err(|error| refused(error.to_string()))?;
    staged_data(&opened, &profile).map(|_| ())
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
