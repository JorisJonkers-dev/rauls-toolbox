// SPDX-License-Identifier: GPL-3.0-only

//! The stable point of a Profile: `raul profile stable`. The rules are in `raul_core::stable_point`.

use std::path::Path;
use std::sync::Arc;

use nvbase_time::{Clock, SystemClock};
use nvmod_api::{ErrorKind, JobError};
use raul_core::stable_point::{self, Refusal, Standing};
use raul_job::{Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::VERSIONS as PAGE;
use crate::env::Env;
use crate::instance::{Changed, Ran, Shown, changing, clean, names_instance, reading};
use crate::packages::{undo_lines, when};

/// What the commands of `profile stable` are asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct StableRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

names_instance!(StableRequest);

/// The stable point of a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct StableShown {
    /// The Profile.
    pub profile: String,
    /// When it was recorded as stable, in seconds since 1970. None when it never was.
    pub recorded_at: Option<u64>,
    /// The changes since, the newest first: what `profile stable revert` undoes.
    pub since: Vec<String>,
    /// Whether the Mods and plugins of now are those of the stable point. None when that is not known.
    pub same_setup: Option<bool>,
    /// Why the Profile cannot be taken back to it. None when it can.
    pub problem: Option<String>,
}

fn told(why: &Refusal) -> JobError {
    let kind = match why.code {
        "failed" => ErrorKind::Failed,
        "unreadable" => ErrorKind::Corrupt,
        _ => ErrorKind::Refused,
    };
    JobError::new(kind, "profile.stable", super::lower(&why.summary))
}

fn profile(folder: &Path, request: &StableRequest) -> Result<String, JobError> {
    stable_point::resolve_profile(folder, request.profile.as_deref()).map_err(|e| told(&e))
}

fn time(secs: u64) -> String {
    when(secs.saturating_mul(1000))
}

/// The changes of the journal since the point, one line each.
fn since(standing: &Standing) -> Vec<String> {
    standing
        .later
        .iter()
        .map(|change| undo_lines(change).join("; "))
        .collect()
}

fn shown(folder: &Path, request: &StableRequest) -> Result<StableShown, JobError> {
    let profile = profile(folder, request)?;
    let point = stable_point::get(folder, &profile).map_err(|e| told(&e))?;
    let mut shown = StableShown {
        profile,
        recorded_at: point.map(|point| point.at_secs),
        since: Vec::new(),
        same_setup: None,
        problem: None,
    };
    match stable_point::standing(folder, &shown.profile) {
        Ok(Some(standing)) => {
            shown.since = since(&standing);
            shown.same_setup = standing.same_setup;
            shown.problem = elsewhere(&standing);
        }
        Ok(None) => {}
        Err(why) => shown.problem = Some(super::lower(&why.summary)),
    }
    Ok(shown)
}

/// Why undoing the changes of the journal does not bring the stable setup back, when that is certain before.
fn elsewhere(standing: &Standing) -> Option<String> {
    (standing.later.is_empty() && standing.same_setup == Some(false)).then(|| {
        "the Mods or plugins are not those of the stable setup, and no change that can be undone came after it: a restored \
         snapshot, a version or another program changed them. `raul backup list` and `raul profile versions list` show \
         what can be brought back"
            .to_owned()
    })
}

fn show_text(shown: &StableShown) -> String {
    let profile = &shown.profile;
    let Some(at) = shown.recorded_at else {
        return format!(
            "the Profile `{profile}` has no stable point yet; when it runs well, `raul profile stable record` records it"
        );
    };
    let mut lines = vec![format!(
        "the Profile `{profile}` was recorded as stable at {}",
        time(at)
    )];
    if let Some(problem) = &shown.problem {
        lines.push(format!("it cannot be taken back to that: {problem}"));
    } else if shown.since.is_empty() {
        lines.push("nothing changed since".to_owned());
    } else {
        lines.push(format!(
            "{} change(s) since; `raul profile stable revert` does this, the newest first:",
            shown.since.len()
        ));
        lines.extend(shown.since.iter().map(|line| format!("  {line}")));
    }
    lines.join("\n")
}

/// `profile stable show`.
fn show(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<StableRequest, StableShown>(
        &["profile", "stable", "show"],
        "Show when a Profile was recorded as stable, and what changed since.",
        "Shows the last time that `raul profile stable record` recorded a Profile as stable, and every change since that \
         `raul profile stable revert` would undo. It says why when the Profile cannot be taken back. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &StableRequest, _, _| {
            shown(folder, request).map(nvmod_api::Outcome::Done)
        },
        |_, shown| shown,
        show_text,
        clean,
    ))
}

const ASKS: &str = "The command shows what it would do and asks first; --yes does not ask and --dry-run only shows.";

/// What `profile stable record` does, or would do.
#[derive(Debug, Serialize)]
struct Recorded {
    profile: String,
    /// The newest change that is not undone.
    journal: String,
    /// The point that it replaces, in seconds since 1970.
    replaces: Option<u64>,
    /// The time that was recorded, once it is.
    at: Option<u64>,
}

