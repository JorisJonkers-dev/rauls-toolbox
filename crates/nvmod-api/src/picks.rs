// SPDX-License-Identifier: GPL-3.0-only
//! The asset picks of a Profile (ADR 0054): list them, set one, clear them, and the `groups` view that shows what
//! each group offers and which mod wins it. An edge file: it reads the Profile's mod folders and its `profile.json`
//! and writes only that file, and only in [`set`], [`clear`] and [`replace`]. [`plan_set`] and [`plan_clear`] say what those would
//! change, and [`rules`] says which asset rules an Instance uses.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use nvbase_files::OsFs;
use nvdata_loadorder::pluginlist::parse_plugin_list;
use nvmod_assets::{
    EditError, GroupId, ModId, Picks, RuleSet, UseTable, classify, clear_picks, groups_report,
    preview, resolve, set_pick,
};
pub use nvmod_assets::{GroupsReport, ModRow, PickRow};
use nvmod_conflicts::archives::load_order;
use nvmod_conflicts::groups::{ModDir, list_mods, read_mesh_table, read_offerings};
use nvmod_core::Profile;
use nvmod_instance::picks::{RULES_FILE, load_checked, load_picks, load_rules, save_picks};
use nvmod_instance::{NvmodInstance, find_ci};
use nvmod_mo2::modlist::{EntryKind, ModState, Modlist};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const LIST: &str = "picks.list";
const SET: &str = "picks.set";
const CLEAR: &str = "picks.clear";
const GROUPS: &str = "picks.groups";
const RULES: &str = "picks.rules";

/// The version of the layout of [`ListOutput`] and [`ChangeOutput`] in JSON.
pub const SCHEMA_VERSION: u32 = 1;

/// Where a request points: an Instance and one of its Profiles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    #[serde(default)]
    pub profile: Option<String>,
}

/// What [`set`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetRequest {
    /// The Profile.
    #[serde(flatten)]
    pub target: Target,
    /// The group's id.
    pub group: String,
    /// The mod's name as the mod list spells it.
    #[serde(rename = "mod")]
    pub mod_name: String,
    /// Pick it as the weakest of its group instead of the strongest.
    #[serde(default)]
    pub fallback: bool,
}

/// What [`clear`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClearRequest {
    /// The Profile.
    #[serde(flatten)]
    pub target: Target,
    /// The group's id.
    pub group: String,
    /// Clear only the pick of this mod; every pick of the group when absent.
    #[serde(default, rename = "mod")]
    pub mod_name: Option<String>,
}

/// What [`groups`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupsRequest {
    /// The Profile.
    #[serde(flatten)]
    pub target: Target,
    /// Show only this group.
    #[serde(default)]
    pub group: Option<String>,
}

/// The picks of a Profile, as `nvmod picks list --json` prints them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListOutput {
    /// The version of this layout; see [`SCHEMA_VERSION`].
    pub schema_version: u32,
    /// The Profile.
    pub profile: String,
    /// The picks in order, strongest first within a group.
    pub picks: Vec<PickRow>,
    /// Picks that do not fit the rule set or the Profile's mods, and why the asset rules of the Instance are not in
    /// use when they cannot be read, one sentence each.
    pub problems: Vec<String>,
}

/// The result of [`set`] and [`clear`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChangeOutput {
    /// The version of this layout; see [`SCHEMA_VERSION`].
    pub schema_version: u32,
    /// The Profile.
    pub profile: String,
    /// The group.
    pub group: String,
    /// Whether the stored picks changed.
    pub changed: bool,
    /// How many picks were removed ([`clear`] only).
    pub removed: usize,
    /// The picks of the group afterwards, strongest first.
    pub picks: Vec<String>,
}

/// A group of files that a mod can be picked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleGroup {
    /// The group's id.
    pub id: String,
    /// The group's title.
    pub title: String,
}

/// The asset rules of an Instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RulesOutput {
    /// Where the player's own rules are, or would be.
    pub file: PathBuf,
    /// Whether there is such a file.
    pub exists: bool,
    /// Why the file is not in use, when there is one and it is refused. The shipped rules alone are in use then.
    pub problem: Option<String>,
    /// The groups of the rules in use, in their order.
    pub groups: Vec<RuleGroup>,
}

