// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! Managing the Profiles of an Instance: list them with their counts, copy, rename and delete one, select the active
//! one and set the per-Profile switches of `settings.ini`. Making a Profile is [`crate::profile::create`].
//!
//! nvmod records the switches; applying them when the game starts (local saves and INIs) is part of the launch.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use nvdata_loadorder::pluginlist::parse_plugin_list;
use nvmod_install::mods::ModsError;
pub use nvmod_install::profiles::Report;
use nvmod_install::profiles::{self as inner, Action};
use nvmod_instance::{NvmodInstance, find_ci};
use nvmod_mo2::modlist::{EntryKind, ModState, Modlist};
use nvmod_profile::Settings;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const LIST: &str = "profile.list";
const CHANGE: &str = "profile.change";
const SELECT: &str = "profile.select";
const SET: &str = "profile.set";

/// The version of the layout of [`ListReport`] (`schemas/profile-list.v1.json`).
pub const LIST_SCHEMA_VERSION: u32 = 1;

/// What [`list`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListRequest {
    /// The Instance folder.
    pub instance: PathBuf,
}

/// One Profile of an Instance.
#[allow(clippy::struct_excessive_bools)] // the Profile's independent switches, reported as such in JSON
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ProfileRow {
    /// The Profile's name (its folder name).
    pub name: String,
    /// Whether this is the active Profile.
    pub selected: bool,
    /// Mods listed and enabled in `modlist.txt` (separators and foreign entries are not counted).
    pub mods_enabled: usize,
    /// Mods listed in `modlist.txt`, enabled or not (separators and foreign entries are not counted).
    pub mods_total: usize,
    /// Plugins in `plugins.txt`: the active ones.
    pub plugins_active: usize,
    /// Plugins in `loadorder.txt`: all of them.
    pub plugins_total: usize,
    /// `LocalSettings` of `settings.ini`: the Profile holds its own game INIs.
    pub local_settings: bool,
    /// `LocalSaves` of `settings.ini`: the Profile's `saves/` folder is the save target.
    pub local_saves: bool,
    /// `AutomaticArchiveInvalidation` of `settings.ini`.
    pub archive_invalidation: bool,
}

/// `nvmod profile list --json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListReport {
    /// The version of this layout; see [`LIST_SCHEMA_VERSION`].
    pub schema_version: u32,
    /// The active Profile, `null` when there are several and none was selected.
    pub selected: Option<String>,
    /// The Profiles, sorted by name.
    pub profiles: Vec<ProfileRow>,
}

/// The JSON Schema of [`ListReport`], as pretty JSON with a trailing newline (`schemas/profile-list.v1.json`).
///
/// # Panics
/// Never in practice: a generated schema always serialises.
#[must_use]
pub fn list_schema() -> String {
    let mut text = serde_json::to_string_pretty(&schemars::schema_for!(ListReport))
        .expect("a schema serialises");
    text.push('\n');
    text
}

fn read(path: Option<PathBuf>) -> Vec<u8> {
    path.and_then(|p| nvdata_vfs::limited::read_limited(&p).ok())
        .unwrap_or_default()
}

/// The Profiles of the Instance, with what each holds. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance.
pub fn list(
    request: &ListRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ListReport>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, false, LIST)?;
    progress.report(&Event::step("list-profiles", "profile.list.reading"));
    let selected = instance.active_profile();
    let mut profiles = Vec::new();
    let names = instance
        .profile_names()
        .map_err(|e| JobError::new(ErrorKind::Refused, LIST, e.to_string()))?;
    for name in names {
        if cancel.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }
        let dir = instance.profile_dir(&name);
        let modlist = Modlist::parse(&nvdata_text::decode(&read(find_ci(&dir, "modlist.txt"))));
        let mods = modlist
            .entries
            .iter()
            .filter(|e| e.kind == EntryKind::Mod && e.state != ModState::Foreign);
        // One damaged file does not hide the other Profiles; `apply` names it.
        let settings = Settings::read(&dir).unwrap_or_default();
        profiles.push(ProfileRow {
            selected: selected.as_deref() == Some(name.as_str()),
            mods_enabled: mods
                .clone()
                .filter(|e| e.state == ModState::Enabled)
                .count(),
            mods_total: mods.count(),
            plugins_active: parse_plugin_list(&read(find_ci(&dir, "plugins.txt"))).len(),
            plugins_total: parse_plugin_list(&read(find_ci(&dir, "loadorder.txt"))).len(),
            local_settings: settings.local_settings,
            local_saves: settings.local_saves,
            archive_invalidation: settings.archive_invalidation,
            name,
        });
    }
    Ok(Outcome::Done(ListReport {
        schema_version: LIST_SCHEMA_VERSION,
        selected,
        profiles,
    }))
}

