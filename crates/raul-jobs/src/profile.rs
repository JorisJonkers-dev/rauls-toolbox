// SPDX-License-Identifier: GPL-3.0-only

//! Profiles: `raul profile`, with the Staging tree under it. Each job is a job of `nvmod-api` with a name in the
//! place of the folder; the rules are there.

use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::Arc;

use nvmod_api::profile_ops;
use nvmod_api::profile_ops::{Change, ChangeRequest, ListReport, Report, SetOutput, SetRequest};
use raul_job::{Job, JobSpec, Planned, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::KnownInstance;
use crate::env::Env;
use crate::family::Family;
use crate::instance::{Changed, Shown, changing, clean, json, names_instance, reading};
use crate::nvmod::carry;
use crate::on_instance::on_instance;

#[cfg(test)]
mod kept_tests;
mod prefix;
mod stable;
mod versions;

const PAGE: &str = "profiles";
/// The page of the versions and the stable point.
const VERSIONS: &str = "engines-and-versions";

/// A sentence of the rules as `raul` says it: it starts with a lower case letter and has no stop at its end.
fn lower(sentence: &str) -> String {
    let sentence = sentence.trim_end_matches('.');
    let mut letters = sentence.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(letters).collect()
    })
}

/// What `profile list` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ProfileListRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
}

/// What `profile create` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ProfileCreateRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the new Profile. Without it, `Default`.
    pub name: Option<String>,
}

/// What `profile copy` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileCopyRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The Profile to copy.
    pub name: String,
    /// The name of the new Profile.
    pub to: String,
    /// Copy the saves of the Profile too.
    #[serde(default)]
    pub with_saves: bool,
}

/// What `profile rename` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileRenameRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The Profile to rename.
    pub name: String,
    /// Its new name.
    pub to: String,
}

/// What `profile delete` and `profile select` are asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileNameRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The Profile.
    pub name: String,
}

/// A switch of a Profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Switch {
    /// The Profile keeps its own saves.
    LocalSaves,
    /// The Profile keeps its own settings files of the game.
    LocalSettings,
    /// The loose files of the mods are used although the archives of the game are newer.
    ArchiveInvalidation,
}

/// On or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OnOff {
    /// On.
    On,
    /// Off.
    Off,
}

/// What `profile set` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileSetRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The switch: `local-saves`, `local-settings` or `archive-invalidation`.
    pub switch: Switch,
    /// What to set it to: `on` or `off`.
    pub value: OnOff,
}

/// What `profile stage` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct StageRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Copy every file and make no hard link.
    pub copy: bool,
    /// Prepare everything again, not only what differs from the last time.
    pub full: bool,
}

names_instance!(
    ProfileListRequest,
    ProfileCreateRequest,
    ProfileCopyRequest,
    ProfileRenameRequest,
    ProfileNameRequest,
    ProfileSetRequest,
    StageRequest,
);

/// The Profiles of an Instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ProfileList {
    /// The active Profile. None when there are several and none was selected.
    pub selected: Option<String>,
    /// The Profiles, sorted by name.
    pub profiles: Vec<profile_ops::ProfileRow>,
}

/// The Profile that `profile create` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ProfileMade {
    /// The name of the Profile.
    pub profile: String,
}

/// What `profile select` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ProfileSelected {
    /// The Profile that is active now, as its folder is spelled.
    pub selected: String,
    /// The Profile that was active before, when there was one.
    pub previous: Option<String>,
    /// Whether the Instance was changed.
    pub changed: bool,
}

/// The prepared mods that `profile stage` made.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Staged {
    /// The Profile.
    pub profile: String,
    /// The folder of the prepared mods.
    pub tree: String,
    /// How many files the prepared mods have.
    pub files: u64,
    /// How many of them are hard links.
    pub linked: u64,
    /// How many of them are copies.
    pub copied: u64,
    /// How many files a mod of a higher priority replaced.
    pub overridden: u64,
    /// `full` when everything was prepared, `incremental` when only what differed was changed.
    pub mode: String,
    /// How many file operations the run did.
    pub operations: u64,
    /// The whole report of the run: the collisions and the findings too.
    pub report: Value,
    /// What the run found, one line each.
    #[serde(skip)]
    pub notes: Vec<String>,
}

