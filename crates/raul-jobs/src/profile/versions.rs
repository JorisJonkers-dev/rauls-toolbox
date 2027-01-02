// SPDX-License-Identifier: GPL-3.0-only

//! The saved versions of a Profile: `raul profile versions`. The rules are in `raul_core::versions`.

use std::path::Path;
use std::sync::Arc;

use nvbase_time::{Clock, SystemClock};
use nvmod_api::{ErrorKind, JobError};
use raul_core::versions::{Difference, Kind, ProfileVersions, Refusal, Version};
use raul_job::{Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::VERSIONS as PAGE;
use crate::env::Env;
use crate::instance::{Changed, Ran, Shown, changing, clean, names_instance, reading};
use crate::packages::{size, when};

/// What `profile versions list` and `profile versions discard` are asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct VersionsRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// What `profile versions save` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VersionSaveRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The name of the new version, at most 60 characters. No other version of the Profile has it.
    pub name: String,
}

/// What `profile versions update` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct VersionUpdateRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Update the version also when it is the setup that was marked as stable.
    pub replace_stable: bool,
}

/// What `profile versions revert` and `profile versions delete` are asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VersionRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The name of the version, or its id. Upper and lower case are the same in a name.
    pub name: String,
}

names_instance!(
    VersionsRequest,
    VersionSaveRequest,
    VersionUpdateRequest,
    VersionRequest,
);

/// How a file of the Profile differs from a version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FileDifference {
    /// The file, relative to the folder of the Profile.
    pub file: String,
    /// `added`, `changed` or `removed` since the version.
    pub how: String,
}

/// A saved version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct VersionLine {
    /// Its id, which never changes.
    pub id: String,
    /// Its name.
    pub name: String,
    /// When it was saved or last updated, in seconds since 1970.
    pub saved_at: i64,
    /// Whether the Profile is on it.
    pub current: bool,
    /// Whether it has the mods and plugins that were marked as stable.
    pub stable: bool,
    /// How many mods it lists.
    pub mods: u64,
    /// How many of them are enabled.
    pub enabled: u64,
    /// How many plugins are active in it.
    pub plugins: u64,
    /// The size of its backup in bytes.
    pub bytes: u64,
}

/// The versions of a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct VersionsListed {
    /// The Profile.
    pub profile: String,
    /// The name of the version it is on. None before the first one is saved.
    pub current: Option<String>,
    /// Whether the Profile changed since that version. None when it is on none.
    pub changed: Option<bool>,
    /// The files that differ from that version.
    pub differences: Vec<FileDifference>,
    /// The versions, the oldest first.
    pub versions: Vec<VersionLine>,
}

/// A refusal of the rules as the error of a job, with the commands of `raul` that help. `wanted` is the version that was
/// asked for.
fn told(why: &Refusal, wanted: &str) -> JobError {
    let kind = match why.code {
        "failed" => ErrorKind::Failed,
        "unreadable" => ErrorKind::Corrupt,
        _ => ErrorKind::Refused,
    };
    let summary = match why.code {
        "no_version" => "the Profile is not on a saved version yet; save it as one with \
             `raul profile versions save <name>`"
            .to_owned(),
        "unknown_version" => format!(
            "the Profile has no version `{wanted}`; `raul profile versions list` shows those it has"
        ),
        "is_current" => format!(
            "the Profile is on the version `{wanted}`, so it is not deleted; go to another one first with \
             `raul profile versions revert <version>`"
        ),
        "would_replace_stable" => "the version has the setup that was marked as stable, and an update would replace it. \
             Nothing was changed; `raul profile versions save <name>` keeps both, and --replace-stable updates it all \
             the same"
            .to_owned(),
        _ => super::lower(&why.summary),
    };
    JobError::new(kind, "profile.versions", summary)
}

fn open(
    folder: &Path,
    profile: Option<&String>,
    changes: bool,
) -> Result<ProfileVersions, JobError> {
    ProfileVersions::open(folder, profile.map(String::as_str), changes).map_err(|e| told(&e, ""))
}

const fn word(kind: Kind) -> &'static str {
    match kind {
        Kind::Added => "added",
        Kind::Changed => "changed",
        Kind::Removed => "removed",
    }
}