/// Refuse while the game or Mod Organizer 2 runs, or another process holds the Instance lock (the game started
/// through `nvmod run` holds it for as long as it runs). The lock this process holds itself does not count.
fn refuse_when_in_use(instance: &NvmodInstance, job: &'static str) -> Result<(), JobError> {
    let refused = |why: String| Err(JobError::new(ErrorKind::Refused, job, why));
    if let Some(busy) = nvmod_backup::in_use(&instance.root) {
        return refused(busy.to_string());
    }
    if let Some(holder) = nvmod_plan::InstanceLock::read(&instance.root)
        && holder.pid != std::process::id()
        && nvbase_process::find_pid(&nvbase_process::HostProcesses, holder.pid)
            != nvbase_process::PidCheck::NotRunning
    {
        return refused(format!(
            "the Instance is in use by {holder}; wait for it to end (a dry run is allowed)"
        ));
    }
    Ok(())
}

/// What to do to a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Change {
    /// Copy the lists and INIs, and `saves/` with `with_saves`, to a new Profile. Never the Mods.
    Copy {
        /// The new Profile's name.
        to: String,
        /// Copy `saves/` too.
        #[serde(default)]
        with_saves: bool,
    },
    /// Give the Profile a new name.
    Rename {
        /// The new name.
        to: String,
    },
    /// Move the Profile to `.nvmod/trash/`.
    Delete,
}

/// What [`change`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The Profile to act on.
    pub profile: String,
    /// The change.
    pub change: Change,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
}

/// Copy, rename or delete a Profile. Rename and delete refuse the selected Profile and one that a running program
/// uses; both are journaled, so `nvmod rollback` undoes them (a deleted Profile comes back from the trash). The
/// token is checked before the change starts; once the journaled change has begun it runs to its end.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written (no Instance or Profile, an unusable or taken name, the
/// selected Profile, the game running); [`ErrorKind::Failed`] when a step failed and the Instance was put back.
pub fn change(
    request: &ChangeRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<Report>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, true, CHANGE)?;
    if !request.dry_run {
        refuse_when_in_use(&instance, CHANGE)?;
    }
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let action = match &request.change {
        Change::Copy { to, with_saves } => Action::Copy {
            to: to.clone(),
            with_saves: *with_saves,
        },
        Change::Rename { to } => Action::Rename { to: to.clone() },
        Change::Delete => Action::Delete,
    };
    progress.report(&Event::step("change-profile", "profile.change.writing"));
    inner::apply(&instance, &request.profile, &action, request.dry_run)
        .map(Outcome::Done)
        .map_err(|e| match e {
            ModsError::Refused(why) => JobError::new(ErrorKind::Refused, CHANGE, why),
            ModsError::Failed(why) => JobError::new(ErrorKind::Failed, CHANGE, why),
        })
}

/// What [`select`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The Profile to make active.
    pub profile: String,
}

/// The result of [`select`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SelectOutput {
    /// The Profile that is active now, as its folder is spelled.
    pub selected: String,
    /// The Profile that was active before, when there was one.
    pub previous: Option<String>,
    /// Whether `nvmod-instance.json` changed.
    pub changed: bool,
}

/// What selecting `wanted` means for `instance`: the Profile it names (the one that matches exactly, or the only one
/// that matches when case is ignored), the active Profile of now, and whether the Instance file would change.
fn selection(
    instance: &nvmod_instance::NvmodInstance,
    wanted: &str,
) -> Result<SelectOutput, JobError> {
    let names = instance
        .profile_names()
        .map_err(|e| JobError::new(ErrorKind::Refused, SELECT, e.to_string()))?;
    let name = names
        .iter()
        .find(|n| n.as_str() == wanted)
        .or_else(|| {
            let mut like = names.iter().filter(|n| n.eq_ignore_ascii_case(wanted));
            like.next().filter(|_| like.next().is_none())
        })
        .cloned()
        .ok_or_else(|| {
            JobError::new(
                ErrorKind::Refused,
                SELECT,
                format!("the Instance has no profile `{wanted}`"),
            )
        })?;
    let previous = instance.active_profile();
    let changed = !(previous.as_deref() == Some(name.as_str())
        && instance.config.selected_profile.as_deref() == Some(name.as_str()));
    Ok(SelectOutput {
        selected: name,
        previous,
        changed,
    })
}

/// Say what [`select`] would do, and write nothing: the Profile the request names, as its folder is spelled, the
/// active Profile of now, and whether the Instance file would change. The Instance file is read as it is.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, it has no such Profile or a program uses the Instance
/// that would change, in the words of [`select`].
pub fn select_plan(
    request: &SelectRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<SelectOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("read-profiles", "profile.select.planning"));
    let instance = crate::open(&request.instance, false, SELECT)?;
    let found = selection(&instance, &request.profile)?;
    if found.changed {
        refuse_when_in_use(&instance, SELECT)?;
    }
    Ok(Outcome::Done(found))
}