fn list_text(list: &ProfileList) -> String {
    if list.profiles.is_empty() {
        return "the Instance has no Profile yet; make one with `raul profile create`".to_owned();
    }
    let on = |set: bool| if set { "on" } else { "off" };
    list.profiles
        .iter()
        .map(|row| {
            format!(
                "{} {}  mods {}/{}  plugins {}/{}  local-saves {}  local-settings {}  archive-invalidation {}",
                if row.selected { "*" } else { " " },
                row.name,
                row.mods_enabled,
                row.mods_total,
                row.plugins_active,
                row.plugins_total,
                on(row.local_saves),
                on(row.local_settings),
                on(row.archive_invalidation),
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn list_of(report: ListReport) -> ProfileList {
    ProfileList {
        selected: report.selected,
        profiles: report.profiles,
    }
}

fn list_request(folder: &Path) -> profile_ops::ListRequest {
    profile_ops::ListRequest {
        instance: folder.to_owned(),
    }
}

const LIST_HELP: &str = "Lists the Profiles of an Instance: for each one its mods (enabled and listed), its plugins \
(active and listed) and its three switches. A star marks the active Profile. It reads only.";

/// `profile list`.
fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProfileListRequest, ProfileList>(
        &["profile", "list"],
        "List the Profiles of an Instance.",
        LIST_HELP,
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, _request: &ProfileListRequest, progress, cancel| {
            profile_ops::list(&list_request(folder), progress, cancel)
        },
        |_, report| list_of(report),
        list_text,
        clean,
    ))
}

const CREATE_HELP: &str = "Makes an empty Profile: a mod list without mods, and a Load order that holds the plugins \
of the game itself. The name is `Default` unless one is given, and must be usable as the name of a folder. The command \
shows what it would make and asks first; --yes does not ask and --dry-run only shows. Exit code 2 when the Instance \
has a Profile of that name already.";

/// `profile create`.
fn create(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProfileCreateRequest, ProfileMade>(
        &["profile", "create"],
        "Make an empty Profile.",
        CREATE_HELP,
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    let request_of =
        |folder: &Path, request: &ProfileCreateRequest| nvmod_api::profile::CreateRequest {
            instance: folder.to_owned(),
            name: request.name.clone(),
        };
    on_instance(
        env,
        spec,
        move |instance, request: &ProfileCreateRequest, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| {
                    nvmod_api::profile::plan(
                        &request_of(&instance.folder, request),
                        progress,
                        cancel,
                    )
                },
                |found| Planned {
                    changes: vec![format!(
                        "make the empty Profile `{}` in the Instance `{}`",
                        found.profile, instance.name
                    )],
                    data: found.profile,
                },
            )
        },
        move |instance, request: ProfileCreateRequest, _name: String, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| {
                    nvmod_api::profile::create(
                        &request_of(&instance.folder, &request),
                        progress,
                        cancel,
                    )
                },
                |made| ProfileMade {
                    profile: made.profile,
                },
            )
        },
        |made| format!("made the empty Profile `{}`", made.profile),
        clean,
    )
}

/// What a report of a copy, a rename or a delete says.
fn change_shown(report: &Report) -> Shown {
    let new = report.new_profile.as_deref().unwrap_or_default();
    let mut lines = vec![match report.action {
        "copy" => format!("copy the Profile `{}` to `{new}`", report.profile),
        "rename" => format!("rename the Profile `{}` to `{new}`", report.profile),
        _ => format!("move the Profile `{}` to the trash", report.profile),
    }];
    if let Some(files) = report.files {
        lines.push(format!("{} copied", crate::instance::plural(files, "file")));
    }
    if let Some(to) = &report.trashed_to {
        lines.push(format!("it is kept in {to}"));
    }
    if let Some(files) = report.staged_files {
        lines.push(format!(
            "the mods of the Profile were prepared again: {}",
            crate::instance::plural(files, "file")
        ));
    }
    Shown {
        profile: Some(report.profile.clone()),
        lines,
        undo: report.journal.is_some(),
    }
}

fn change(folder: &Path, profile: &str, change: Change, dry_run: bool) -> ChangeRequest {
    ChangeRequest {
        instance: folder.to_owned(),
        profile: profile.to_owned(),
        change,
        dry_run,
    }
}

const COPY_HELP: &str = "Copies a Profile to a new one: its mod list, its Load order and its settings files, and \
with --with-saves its saves. It never copies a mod. The command shows what it would do and asks first; --yes does not \
ask and --dry-run only shows. Exit code 2 when the name is taken or not usable, or while the game or Mod Organizer 2 \
runs.";

