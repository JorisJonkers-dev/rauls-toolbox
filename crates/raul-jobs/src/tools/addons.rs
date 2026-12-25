// SPDX-License-Identifier: GPL-3.0-only

//! The small Mods that Raul makes on this machine for a plugin that needs one: `raul addons`. The rules are those of
//! `raul_drivers::addons`.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::{Event, Failure, Outcome};
use nvmod_instance::{InstanceError, NvmodInstance};
use raul_drivers::addons::{self, AddonState, AddonsReport, Status};
use raul_job::{Entry, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::PAGE;
use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::instance::names_instance;
use crate::on_instance::on_instance;

/// What `addons list` and `addons apply` are asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct AddonsRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

names_instance!(AddonsRequest);

/// The report on the add-ons of the Profile that `request` names in the Instance at `folder`. Unless `dry_run`, they
/// are brought up to date too.
fn report(folder: &Path, request: &AddonsRequest, dry_run: bool) -> Result<AddonsReport, Failure> {
    let open = if dry_run {
        NvmodInstance::open_read_only
    } else {
        NvmodInstance::open
    };
    let failure = |error: InstanceError| match error {
        InstanceError::Io(why) => Failure::failed(why),
        InstanceError::Refused(why) | InstanceError::Invalid(why) => Failure::refused(why),
    };
    let instance = open(folder).map_err(failure)?;
    let profile = instance
        .resolve_profile(request.profile.as_deref())
        .map_err(failure)?;
    Ok(addons::apply(&instance, &profile, dry_run))
}

/// Where an add-on stands, in words.
fn status(addon: &AddonState) -> String {
    match addon.status {
        Status::NotNeeded => format!("not needed: `{}` is not active", addon.trigger_plugin),
        Status::UpToDate => "in place".to_owned(),
        Status::OutOfDate => "not up to date; `raul addons apply` sees to it".to_owned(),
        Status::Added => "added".to_owned(),
        Status::Updated => "made again".to_owned(),
        Status::TurnedOff => "turned off by you, and it stays off".to_owned(),
        Status::Failed => {
            let why = addon.error.as_deref().unwrap_or("no reason is known");
            format!("failed: {why}")
        }
    }
}

/// The line of a plan for an add-on that has to change.
fn due_line(addon: &AddonState, profile: &str) -> String {
    format!(
        "bring `{}` up to date with `{}` in the Profile `{profile}`",
        addon.name, addon.trigger_plugin
    )
}

fn named(profile: &str) -> AddonsRequest {
    AddonsRequest {
        instance: None,
        profile: Some(profile.to_owned()),
    }
}

/// What `addons apply` would do in the Profile `profile` of the Instance at `folder`, one line for each add-on, and a
/// note for one that cannot be looked at.
pub(crate) fn due(folder: &Path, profile: &str) -> Result<Vec<String>, Failure> {
    let report = report(folder, &named(profile), true)?;
    let line = |addon: &AddonState| match addon.status {
        Status::OutOfDate => Some(due_line(addon, profile)),
        Status::Failed => Some(format!(
            "note: the add-on `{}` {}",
            addon.name,
            status(addon)
        )),
        _ => None,
    };
    Ok(report.addons.iter().filter_map(line).collect())
}

/// Does what `addons apply` does, and gives what changed and what failed.
pub(crate) fn bring_up_to_date(
    folder: &Path,
    profile: &str,
) -> Result<(Vec<String>, Vec<String>), Failure> {
    let report = report(folder, &named(profile), false)?;
    let (mut done, mut failed) = (Vec::new(), Vec::new());
    for addon in &report.addons {
        if addon.status == Status::Failed {
            failed.push(format!("the add-on `{}` {}", addon.name, status(addon)));
        }
        done.extend(addon.changes.iter().cloned());
    }
    Ok((done, failed))
}

fn text(report: &AddonsReport) -> String {
    let mut lines = vec![format!("the add-ons of the Profile `{}`", report.profile)];
    for addon in &report.addons {
        lines.push(format!("  `{}`: {}", addon.name, status(addon)));
        lines.extend(addon.changes.iter().map(|change| format!("    {change}")));
    }
    lines.join("\n")
}

fn verdict(report: &AddonsReport) -> Verdict {
    if report.failed().is_empty() {
        Verdict::Clean
    } else {
        Verdict::Problem
    }
}

/// `addons list` and `addons apply`, put into `family`.
pub(super) fn jobs(env: &Env, family: Family) -> Result<Family, SpecError> {
    let list = JobSpec::of::<AddonsRequest, AddonsReport>(
        &["addons", "list"],
        "List the add-ons of Raul and where each stands in a Profile.",
        "Lists the small Mods that Raul can make on this machine for a plugin that needs one, with where each stands \
         in the Profile. It reads only.",
        PAGE,
    )
    .report(true)
    .finish()?;
    let apply = JobSpec::of::<AddonsRequest, AddonsReport>(
        &["addons", "apply"],
        "Make and update the add-ons that a Profile needs.",
        "Makes the Mod of each add-on whose plugin is active in the Profile, puts it in the Mod list and turns its \
         plugin on; makes it again when that plugin changed, and turns it off when that plugin is not active any more. \
         One that you turned off stays off. The command shows which ones it would change and asks before it does; --yes \
         does not ask, and --dry-run changes nothing.",
        PAGE,
    )
    .changes(true)
    .finish()?;
    let listing = env.clone();
    Ok(family
        .group(
            &["addons"],
            "The small Mods that Raul makes for a plugin that needs one.",
        )
        .job(Arc::new(Entry::new(
            list,
            move |request: AddonsRequest, _progress, _cancel| {
                let instance = listing.resolve_instance(request.instance.as_deref());
                Outcome::from_result(instance.and_then(|i| report(&i.folder, &request, true)))
            },
            text,
            verdict,
        )))
        .job(on_instance(
            env,
            apply,
            |instance: &KnownInstance, request: &AddonsRequest, _, _| {
                Outcome::from_result(report(&instance.folder, request, true).map(|report| {
                    let due = |addon: &&AddonState| addon.status == Status::OutOfDate;
                    let line = |addon: &AddonState| due_line(addon, &report.profile);
                    Planned {
                        changes: report.addons.iter().filter(due).map(line).collect(),
                        data: report,
                    }
                }))
            },
            |instance: &KnownInstance, request: AddonsRequest, _: AddonsReport, progress, _| {
                progress.report(&Event::new("addons.apply", 0, 0));
                Outcome::from_result(report(&instance.folder, &request, false))
            },
            text,
            verdict,
        )?))
}