fn listed(folder: &Path, request: &VersionsRequest) -> Result<VersionsListed, JobError> {
    let versions = open(folder, request.profile.as_ref(), false)?;
    let read = || {
        let status = versions.status()?;
        let on = status.current.as_ref().map(|version| version.id.clone());
        let lines = status
            .versions
            .iter()
            .map(|version| {
                let held = versions.held(version)?;
                Ok(VersionLine {
                    id: version.id.clone(),
                    name: version.name.clone(),
                    saved_at: version.saved_at,
                    current: on.as_ref() == Some(&version.id),
                    stable: held.stable,
                    mods: held.mods as u64,
                    enabled: held.enabled as u64,
                    plugins: held.plugins as u64,
                    bytes: held.bytes,
                })
            })
            .collect::<Result<_, Refusal>>()?;
        let differences = if on.is_some() {
            status.differences
        } else {
            Vec::new()
        };
        Ok(VersionsListed {
            profile: status.profile,
            // Before the first save the rules compare with the Profile as the window first saw it, which is no version.
            changed: status.changed.filter(|_| on.is_some()),
            current: status.current.map(|version| version.name),
            differences: differences
                .into_iter()
                .map(|found| FileDifference {
                    file: found.path,
                    how: word(found.kind).to_owned(),
                })
                .collect(),
            versions: lines,
        })
    };
    read().map_err(|e| told(&e, ""))
}

fn list_text(list: &VersionsListed) -> String {
    let profile = &list.profile;
    if list.versions.is_empty() {
        return format!(
            "the Profile `{profile}` has no saved version yet; save one with `raul profile versions save <name>`"
        );
    }
    let mut lines = vec![match (&list.current, list.changed) {
        (Some(name), Some(true)) => {
            let files: Vec<String> = list
                .differences
                .iter()
                .map(|found| format!("{} {}", found.file, found.how))
                .collect();
            format!(
                "the Profile `{profile}` is on the version `{name}` and changed since: {}",
                files.join(", ")
            )
        }
        (Some(name), _) => format!("the Profile `{profile}` is on the version `{name}`"),
        (None, _) => format!("the Profile `{profile}` is on none of its versions"),
    }];
    lines.extend(list.versions.iter().map(|version| {
        format!(
            "{} {}  saved {}  mods {}/{}  plugins {}  {}{}",
            if version.current { "*" } else { " " },
            version.name,
            time(version.saved_at),
            version.enabled,
            version.mods,
            version.plugins,
            size(version.bytes),
            if version.stable { "  stable" } else { "" },
        )
    }));
    lines.join("\n")
}

fn time(secs: i64) -> String {
    when(u64::try_from(secs).unwrap_or_default() * 1000)
}

/// `profile versions list`.
fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<VersionsRequest, VersionsListed>(
        &["profile", "versions", "list"],
        "List the saved versions of a Profile.",
        "Lists the versions of a Profile that were saved: when, how many mods and plugins each has, and how large its \
         backup is. A star marks the version that the Profile is on, and `stable` the one with the setup that was \
         marked as stable. The first line says whether the Profile changed since its version, and in which files. It \
         reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &VersionsRequest, _, _| {
            listed(folder, request).map(nvmod_api::Outcome::Done)
        },
        |_, listed| listed,
        list_text,
        clean,
    ))
}

/// What a change of the versions does, or would do. A plan holds it, so it says everything that the change depends on.
#[derive(Debug, Serialize)]
struct Report {
    profile: String,
    /// The version that it is about.
    version: String,
    /// The backup of that version, before the change.
    snapshot: Option<String>,
    /// The version that the Profile is on before the change.
    current: Option<String>,
    /// Whether that is the version that it is about.
    is_current: bool,
    /// A digest of the files of the Profile before the change.
    state: String,
    /// The files of the Profile that differ from the version before the change.
    differences: Vec<FileDifference>,
    /// Mods that the version lists and the Instance no longer has.
    missing_mods: Vec<String>,
    /// Whether the version has the setup that was marked as stable.
    stable: bool,
    /// The size of the backup of the version in bytes.
    bytes: u64,
    /// The backup of the state before the change, once it is made.
    before: Option<String>,
    /// The files in the prepared mods, when they were prepared again.
    staged_files: Option<usize>,
}

impl Report {
    /// The report of a change to `version`, or of one that makes the version `name`.
    fn of(
        versions: &ProfileVersions,
        name: &str,
        version: Option<&Version>,
    ) -> Result<Self, Refusal> {
        let held = version.map(|version| versions.held(version)).transpose()?;
        let differences: Vec<Difference> = version
            .map(|version| versions.differences_from(version))
            .transpose()?
            .unwrap_or_default();
        let current = versions.status()?.current.map(|version| version.id);
        Ok(Self {
            profile: versions.profile().to_owned(),
            version: name.to_owned(),
            snapshot: version.map(|version| version.snapshot.clone()),
            is_current: version.is_some_and(|version| current.as_ref() == Some(&version.id)),
            current,
            state: versions.state()?,
            differences: differences
                .into_iter()
                .map(|found| FileDifference {
                    file: found.path,
                    how: word(found.kind).to_owned(),
                })
                .collect(),
            missing_mods: Vec::new(),
            stable: held.as_ref().is_some_and(|held| held.stable),
            bytes: held.map_or(0, |held| held.bytes),
            before: None,
            staged_files: None,
        })
    }