/// Record the active Profile in `nvmod-instance.json`. Only that file is written (temporary file, then a rename).
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, it has no such Profile or a program uses the
/// Instance; [`ErrorKind::Failed`] when the file could not be written (the old one is still in place).
pub fn select(
    request: &SelectRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<SelectOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let mut instance = crate::open(&request.instance, true, SELECT)?;
    let found = selection(&instance, &request.profile)?;
    if !found.changed {
        return Ok(Outcome::Done(found));
    }
    let SelectOutput {
        selected: name,
        previous,
        ..
    } = found;
    refuse_when_in_use(&instance, SELECT)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("select-profile", "profile.select.writing"));
    instance
        .set_selected_profile(Some(&name))
        .map_err(|e| JobError::new(ErrorKind::Failed, SELECT, e.to_string()))?;
    Ok(Outcome::Done(SelectOutput {
        selected: name,
        previous,
        changed: true,
    }))
}

/// What [`set`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The Profile, `None` for the active one.
    #[serde(default)]
    pub profile: Option<String>,
    /// `LocalSaves`, `LocalSettings` or `AutomaticArchiveInvalidation`, in any case.
    pub key: String,
    /// The new value.
    pub value: bool,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
}

/// The result of [`set`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetOutput {
    /// The Profile.
    pub profile: String,
    /// The key, as `settings.ini` spells it.
    pub key: String,
    /// The value.
    pub value: bool,
    /// Whether `settings.ini` changed (or would, for a dry run).
    pub changed: bool,
    /// Nothing was written.
    pub dry_run: bool,
}

/// Set one per-Profile switch in the Profile's `settings.ini` with a line-preserving edit. Nothing is applied: the
/// launch places local saves and INIs.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, the Profile is unknown, the key is not one of
/// [`nvmod_profile::settings::KEYS`] or a program uses the Instance; [`ErrorKind::Failed`] when the file could not
/// be written.
pub fn set(
    request: &SetRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<SetOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, true, SET)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), SET)?;
    let Some(key) = nvmod_profile::settings::known_key(&request.key) else {
        return Err(JobError::new(
            ErrorKind::Refused,
            SET,
            format!(
                "`{}` is not a profile setting (one of {})",
                request.key,
                nvmod_profile::settings::KEYS.join(", ")
            ),
        ));
    };
    let dir = instance.profile_dir(&profile);
    let out = |changed| SetOutput {
        profile: profile.clone(),
        key: key.to_owned(),
        value: request.value,
        changed,
        dry_run: request.dry_run,
    };
    if request.dry_run {
        let current =
            Settings::read(&dir).map_err(|why| JobError::new(ErrorKind::Failed, SET, why))?;
        let now = match key {
            "LocalSaves" => current.local_saves,
            "LocalSettings" => current.local_settings,
            _ => current.archive_invalidation,
        };
        return Ok(Outcome::Done(out(now != request.value)));
    }
    refuse_when_in_use(&instance, SET)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("set-profile", "profile.set.writing"));
    Settings::set(&dir, key, request.value)
        .map(|changed| Outcome::Done(out(changed)))
        .map_err(|why| JobError::new(ErrorKind::Failed, SET, why))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NoProgress;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::{BaseBuilder, snapshot};

    #[test]
    fn the_plan_of_a_select_says_what_select_does_and_writes_nothing() {
        let temp = TempDir::new("select-plan");
        let base = temp.path().join("base");
        BaseBuilder::steam().write(&base);
        let root = temp.path().join("fnv");
        let made = nvmod_instance::NvmodInstance::create(&root, &base).unwrap();
        for name in ["First", "Second"] {
            made.create_profile(name).unwrap();
        }
        let request = |name: &str| SelectRequest {
            instance: root.clone(),
            profile: name.to_owned(),
        };
        let plan = |name: &str| select_plan(&request(name), &mut NoProgress, &CancelToken::new());
        let apply = |name: &str| select(&request(name), &mut NoProgress, &CancelToken::new());
        let before = snapshot(temp.path());
        let planned = plan("second").unwrap();
        assert_eq!(
            planned,
            Outcome::Done(SelectOutput {
                selected: "Second".to_owned(),
                previous: None,
                changed: true,
            })
        );
        let refused = plan("Nope").unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Refused);
        assert_eq!(snapshot(temp.path()), before, "a plan writes nothing");
        assert_eq!(Err(refused), apply("Nope"));
        assert_eq!(
            apply("second").unwrap(),
            planned,
            "the apply does what the plan said"
        );
        let Outcome::Done(again) = plan("Second").unwrap() else {
            panic!("no plan");
        };
        assert!(!again.changed, "nothing to do the second time");
        assert_eq!(apply("Second").unwrap(), Outcome::Done(again));
        let token = CancelToken::new();
        token.cancel();
        assert_eq!(
            select_plan(&request("First"), &mut NoProgress, &token),
            Ok(Outcome::Cancelled)
        );
    }

    #[test]
    fn the_checked_in_list_schema_is_the_generated_one() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas/profile-list.v1.json");
        if std::env::var_os("NVMOD_BLESS").is_some() {
            std::fs::write(&path, list_schema()).unwrap();
        }
        let checked_in = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            checked_in == list_schema(),
            "schemas/profile-list.v1.json differs from the generated schema; bump the schema version if the \
             layout changed, then run `NVMOD_BLESS=1 cargo test -p nvmod-api` to rewrite it"
        );
    }
}