/// `profile copy`.
fn copy(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProfileCopyRequest, Changed>(
        &["profile", "copy"],
        "Copy a Profile to a new one.",
        COPY_HELP,
        PAGE,
    )
    .positional("name")
    .positional("to")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ProfileCopyRequest, dry_run, progress, cancel| {
            let copy = Change::Copy {
                to: request.to.clone(),
                with_saves: request.with_saves,
            };
            profile_ops::change(
                &change(folder, &request.name, copy, dry_run),
                progress,
                cancel,
            )
        },
        change_shown,
    )
}

const RENAME_HELP: &str = "Gives a Profile a new name. When the mods of the Profile have been prepared, \
they are prepared again. The active Profile is \
refused: select another one first. The command shows what it would do and asks first; --yes does not ask and \
--dry-run only shows. One undo undoes the change.";

/// `profile rename`.
fn rename(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProfileRenameRequest, Changed>(
        &["profile", "rename"],
        "Give a Profile a new name.",
        RENAME_HELP,
        PAGE,
    )
    .positional("name")
    .positional("to")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ProfileRenameRequest, dry_run, progress, cancel| {
            let rename = Change::Rename {
                to: request.to.clone(),
            };
            profile_ops::change(
                &change(folder, &request.name, rename, dry_run),
                progress,
                cancel,
            )
        },
        change_shown,
    )
}

const DELETE_HELP: &str = "Moves a Profile to the trash of the Instance, where it is kept for 14 days. The mods stay. \
The active Profile is refused: select another one first. The command shows what it would do and asks first; --yes \
does not ask and --dry-run only shows. One undo restores the Profile.";

/// `profile delete`.
fn delete(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProfileNameRequest, Changed>(
        &["profile", "delete"],
        "Move a Profile to the trash.",
        DELETE_HELP,
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ProfileNameRequest, dry_run, progress, cancel| {
            profile_ops::change(
                &change(folder, &request.name, Change::Delete, dry_run),
                progress,
                cancel,
            )
        },
        change_shown,
    )
}

/// What `profile select` found when it planned: the Profile the name means, the active one, and whether anything
/// would change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SelectPlan {
    selected: String,
    previous: Option<String>,
    changed: bool,
}

fn selected_text(done: &ProfileSelected) -> String {
    if done.changed {
        format!("the active Profile is `{}` now", done.selected)
    } else {
        format!("`{}` is the active Profile already", done.selected)
    }
}

const SELECT_HELP: &str = "Makes a Profile the active one of the Instance: the one that every command uses when no \
--profile is given. It is written into the file of the Instance and nowhere else. A name that differs only in case \
from one Profile means that Profile. The command shows what it would do and asks first; --yes does not ask and \
--dry-run only shows. Exit code 2 when the Instance has no such Profile.";

/// `profile select`.
fn select(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProfileNameRequest, ProfileSelected>(
        &["profile", "select"],
        "Make a Profile the active one.",
        SELECT_HELP,
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    let request_of = |instance: &KnownInstance, name: &str| profile_ops::SelectRequest {
        instance: instance.folder.clone(),
        profile: name.to_owned(),
    };
    on_instance(
        env,
        spec,
        move |instance, request: &ProfileNameRequest, progress, cancel| {
            let select = request_of(instance, &request.name);
            carry(
                progress,
                cancel,
                |progress, cancel| profile_ops::select_plan(&select, progress, cancel),
                |found| {
                    let now = match &found.previous {
                        Some(name) => format!("`{name}`"),
                        None => "none".to_owned(),
                    };
                    let changes = if found.changed {
                        vec![format!(
                            "make `{}` the active Profile of the Instance `{}` (now: {now})",
                            found.selected, instance.name
                        )]
                    } else {
                        Vec::new()
                    };
                    Planned {
                        changes,
                        data: SelectPlan {
                            selected: found.selected,
                            previous: found.previous,
                            changed: found.changed,
                        },
                    }
                },
            )
        },
        move |instance, _request: ProfileNameRequest, found: SelectPlan, progress, cancel| {
            // The Profile of the plan, as its folder is spelled.
            let select = request_of(instance, &found.selected);
            carry(
                progress,
                cancel,
                |progress, cancel| profile_ops::select(&select, progress, cancel),
                |done| ProfileSelected {
                    selected: done.selected,
                    previous: done.previous,
                    changed: done.changed,
                },
            )
        },
        selected_text,
        clean,
    )
}

fn set_shown(done: &SetOutput) -> Shown {
    let lines = if done.changed {
        vec![format!(
            "set {} to {} in the Profile `{}`",
            done.key,
            if done.value { "on" } else { "off" },
            done.profile
        )]
    } else {
        Vec::new()
    };
    Shown {
        profile: Some(done.profile.clone()),
        lines,
        undo: false,
    }
}

const SET_HELP: &str = "Sets one switch of a Profile in its `settings.ini`: `local-saves` (the Profile keeps its own \
saves), `local-settings` (it keeps its own settings files of the game) or `archive-invalidation`. The switch is only \
recorded here; the launch of the game applies it. The command shows what it would do and asks first; --yes does not \
ask and --dry-run only shows.";

/// `profile set`.
fn set(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProfileSetRequest, Changed>(
        &["profile", "set"],
        "Set a switch of a Profile.",
        SET_HELP,
        PAGE,
    )
    .positional("switch")
    .positional("value")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ProfileSetRequest, dry_run, progress, cancel| {
            let set = SetRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                key: match request.switch {
                    Switch::LocalSaves => "LocalSaves",
                    Switch::LocalSettings => "LocalSettings",
                    Switch::ArchiveInvalidation => "AutomaticArchiveInvalidation",
                }
                .to_owned(),
                value: request.value == OnOff::On,
                dry_run,
            };
            profile_ops::set(&set, progress, cancel)
        },
        set_shown,
    )
}