    /// Whether the Profile is the version already, so that there is nothing to roll back to.
    fn is_there(&self) -> bool {
        self.differences.is_empty() && self.is_current
    }

    /// The files that differ, for a person. `words` are for a file that was added, changed and removed since.
    fn files(&self, words: [&str; 3]) -> String {
        self.differences
            .iter()
            .map(|found| {
                let word = match found.how.as_str() {
                    "added" => words[0],
                    "removed" => words[2],
                    _ => words[1],
                };
                format!("{} {word}", found.file)
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn shown(&self, lines: Vec<String>) -> Shown {
        Shown {
            profile: Some(self.profile.clone()),
            lines,
            // The journal of the Instance has no change of a version.
            undo: false,
        }
    }
}

const ASKS: &str = "The command shows what it would do and asks first; --yes does not ask and --dry-run only shows.";

/// `profile versions save`.
fn save(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<VersionSaveRequest, Changed>(
        &["profile", "versions", "save"],
        "Save a Profile as a named version.",
        &format!(
            "Keeps the Profile as it is now under a name: its mod list, its Load order, its settings files and its \
             switches, but no mod and no saved game. The Profile is on that version then. A version stays until it is \
             deleted; `raul backup prune` leaves it alone. {ASKS} Exit code 2 when the name is taken or not usable."
        ),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &VersionSaveRequest, dry_run, _, _| -> Ran<Report> {
            let versions = open(folder, request.profile.as_ref(), !dry_run)?;
            let run = || {
                let name = versions.check_save(&request.name)?;
                let mut report = Report::of(&versions, &name, None)?;
                if !dry_run {
                    report.snapshot = Some(versions.save(&name, SystemClock.now_secs())?.snapshot);
                }
                Ok(nvmod_api::Outcome::Done(report))
            };
            run().map_err(|e| told(&e, &request.name))
        },
        |report| {
            report.shown(vec![format!(
                "save the Profile `{}` as the version `{}`",
                report.profile, report.version
            )])
        },
    )
}

/// `profile versions update`.
fn update(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<VersionUpdateRequest, Changed>(
        &["profile", "versions", "update"],
        "Make the version of a Profile what the Profile is now.",
        &format!(
            "Changes the version that the Profile is on to the Profile as it is now. What the version was before is gone \
             for good. A version with the setup that was marked as stable is only updated to other mods or plugins \
             with --replace-stable, and its old backup stays. {ASKS} Exit code 2 when the Profile is on no version."
        ),
        PAGE,
    )
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &VersionUpdateRequest, dry_run, _, _| -> Ran<Report> {
            let versions = open(folder, request.profile.as_ref(), !dry_run)?;
            let run = || {
                let version = versions.check_update(request.replace_stable)?;
                let report = Report::of(&versions, &version.name, Some(&version))?;
                if !dry_run && !report.differences.is_empty() {
                    versions.update(request.replace_stable, SystemClock.now_secs())?;
                }
                Ok(nvmod_api::Outcome::Done(report))
            };
            run().map_err(|e| told(&e, ""))
        },
        |report| {
            if report.differences.is_empty() {
                return report.shown(Vec::new());
            }
            report.shown(vec![
                format!(
                    "change the version `{}` of the Profile `{}` to what the Profile is now: {}",
                    report.version,
                    report.profile,
                    report.files(["added", "changed", "removed"])
                ),
                match &report.snapshot {
                    Some(backup) if report.stable => format!(
                        "it was the stable setup; the backup `{backup}` keeps that, and `raul backup restore` \
                         restores it"
                    ),
                    _ => "what the version was before is gone for good".to_owned(),
                },
            ])
        },
    )
}

/// Restores the Profile to `wanted`, or says what that would do.
fn go_back(versions: &ProfileVersions, wanted: &str, dry_run: bool) -> Result<Report, Refusal> {
    let plan = versions.plan(wanted)?;
    let mut report = Report::of(versions, &plan.version.name, Some(&plan.version))?;
    report.missing_mods = plan.missing_mods;
    if !dry_run && !report.is_there() {
        let back = versions.go_back(&plan.version.id, SystemClock.now_secs())?;
        report.before = Some(back.before);
        report.staged_files = back.staged_files;
    }
    Ok(report)
}

fn back_shown(report: &Report) -> Shown {
    if report.is_there() {
        return report.shown(Vec::new());
    }
    let mut lines = vec![if report.differences.is_empty() {
        format!(
            "restore the version `{}` of the Profile `{}`; every file is the same already",
            report.version, report.profile
        )
    } else {
        format!(
            "restore the Profile `{}` to the version `{}`: {}",
            report.profile,
            report.version,
            report.files(["removed", "changed back", "restored"])
        )
    }];
    if !report.missing_mods.is_empty() {
        lines.push(format!(
            "the Instance no longer has {} of this version, so {} missing: {}",
            crate::instance::plural(report.missing_mods.len(), "mod"),
            if report.missing_mods.len() == 1 {
                "it is"
            } else {
                "they are"
            },
            report.missing_mods.join(", ")
        ));
    }
    lines.push(match &report.before {
        Some(before) => format!(
            "the state before is the backup `{before}`; `raul backup restore {before}` restores it, and the Profile \
             is then still on the version `{}`, with changes",
            report.version
        ),
        None => "the state of now is kept as a new backup first".to_owned(),
    });
    if let Some(files) = report.staged_files {
        lines.push(format!(
            "the mods of the Profile were prepared again: {}",
            crate::instance::plural(files, "file")
        ));
    }
    report.shown(lines)
}

/// `profile versions discard`.
fn discard(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<VersionsRequest, Changed>(
        &["profile", "versions", "discard"],
        "Discard changes in a Profile since its version.",
        &format!(
            "Restores the lists and the settings files of a Profile to how the version that it is on has them. No \
             mod is changed or removed. The state of now is kept as a new backup first, so `raul backup restore` \
             restores it. {ASKS} Exit code 2 when the Profile is on no version, or while the game runs."
        ),
        PAGE,
    )
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &VersionsRequest, dry_run, _, _| -> Ran<Report> {
            let versions = open(folder, request.profile.as_ref(), !dry_run)?;
            versions
                .current()
                .and_then(|current| go_back(&versions, &current.id, dry_run))
                .map(nvmod_api::Outcome::Done)
                .map_err(|e| told(&e, ""))
        },
        back_shown,
    )
}

/// `profile versions revert`.
fn revert(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<VersionRequest, Changed>(
        &["profile", "versions", "revert"],
        "Restore a Profile to a saved version.",
        &format!(
            "Puts the lists and the settings files of a Profile back as a version has them, and the Profile is on that \
             version then. No mod is changed or removed; the command names the mods of the version that the Instance no \
             longer has. The state of now is kept as a new backup first, so `raul backup restore` restores it. \
             {ASKS} Exit code 2 when there is no such version, or while the game runs."
        ),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &VersionRequest, dry_run, _, _| -> Ran<Report> {
            let versions = open(folder, request.profile.as_ref(), !dry_run)?;
            go_back(&versions, &request.name, dry_run)
                .map(nvmod_api::Outcome::Done)
                .map_err(|e| told(&e, &request.name))
        },
        back_shown,
    )
}

/// `profile versions delete`.
fn delete(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<VersionRequest, Changed>(
        &["profile", "versions", "delete"],
        "Delete a saved version of a Profile.",
        &format!(
            "Deletes a version with its backup. It is gone for good. The Profile stays as it is, and the version that it \
             is on is refused. {ASKS}"
        ),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &VersionRequest, dry_run, _, _| -> Ran<Report> {
            let versions = open(folder, request.profile.as_ref(), !dry_run)?;
            let run = || {
                let version = versions.check_delete(&request.name)?;
                let report = Report::of(&versions, &version.name, Some(&version))?;
                if !dry_run {
                    versions.delete(&version.id)?;
                }
                Ok(nvmod_api::Outcome::Done(report))
            };
            run().map_err(|e| told(&e, &request.name))
        },
        |report| {
            let mut lines = vec![format!(
                "delete the version `{}` of the Profile `{}` for good, with its backup of {}",
                report.version,
                report.profile,
                size(report.bytes)
            )];
            if report.stable {
                lines.push("it has the setup that was marked as stable".to_owned());
            }
            report.shown(lines)
        },
    )
}

pub(super) fn jobs(env: &Env) -> Result<Vec<Arc<dyn Job>>, SpecError> {
    Ok(vec![
        list(env)?,
        save(env)?,
        update(env)?,
        discard(env)?,
        revert(env)?,
        delete(env)?,
    ])
}