/// `profile stable record`.
fn record(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<StableRequest, Changed>(
        &["profile", "stable", "record"],
        "Record that a Profile is stable as it is now.",
        &format!(
            "Remembers that the Profile runs well as it is now, so that `raul profile stable revert` can take it back to \
             here. It takes your word for it and tests nothing. A Profile has one stable point: the one before is \
             forgotten. {ASKS}"
        ),
        PAGE,
    )
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &StableRequest, dry_run, _, _| -> Ran<Recorded> {
            let profile = profile(folder, request)?;
            let before = stable_point::get(folder, &profile).map_err(|e| told(&e))?;
            let mut recorded = Recorded {
                journal: stable_point::current_position(folder),
                replaces: before.map(|point| point.at_secs),
                at: None,
                profile,
            };
            if !dry_run {
                let now = u64::try_from(SystemClock.now_secs()).unwrap_or_default();
                let point =
                    stable_point::record(folder, &recorded.profile, now).map_err(|e| told(&e))?;
                recorded.at = Some(point.at_secs);
            }
            Ok(nvmod_api::Outcome::Done(recorded))
        },
        |recorded| {
            let mut lines = vec![format!(
                "record the Profile `{}` as stable as it is now",
                recorded.profile
            )];
            if let Some(at) = recorded.replaces {
                lines.push(format!(
                    "the stable point of {} is forgotten; the changes since it can still be undone one by one",
                    time(at)
                ));
            }
            Shown {
                profile: Some(recorded.profile.clone()),
                lines,
                undo: false,
            }
        },
    )
}

/// What `profile stable revert` does, or would do.
#[derive(Debug, Serialize)]
struct Reverted {
    profile: String,
    /// When the Profile was recorded as stable, in seconds since 1970.
    recorded_at: u64,
    /// The changes that are undone, by their entry in the journal.
    changes: Vec<String>,
    /// The same for a person.
    lines: Vec<String>,
    /// Files that someone added or changed since. They are in the trash of the Instance now.
    kept: Vec<String>,
    /// Whether the Mods and plugins are those of the stable point afterwards.
    same_setup: Option<bool>,
    done: bool,
}

/// `profile stable revert`.
fn revert(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<StableRequest, Changed>(
        &["profile", "stable", "revert"],
        "Take a Profile back to where it was recorded as stable.",
        &format!(
            "Undoes every change to the Instance since the Profile was recorded as stable, the newest first, as \
             `raul instance undo` does one at a time. An undone change can only be made again by hand. {ASKS} Exit code 2 \
             when the Profile has no stable point, or cannot be taken back to it: a change since belongs to another \
             Profile, or the history no longer reaches it."
        ),
        PAGE,
    )
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &StableRequest, dry_run, _, _| -> Ran<Reverted> {
            let profile = profile(folder, request)?;
            let refused = |why: String| JobError::new(ErrorKind::Refused, "profile.stable", why);
            let Some(standing) = stable_point::standing(folder, &profile).map_err(|e| told(&e))?
            else {
                return Err(refused(format!(
                    "the Profile `{profile}` has no stable point yet; when it runs well, `raul profile stable record` \
                     records it"
                )));
            };
            if let Some(why) = elsewhere(&standing) {
                return Err(refused(why));
            }
            let mut reverted = Reverted {
                recorded_at: standing.point.at_secs,
                changes: standing.later.iter().map(|c| c.journal.clone()).collect(),
                lines: since(&standing),
                kept: Vec::new(),
                same_setup: standing.same_setup,
                done: !dry_run,
                profile,
            };
            if !dry_run && !reverted.changes.is_empty() {
                let back =
                    stable_point::go_back(folder, &reverted.profile).map_err(|e| told(&e))?;
                reverted.kept = back.kept;
                let after =
                    stable_point::standing(folder, &reverted.profile).map_err(|e| told(&e))?;
                reverted.same_setup = after.and_then(|after| after.same_setup);
            }
            Ok(nvmod_api::Outcome::Done(reverted))
        },
        revert_shown,
    )
}

fn revert_shown(reverted: &Reverted) -> Shown {
    let mut lines = Vec::new();
    if !reverted.changes.is_empty() {
        lines.push(format!(
            "take the Profile `{}` back to where it was recorded as stable at {}: {} change(s)",
            reverted.profile,
            time(reverted.recorded_at),
            reverted.changes.len()
        ));
        lines.extend(reverted.lines.iter().cloned());
        if reverted.done && reverted.same_setup == Some(false) {
            lines.push(
                "the Mods or plugins are still not those of the stable setup: something beside the changes that can be undone \
                 changed them, such as a restored snapshot"
                    .to_owned(),
            );
        }
        if !reverted.kept.is_empty() {
            lines.push(format!(
                "added or changed since, so it is kept in the trash of the Instance: {}",
                reverted.kept.join(", ")
            ));
        }
        if !reverted.done {
            lines.push("an undone change can only be made again by hand".to_owned());
        }
    }
    Shown {
        profile: Some(reverted.profile.clone()),
        lines,
        undo: false,
    }
}

pub(super) fn jobs(env: &Env) -> Result<Vec<Arc<dyn Job>>, SpecError> {
    Ok(vec![record(env)?, show(env)?, revert(env)?])
}