/// What `profile stage` found when it planned: the Profile, how many files of the tree come from the game and from
/// each Mod, and a mark of the whole list (each path with where it comes from). A plan is out of date when one of
/// these differs. The mark only compares two lists made by the same program; it is no checksum of the files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct StagePlan {
    profile: String,
    files: usize,
    from: BTreeMap<String, usize>,
    mark: String,
}

fn staged(output: &nvmod_api::stage::StageOutput) -> Staged {
    let report = &output.report;
    let mut notes: Vec<String> = report
        .collisions
        .iter()
        .map(|found| {
            format!(
                "collision in {}: {} (kept {})",
                found.mod_name,
                found.paths.join(", "),
                found.kept
            )
        })
        .collect();
    notes.extend(report.findings.iter().map(|found| {
        format!(
            "[{}] {}: {} ({})",
            found.severity, found.subject, found.message, found.code
        )
    }));
    Staged {
        profile: output.profile.clone(),
        tree: report.tree.clone(),
        files: report.manifest.files as u64,
        linked: report.manifest.linked as u64,
        copied: report.manifest.copied as u64,
        overridden: report.manifest.overridden as u64,
        mode: report.mode.to_owned(),
        operations: report.operations as u64,
        report: json(report),
        notes,
    }
}

fn staged_text(done: &Staged) -> String {
    let mut lines = vec![format!(
        "prepared the mods of the Profile `{}`: {} in {} ({}, {} copied, {} replaced by a \
         mod of a higher priority)",
        done.profile,
        crate::instance::plural(done.files, "file"),
        done.tree,
        crate::instance::plural(done.linked, "hard link"),
        done.copied,
        done.overridden
    )];
    if done.mode == "incremental" {
        lines.push(format!(
            "  only what differed was changed: {}",
            crate::instance::plural(done.operations, "file operation")
        ));
    }
    lines.extend(done.notes.iter().map(|note| format!("  {note}")));
    lines.join("\n")
}

const STAGE_HELP: &str = "Prepares the mods of a Profile: the files of the game and of the enabled mods as one \
folder, the way the game will see them. A file that several mods have comes from the mod of the highest priority. \
Files are hard links where the disk allows it, and copies otherwise or with --copy. Only what differs from the last \
time is changed, unless --full prepares everything again. The old preparation stays until the new one is complete. The game \
and the mods are only read. The command shows what it would do and asks first; --yes does not ask and --dry-run only \
shows.";