/// The enabled mods of a Profile, lowest priority first, and where their folders are.
fn enabled_mods(
    instance: &NvmodInstance,
    profile: &str,
    job: &'static str,
) -> Result<Vec<ModDir>, JobError> {
    let dir = instance.profile_dir(profile);
    let bytes = find_ci(&dir, "modlist.txt")
        .and_then(|path| nvdata_vfs::limited::read_limited(&path).ok())
        .unwrap_or_default();
    let modlist = Modlist::parse(&nvdata_text::decode(&bytes));
    let mut mods = Vec::new();
    for entry in modlist.entries.iter().rev() {
        if entry.kind != EntryKind::Mod || entry.state != ModState::Enabled {
            continue;
        }
        let id = ModId::new(&entry.name).map_err(|e| {
            JobError::new(
                ErrorKind::Refused,
                job,
                format!("the mod list has a mod with no name: {e}"),
            )
        })?;
        mods.push(ModDir {
            id,
            dir: instance.mod_dir(&entry.name),
        });
    }
    Ok(mods)
}

fn refused(job: &'static str, why: impl std::fmt::Display) -> JobError {
    JobError::new(ErrorKind::Refused, job, why.to_string())
}

fn edit_refused(job: &'static str, error: &EditError) -> JobError {
    refused(job, error)
}

/// The refusal of a change. A group that is not there may be one of the asset rules that are not in use.
fn unknown_or_refused(job: &'static str, error: &EditError, rules: Option<&str>) -> JobError {
    match (error, rules) {
        (EditError::UnknownGroup(_), Some(why)) => refused(job, format!("{error}. {why}")),
        _ => edit_refused(job, error),
    }
}

/// The Profile record to put the picks in when the Profile has none yet: its mods and plugin lists as they are.
fn fresh_record(instance: &NvmodInstance, profile: &str, mods: &[ModDir]) -> Profile {
    let mut record = Profile::new(profile);
    record.mods = mods
        .iter()
        .rev()
        .map(|m| nvmod_core::ProfileMod {
            name: m.id.as_str().to_owned(),
            enabled: true,
        })
        .collect();
    let dir = instance.profile_dir(profile);
    let list = |file: &str| {
        find_ci(&dir, file)
            .and_then(|path| nvdata_vfs::limited::read_limited(&path).ok())
            .map_or_else(Vec::new, |bytes| parse_plugin_list(&bytes))
    };
    record.load_order = list("loadorder.txt");
    record.active_plugins = list("plugins.txt");
    record
}

struct Opened {
    instance: NvmodInstance,
    profile: String,
    mods: Vec<ModDir>,
}

fn open(target: &Target, write: bool, job: &'static str) -> Result<Opened, JobError> {
    let instance = crate::open(&target.instance, write, job)?;
    let profile = crate::profile(&instance, target.profile.as_deref(), job)?;
    let mods = enabled_mods(&instance, &profile, job)?;
    Ok(Opened {
        instance,
        profile,
        mods,
    })
}

fn ids(mods: &[ModDir]) -> Vec<ModId> {
    mods.iter().map(|m| m.id.clone()).collect()
}

/// The picks of the Profile and what is wrong with them. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the Instance or the Profile cannot be opened, or `profile.json` cannot be read as a
/// Profile.
pub fn list(
    target: &Target,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ListOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("read-picks", "picks.list.reading"));
    let opened = open(target, false, LIST)?;
    let dir = opened.instance.profile_dir(&opened.profile);
    let rules = load_rules(&OsFs, &opened.instance.root);
    let checked = load_checked(&OsFs, &dir, &rules.rule_set, &ids(&opened.mods))
        .map_err(|e| refused(LIST, e))?;
    let picks = checked.problems.iter().map(ToString::to_string);
    Ok(Outcome::Done(ListOutput {
        schema_version: SCHEMA_VERSION,
        profile: opened.profile,
        picks: rows(&checked.picks),
        problems: rules.problem.into_iter().chain(picks).collect(),
    }))
}

fn rows(picks: &Picks) -> Vec<PickRow> {
    picks
        .picks()
        .iter()
        .map(|pick| PickRow {
            group: pick.group.as_str().to_owned(),
            mod_id: pick.mod_id.as_str().to_owned(),
        })
        .collect()
}

/// All that a change of many picks at once goes by; see [`now`].
#[derive(Debug, Clone)]
pub struct Now {
    /// The picks of the Profile.
    pub picks: Picks,
    /// The asset rules of the Instance, which say what groups there are.
    pub rules: RuleSet,
    /// The Mods that a pick can name: those that are enabled, as the Mod list spells them, the lowest
    /// priority first.
    pub mods: Vec<String>,
}

impl Now {
    /// What a Profile that is not made yet would start with in the Instance at `root`: no Mod and no pick.
    #[must_use]
    pub fn of_new_profile(root: &Path) -> Self {
        Self {
            picks: Picks::default(),
            rules: load_rules(&OsFs, root).rule_set,
            mods: Vec::new(),
        }
    }
}

/// The picks of the Profile as they are stored, and what a change of them goes by. Reads only.
///
/// # Errors
/// As for [`list`].
pub fn now(target: &Target) -> Result<Now, JobError> {
    let opened = open(target, false, LIST)?;
    let dir = opened.instance.profile_dir(&opened.profile);
    Ok(Now {
        picks: load_picks(&OsFs, &dir).map_err(|e| refused(LIST, e))?,
        rules: load_rules(&OsFs, &opened.instance.root).rule_set,
        mods: opened
            .mods
            .iter()
            .map(|m| m.id.as_str().to_owned())
            .collect(),
    })
}

/// Stores `picks` as the picks of the Profile, in the place of all that it has. The same picks write nothing. The caller
/// knows from [`now`] which groups and Mods there are.
///
/// # Errors
/// [`ErrorKind::Refused`] when the Instance or the Profile cannot be opened, or `profile.json` cannot be read or
/// written.
pub fn replace(target: &Target, picks: &Picks) -> Result<(), JobError> {
    let opened = open(target, true, SET)?;
    let dir = opened.instance.profile_dir(&opened.profile);
    if load_picks(&OsFs, &dir).map_err(|e| refused(SET, e))? == *picks {
        return Ok(());
    }
    let fresh = || fresh_record(&opened.instance, &opened.profile, &opened.mods);
    save_picks(&OsFs, &dir, picks, &fresh).map_err(|e| refused(SET, e))
}

fn group_picks(picks: &Picks, group: &str) -> Vec<String> {
    let Ok(id) = GroupId::new(group) else {
        return Vec::new();
    };
    picks
        .for_group(&id)
        .map(|m| m.as_str().to_owned())
        .collect()
}