/// `profile stage`.
fn stage(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<StageRequest, Staged>(
        &["profile", "stage"],
        "Prepare the mods of a Profile.",
        STAGE_HELP,
        "staging",
    )
    .changes(true)
    .finish()?;
    on_instance(
        env,
        spec,
        |instance, request: &StageRequest, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| {
                    let tree = nvmod_api::tree::TreeRequest {
                        instance: instance.folder.clone(),
                        profile: request.profile.clone(),
                        path: None,
                    };
                    nvmod_api::tree::show(&tree, progress, cancel)
                },
                |found| {
                    let (profile, files) = (found.tree.profile, found.tree.entries.len());
                    let mut from = BTreeMap::new();
                    let mut mark = std::hash::DefaultHasher::new();
                    for entry in found.tree.entries {
                        (&entry.path, &entry.provider, &entry.source_path).hash(&mut mark);
                        *from.entry(entry.provider).or_insert(0) += 1;
                    }
                    Planned {
                        changes: vec![format!(
                            "prepare the mods of the Profile `{profile}`: {}{}{}",
                            crate::instance::plural(files, "file"),
                            if request.full {
                                ", everything again"
                            } else {
                                ""
                            },
                            if request.copy {
                                ", every file copied"
                            } else {
                                ""
                            },
                        )],
                        data: StagePlan {
                            profile,
                            files,
                            from,
                            mark: format!("{:016x}", mark.finish()),
                        },
                    }
                },
            )
        },
        |instance, request: StageRequest, found: StagePlan, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| {
                    let stage = nvmod_api::stage::StageRequest {
                        instance: instance.folder.clone(),
                        // The Profile of the plan, also when another one became the active one since.
                        profile: Some(found.profile.clone()),
                        copy: request.copy,
                        full: request.full,
                    };
                    nvmod_api::stage::stage(&stage, progress, cancel)
                },
                |output| staged(&output),
            )
        },
        staged_text,
        clean,
    )
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    let family = Family::new()
        .group(
            &["profile"],
            "Make, copy, select, stage and place the Profiles of an Instance.",
        )
        .group(
            &["profile", "versions"],
            "Save a Profile as a named version, and restore it to one.",
        )
        .group(
            &["profile", "stable"],
            "Mark that a Profile runs well, and restore it to there.",
        )
        .job(list(env)?)
        .job(create(env)?)
        .job(copy(env)?)
        .job(rename(env)?)
        .job(delete(env)?)
        .job(select(env)?)
        .job(set(env)?)
        .job(stage(env)?);
    Ok(versions::jobs(env)?
        .into_iter()
        .chain(stable::jobs(env)?)
        .chain(prefix::jobs(env)?)
        .fold(family, Family::job))
}

#[cfg(test)]
mod tests {
    //! The jobs of `raul profile` on a made-up Instance.

    use nvbase_jobs::Outcome;
    use nvmod_testkit::snapshot;
    use raul_job::{Face, Verdict};
    use serde_json::json;

    use crate::instance::UNDO;
    use crate::instance::tests::World;

    fn names(world: &World) -> Vec<String> {
        let done = world.ok(&["profile", "list"], json!({}));
        done.value["profiles"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["name"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn list_shows_each_profile_with_its_counts_and_marks_the_active_one() {
        let world = World::new();
        world.ok(&["profile", "create"], json!({"name": "Empty"}));
        world.ok(&["profile", "select"], json!({"name": "Default"}));
        let done = world.ok(&["profile", "list"], json!({}));
        assert_eq!(done.verdict, Verdict::Clean);
        assert_eq!(done.value["selected"], "Default");
        assert_eq!(done.value["profiles"][0]["mods_enabled"], 2);
        assert_eq!(done.value["profiles"][0]["mods_total"], 3);
        assert_eq!(
            done.text,
            "* Default  mods 2/3  plugins 3/3  local-saves off  local-settings off  archive-invalidation off\n\
         \x20 Empty  mods 0/0  plugins 1/1  local-saves off  local-settings off  archive-invalidation off"
        );
    }

    #[test]
    fn list_of_an_instance_without_a_profile_says_what_to_do_and_a_folder_that_is_none_is_refused()
    {
        let world = World::empty();
        let why = world.refused(&["profile", "list"], json!({}));
        assert!(why.contains("is not an nvmod Instance"), "{why}");
        world.ok(&["instance", "init"], json!({"game": world.game()}));
        let done = world.ok(&["profile", "list"], json!({}));
        assert_eq!(
            done.text,
            "the Instance has no Profile yet; make one with `raul profile create`"
        );
    }

    #[test]
    fn create_makes_an_empty_profile_called_default_unless_it_is_named() {
        let world = World::empty();
        world.ok(&["instance", "init"], json!({"game": world.game()}));
        let plan = world.plan(&["profile", "create"], json!({}));
        assert_eq!(
            plan.changes,
            ["make the empty Profile `Default` in the Instance `main`"]
        );
        assert!(names(&world).is_empty(), "a plan makes nothing");
        let Outcome::Completed(done) = world.apply(&["profile", "create"], plan) else {
            panic!("not applied");
        };
        assert_eq!(done.text, "made the empty Profile `Default`");
        assert_eq!(done.value, json!({"profile": "Default"}));
        world.ok(&["profile", "create"], json!({"name": "Second"}));
        assert_eq!(names(&world), ["Default", "Second"]);
        assert_eq!(
            world.text("profiles/Second/loadorder.txt"),
            "# This file was automatically generated by Mod Organizer.\nFalloutNV.esm\n"
        );
    }

    #[test]
    fn create_refuses_a_name_that_is_taken_or_not_usable_when_it_plans() {
        let world = World::new();
        let job = world.job(&["profile", "create"]);
        for (name, why) in [
            ("Default", "the Instance already has a profile `Default`"),
            ("a/b", "`a/b` is not a usable profile name"),
        ] {
            assert_eq!(
                world.refused(&["profile", "create"], json!({"name": name})),
                why
            );
            let planned = job.plan(
                json!({"name": name}),
                &mut nvbase_jobs::NoProgress,
                &nvbase_jobs::CancelToken::new(),
            );
            assert!(
                matches!(planned, Outcome::Failed(_)),
                "the plan refuses already"
            );
        }
    }

    #[test]
    fn a_plan_to_create_is_out_of_date_when_the_profile_was_made_since() {
        let world = World::new();
        let plan = world.plan(&["profile", "create"], json!({"name": "New"}));
        world.ok(&["profile", "create"], json!({"name": "New"}));
        let Outcome::Failed(failure) = world.apply(&["profile", "create"], plan) else {
            panic!("applied");
        };
        assert_eq!(failure.summary, "the Instance already has a profile `New`");
    }

    #[test]
    fn copy_takes_the_lists_and_never_the_mods_and_its_undo_is_in_the_journal() {
        let world = World::new();
        let request = json!({"name": "Default", "to": "Testing"});
        let plan = world.plan(&["profile", "copy"], request.clone());
        assert_eq!(plan.changes[0], "copy the Profile `Default` to `Testing`");
        let mods = snapshot(&world.folder().join("mods"));
        let done = world.ok(&["profile", "copy"], request);
        assert_eq!(
            snapshot(&world.folder().join("mods")),
            mods,
            "no mod was touched"
        );
        assert_eq!(done.value["profile"], "Default");
        assert_eq!(done.value["undo"], true);
        assert_eq!(done.value["report"]["new_profile"], "Testing");
        assert!(
            done.text
                .starts_with("done: copy the Profile `Default` to `Testing`\n  "),
            "{}",
            done.text
        );
        assert!(done.text.ends_with(&format!("undo with `{UNDO}`")));
        assert_eq!(names(&world), ["Default", "Testing"]);
        assert_eq!(
            world.text("profiles/Testing/modlist.txt"),
            world.text("profiles/Default/modlist.txt")
        );
        let why = world.refused(
            &["profile", "copy"],
            json!({"name": "Default", "to": "Testing"}),
        );
        assert!(why.contains("Testing"), "{why}");
    }

    #[test]
    fn rename_and_delete_refuse_the_active_profile_and_work_on_another_one() {
        let world = World::new();
        world.ok(
            &["profile", "copy"],
            json!({"name": "Default", "to": "Other"}),
        );
        world.ok(&["profile", "select"], json!({"name": "Default"}));
        let why = world.refused(
            &["profile", "rename"],
            json!({"name": "Default", "to": "X"}),
        );
        assert!(why.contains("select another profile first"), "{why}");
        let why = world.refused(&["profile", "delete"], json!({"name": "Default"}));
        assert!(why.contains("select another profile first"), "{why}");
        let done = world.ok(
            &["profile", "rename"],
            json!({"name": "Other", "to": "Renamed"}),
        );
        assert_eq!(
            done.value["changes"][0],
            "rename the Profile `Other` to `Renamed`"
        );
        assert_eq!(names(&world), ["Default", "Renamed"]);
        let plan = world.plan(&["profile", "delete"], json!({"name": "Renamed"}));
        assert_eq!(plan.changes[0], "move the Profile `Renamed` to the trash");
        let done = world.ok(&["profile", "delete"], json!({"name": "Renamed"}));
        assert_eq!(done.value["undo"], true);
        assert!(done.text.contains("it is kept in "), "{}", done.text);
        assert_eq!(names(&world), ["Default"]);
        let why = world.refused(&["profile", "delete"], json!({"name": "Renamed"}));
        assert_eq!(why, "the Instance has no profile `Renamed`");
    }

    #[test]
    fn a_plan_to_delete_is_out_of_date_when_the_profile_changed_its_name_since() {
        let world = World::new();
        world.ok(
            &["profile", "copy"],
            json!({"name": "Default", "to": "Other"}),
        );
        world.ok(&["profile", "select"], json!({"name": "Default"}));
        let plan = world.plan(&["profile", "delete"], json!({"name": "other"}));
        world.ok(
            &["profile", "rename"],
            json!({"name": "Other", "to": "OTHER"}),
        );
        assert!(world.out_of_date(&["profile", "delete"], plan));
        assert_eq!(names(&world), ["Default", "OTHER"]);
    }

    #[test]
    fn select_writes_the_active_profile_and_asks_nothing_when_it_is_the_one_already() {
        let world = World::new();
        world.ok(
            &["profile", "copy"],
            json!({"name": "Default", "to": "Other"}),
        );
        let plan = world.plan(&["profile", "select"], json!({"name": "Other"}));
        assert_eq!(
            plan.changes,
            ["make `Other` the active Profile of the Instance `main` (now: none)"]
        );
        let Outcome::Completed(done) = world.apply(&["profile", "select"], plan) else {
            panic!("not applied");
        };
        assert_eq!(done.text, "the active Profile is `Other` now");
        assert_eq!(
            done.value,
            json!({"selected": "Other", "previous": null, "changed": true})
        );
        let again = world.plan(&["profile", "select"], json!({"name": "Other"}));
        assert!(again.changes.is_empty(), "nothing to ask");
        let done = world.ok(&["profile", "select"], json!({"name": "Other"}));
        assert_eq!(done.text, "`Other` is the active Profile already");
        let other_case = world.plan(&["profile", "select"], json!({"name": "other"}));
        assert!(other_case.changes.is_empty(), "`other` is `Other`");
        world.ok(&["profile", "select"], json!({"name": "DEFAULT"}));
        let listed = world.ok(&["profile", "list"], json!({}));
        assert_eq!(listed.value["selected"], "Default");
        let unknown = world.job(&["profile", "select"]).plan(
            json!({"name": "Nope"}),
            &mut nvbase_jobs::NoProgress,
            &nvbase_jobs::CancelToken::new(),
        );
        assert!(
            matches!(unknown, Outcome::Failed(_)),
            "the plan refuses already"
        );
        let why = world.refused(&["profile", "select"], json!({"name": "Nope"}));
        assert_eq!(why, "the Instance has no profile `Nope`");
    }

    #[test]
    fn a_plan_to_select_is_out_of_date_when_another_profile_was_selected_since() {
        let world = World::new();
        for name in ["One", "Two"] {
            world.ok(&["profile", "create"], json!({"name": name}));
        }
        let plan = world.plan(&["profile", "select"], json!({"name": "One"}));
        world.ok(&["profile", "select"], json!({"name": "Two"}));
        assert!(world.out_of_date(&["profile", "select"], plan));
        let done = world.ok(&["profile", "list"], json!({}));
        assert_eq!(done.value["selected"], "Two");
    }

    #[test]
    fn set_records_a_switch_and_has_nothing_to_change_the_second_time() {
        let world = World::new();
        let request = json!({"switch": "local-saves", "value": "on"});
        let plan = world.plan(&["profile", "set"], request.clone());
        assert_eq!(
            plan.changes,
            ["set LocalSaves to on in the Profile `Default`"]
        );
        let done = world.ok(&["profile", "set"], request.clone());
        assert_eq!(
            done.text,
            "done: set LocalSaves to on in the Profile `Default`"
        );
        assert_eq!(done.value["undo"], false);
        assert!(
            world
                .text("profiles/Default/settings.ini")
                .contains("LocalSaves=true")
        );
        let done = world.ok(&["profile", "set"], request);
        assert_eq!(done.text, "nothing to change");
        let why = world.refused(
            &["profile", "set"],
            json!({"profile": "Nope", "switch": "local-saves", "value": "off"}),
        );
        assert_eq!(why, "the Instance has no profile `Nope`");
        let job = world.job(&["profile", "set"]);
        let wrong = job.run(
            json!({"switch": "other", "value": "on"}),
            &mut nvbase_jobs::NoProgress,
            &nvbase_jobs::CancelToken::new(),
        );
        assert!(
            matches!(wrong, Outcome::Failed(failure) if failure.kind == nvbase_jobs::FailureKind::Invalid)
        );
    }

    #[test]
    fn stage_builds_the_tree_with_the_file_of_the_mod_of_the_highest_priority() {
        let world = World::new();
        let plan = world.plan(&["profile", "stage"], json!({}));
        assert_eq!(plan.changes.len(), 1);
        assert!(
            plan.changes[0].starts_with("prepare the mods of the Profile `Default`: "),
            "{}",
            plan.changes[0]
        );
        assert!(!world.folder().join("staging").exists());
        let Outcome::Completed(done) = world.apply(&["profile", "stage"], plan) else {
            panic!("not applied");
        };
        assert_eq!(done.value["profile"], "Default");
        assert_eq!(done.value["mode"], "full");
        assert_eq!(done.value["overridden"], 1);
        assert!(
            done.text
                .starts_with("prepared the mods of the Profile `Default`: "),
            "{}",
            done.text
        );
        assert_eq!(
            world.text("staging/Default/data/textures/shared.txt"),
            "from alpha"
        );
        assert!(
            !world
                .folder()
                .join("staging/Default/data/textures/gamma.txt")
                .exists(),
            "a disabled mod is not in the tree"
        );
        let again = world.ok(&["profile", "stage"], json!({}));
        assert_eq!(again.value["mode"], "incremental");
        assert!(
            again
                .text
                .contains("only what differed was changed: 0 file operations"),
            "{}",
            again.text
        );
    }

    #[test]
    fn a_plan_to_stage_is_out_of_date_when_a_mod_got_a_file_since() {
        let world = World::new();
        let plan = world.plan(&["profile", "stage"], json!({"full": true}));
        assert!(plan.changes[0].ends_with(", everything again"));
        world.write("mods/Alpha/textures/new.txt", b"new");
        assert!(world.out_of_date(&["profile", "stage"], plan));
        assert!(!world.folder().join("staging").exists());
    }

    #[test]
    fn a_plan_to_stage_is_out_of_date_when_a_file_comes_from_another_mod_since() {
        let world = World::new();
        let plan = world.plan(&["profile", "stage"], json!({}));
        std::fs::remove_file(world.folder().join("mods/Alpha/textures/shared.txt")).unwrap();
        let same_count = world.plan(&["profile", "stage"], json!({}));
        assert_eq!(same_count.changes, plan.changes, "as many files as before");
        assert!(world.out_of_date(&["profile", "stage"], plan));
        assert!(!world.folder().join("staging").exists());
    }

    #[test]
    fn a_plan_to_stage_is_out_of_date_when_a_file_of_a_mod_got_another_name_since() {
        let world = World::new();
        world.write("mods/Alpha/textures/one.txt", b"one");
        let plan = world.plan(&["profile", "stage"], json!({}));
        let folder = world.folder().join("mods/Alpha/textures");
        std::fs::rename(folder.join("one.txt"), folder.join("other.txt")).unwrap();
        let same_counts = world.plan(&["profile", "stage"], json!({}));
        assert_eq!(same_counts.changes, plan.changes);
        assert_eq!(
            same_counts.data["from"], plan.data["from"],
            "as many files of each mod"
        );
        assert!(world.out_of_date(&["profile", "stage"], plan));
        assert!(!world.folder().join("staging").exists());
    }

    #[test]
    fn stage_refuses_a_profile_that_is_not_there() {
        let world = World::new();
        let why = world.refused(&["profile", "stage"], json!({"profile": "Nope"}));
        assert_eq!(why, "the Instance has no profile `Nope`");
    }

    #[test]
    fn every_job_that_changes_a_profile_has_a_plan_and_is_offered_to_an_assistant() {
        let world = World::empty();
        for verb in [
            "create", "copy", "rename", "delete", "select", "set", "stage",
        ] {
            let job = world.job(&["profile", verb]);
            assert!(job.plans() && job.spec().changes, "{verb}");
            assert!(job.spec().faces.contains(Face::Mcp), "{verb}");
            assert!(job.spec().param("instance").is_some(), "{verb}");
        }
        let list = world.job(&["profile", "list"]);
        assert!(!list.plans() && !list.spec().changes);
    }
}