/// Pick a mod for a group. Writes `profile.json` of the Profile; a pick that is already in place writes nothing.
///
/// # Errors
/// [`ErrorKind::Refused`] when the group is not one of the rule set, the mod is not an enabled mod of the Profile,
/// or `profile.json` cannot be read or written.
pub fn set(
    request: &SetRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ChangeOutput>, JobError> {
    progress.report(&Event::step("write-picks", "picks.set.writing"));
    pick(request, true, cancel)
}

/// What [`set`] would change. Writes nothing.
///
/// # Errors
/// As [`set`].
pub fn plan_set(
    request: &SetRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ChangeOutput>, JobError> {
    progress.report(&Event::step("read-picks", "picks.set.reading"));
    pick(request, false, cancel)
}

fn pick(
    request: &SetRequest,
    write: bool,
    cancel: &CancelToken,
) -> Result<Outcome<ChangeOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let opened = open(&request.target, write, SET)?;
    let dir = opened.instance.profile_dir(&opened.profile);
    let stored = load_picks(&OsFs, &dir).map_err(|e| refused(SET, e))?;
    let rules = load_rules(&OsFs, &opened.instance.root);
    let (edited, changed) = set_pick(
        &stored,
        &rules.rule_set,
        &ids(&opened.mods),
        &request.group,
        &request.mod_name,
        request.fallback,
    )
    .map_err(|e| unknown_or_refused(SET, &e, rules.problem.as_deref()))?;
    if changed && write {
        save_picks(&OsFs, &dir, &edited, &|| {
            fresh_record(&opened.instance, &opened.profile, &opened.mods)
        })
        .map_err(|e| refused(SET, e))?;
    }
    Ok(Outcome::Done(ChangeOutput {
        schema_version: SCHEMA_VERSION,
        profile: opened.profile,
        picks: group_picks(&edited, &request.group),
        group: request.group.clone(),
        changed,
        removed: 0,
    }))
}

/// Clear the picks of a group, or one pick of it. Writes `profile.json` only when something was removed.
///
/// # Errors
/// [`ErrorKind::Refused`] when the group is not an id, the group has no pick of the mod, or `profile.json` cannot be
/// read or written. A group with no picks is not an error: nothing is removed.
pub fn clear(
    request: &ClearRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ChangeOutput>, JobError> {
    progress.report(&Event::step("write-picks", "picks.clear.writing"));
    unpick(request, true, cancel)
}

/// What [`clear`] would change. Writes nothing.
///
/// # Errors
/// As [`clear`].
pub fn plan_clear(
    request: &ClearRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ChangeOutput>, JobError> {
    progress.report(&Event::step("read-picks", "picks.clear.reading"));
    unpick(request, false, cancel)
}

fn unpick(
    request: &ClearRequest,
    write: bool,
    cancel: &CancelToken,
) -> Result<Outcome<ChangeOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let opened = open(&request.target, write, CLEAR)?;
    let dir = opened.instance.profile_dir(&opened.profile);
    let stored = load_picks(&OsFs, &dir).map_err(|e| refused(CLEAR, e))?;
    let (edited, removed) = clear_picks(&stored, &request.group, request.mod_name.as_deref())
        .map_err(|e| edit_refused(CLEAR, &e))?;
    if removed > 0 && write {
        save_picks(&OsFs, &dir, &edited, &|| {
            fresh_record(&opened.instance, &opened.profile, &opened.mods)
        })
        .map_err(|e| refused(CLEAR, e))?;
    }
    Ok(Outcome::Done(ChangeOutput {
        schema_version: SCHEMA_VERSION,
        profile: opened.profile,
        picks: group_picks(&edited, &request.group),
        group: request.group.clone(),
        changed: removed > 0,
        removed,
    }))
}

/// What each group offers, which mod wins it, and the warnings. Reads the mod folders; writes nothing.
///
/// # Errors
/// [`ErrorKind::Refused`] when the Instance or the Profile cannot be opened, `profile.json` cannot be read, or the
/// requested group is not one of the rule set. A mod folder that cannot be read is a line in `problems`, not an
/// error.
pub fn groups(
    request: &GroupsRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<GroupsReport>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let opened = open(&request.target, false, GROUPS)?;
    let rules = load_rules(&OsFs, &opened.instance.root);
    let rule_set = rules.rule_set;
    let only = match &request.group {
        Some(text) => {
            let id = GroupId::new(text)
                .map_err(|e| refused(GROUPS, EditError::BadGroup(text.clone(), e)))?;
            if rule_set.group(&id).is_none() {
                let error = EditError::UnknownGroup(text.clone());
                return Err(unknown_or_refused(GROUPS, &error, rules.problem.as_deref()));
            }
            Some(id)
        }
        None => None,
    };
    let dir = opened.instance.profile_dir(&opened.profile);
    let checked =
        load_checked(&OsFs, &dir, &rule_set, &ids(&opened.mods)).map_err(|e| refused(GROUPS, e))?;
    progress.report(&Event::step("list-files", "picks.groups.listing"));
    let listing = list_mods(&OsFs, &opened.mods, &|relative| {
        nvmod_deploy::is_mod_metadata(relative)
    });
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let classification = classify(listing.paths(), &rule_set, &UseTable::new());
    progress.report(&Event::step("read-facts", "picks.groups.reading"));
    let all = |_: &GroupId| true;
    let offerings = read_offerings(&OsFs, &listing, &classification, &all);
    let meshes = read_mesh_table(&OsFs, &listing, &classification, &all);
    let preview = preview(&offerings, &classification);
    let loaded = load_order(&opened.instance, &opened.profile, &listing.archives());
    let resolution = resolve(
        &listing.sources(&loaded),
        &checked.picks,
        &classification,
        &meshes,
    );
    let mut report = groups_report(
        &rule_set,
        &checked.picks,
        &checked.problems,
        &classification,
        &preview,
        &resolution,
    );
    report.problems.extend(rules.problem);
    report.problems.extend(listing.problems.iter().cloned());
    report.problems.extend(listing.not_loaded(&loaded));
    if let Some(id) = only {
        report.groups.retain(|g| g.id == id.as_str());
    }
    Ok(Outcome::Done(report))
}

/// The asset rules of the Instance in `instance`: the player's file, whether it is in use, and the groups. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the Instance cannot be opened. A file of rules with a mistake is not an error: it is in
/// `problem`.
pub fn rules(
    instance: &Path,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<RulesOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("read-rules", "picks.rules.reading"));
    let instance = crate::open(instance, false, RULES)?;
    let rules = load_rules(&OsFs, &instance.root);
    let file = instance.root.join(RULES_FILE);
    Ok(Outcome::Done(RulesOutput {
        // A file that cannot be looked at is there, and `problem` says what is wrong with it.
        exists: rules.problem.is_some() || file.exists(),
        file,
        problem: rules.problem,
        groups: rules
            .rule_set
            .groups()
            .iter()
            .map(|group| RuleGroup {
                id: group.id.as_str().to_owned(),
                title: group.title.clone(),
            })
            .collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_names_the_mod_field_as_mod_and_flattens_the_target() {
        let request: SetRequest = serde_json::from_str(
            r#"{"instance": "/games/fnv", "profile": "P", "group": "roads", "mod": "Crisp"}"#,
        )
        .expect("parses");
        assert_eq!(request.mod_name, "Crisp");
        assert_eq!(request.target.profile.as_deref(), Some("P"));
        assert!(!request.fallback);
        let clear: ClearRequest =
            serde_json::from_str(r#"{"instance": "/games/fnv", "group": "roads"}"#)
                .expect("parses");
        assert_eq!(clear.mod_name, None);
    }
}
