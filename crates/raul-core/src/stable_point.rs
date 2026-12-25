// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The last stable point of a profile: the position in the `nvmod-journal` the Instance was at when a stability
//! test passed, and the way back to it.
//!
//! A passed test records the id of the newest journal entry that is still in force (`""` when the profile had no
//! change yet). Reverting undoes, newest first, every entry that came after that id, with the same undo the
//! journal gives every change, so a revert is the same sequence of undos a person could make one by one.
//!
//! The point is kept per profile in `<instance>/.raul/stable-points.json`. A revert refuses, in plain words, when
//! there is no point, when the entry the point stands on was undone since, or when an entry after the point
//! belongs to another profile (undoing it too would change that profile).

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use nvmod_api::install::NextUndo;
use nvmod_instance::NvmodInstance;
use serde::{Deserialize, Serialize};

use crate::instance_lock::InstanceGuard;
use crate::versions::profile_signature;

/// The folder inside the Instance that holds `raul`'s own files.
const FOLDER: &str = ".raul";

/// The file of the stable points inside [`FOLDER`].
pub const FILE_NAME: &str = "stable-points.json";

/// The stable point of one profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StablePoint {
    /// The id of the newest journal entry in force when the test passed; empty for a profile with no change yet.
    pub journal: String,
    /// Unix seconds when the test passed.
    pub at_secs: u64,
    /// The setup then ([`profile_signature`]), `None` for a point of an older build. The journal does not see every
    /// change: a restored snapshot is none of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}

/// Why a stable point could not be recorded or used. `summary` is plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// A stable code: `no_stable_point`, `cannot_reach`, `other_profile`, `in_use`, `unreadable` or `failed`.
    pub code: &'static str,
    /// What went wrong and what to do.
    pub summary: String,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.summary)
    }
}

impl std::error::Error for Refusal {}

fn refusal(code: &'static str, summary: String) -> Refusal {
    Refusal { code, summary }
}

/// What a revert did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reverted {
    /// The journal entries undone, newest first.
    pub undone: Vec<String>,
    /// What was not removed because someone added or changed it since: where it is now, relative to the Instance folder.
    pub kept: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    #[serde(default)]
    profile: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    r#mod: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    at_ms: Option<u64>,
}

fn points_file(root: &Path) -> PathBuf {
    root.join(FOLDER).join(FILE_NAME)
}

fn journal_dir(root: &Path) -> PathBuf {
    root.join(".nvmod").join("journal")
}

/// Every journal entry of the Instance, oldest first. A folder without a readable `journal.json` is skipped.
fn entries(root: &Path) -> Vec<Entry> {
    let mut all: Vec<Entry> = fs::read_dir(journal_dir(root))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| fs::read_to_string(e.path().join("journal.json")).ok())
        .filter_map(|text| serde_json::from_str::<Entry>(&text).ok())
        .collect();
    all.sort_by(|a, b| a.id.cmp(&b.id));
    all
}

/// Whether a rollback undoes the entry: undone entries and sweeps are skipped by `nvmod_journal::rollback`.
fn in_force(entry: &Entry) -> bool {
    entry.status != "rolled-back" && entry.kind != "sweep"
}

/// The id of the newest journal entry in force, empty when there is none.
#[must_use]
pub fn current_position(root: &Path) -> String {
    entries(root)
        .into_iter()
        .rfind(in_force)
        .map_or_else(String::new, |e| e.id)
}

fn load(root: &Path) -> Result<BTreeMap<String, StablePoint>, Refusal> {
    let file = points_file(root);
    match fs::read_to_string(&file) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| {
            refusal(
                "unreadable",
                format!(
                    "The stable points in {} cannot be read: {e}",
                    file.display()
                ),
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(e) => Err(refusal(
            "unreadable",
            format!(
                "The stable points in {} cannot be read: {e}",
                file.display()
            ),
        )),
    }
}

fn save(root: &Path, points: &BTreeMap<String, StablePoint>) -> Result<(), Refusal> {
    let file = points_file(root);
    let failed = |e: &dyn fmt::Display| {
        refusal(
            "failed",
            format!(
                "The stable point could not be saved to {}: {e}",
                file.display()
            ),
        )
    };
    fs::create_dir_all(root.join(FOLDER)).map_err(|e| failed(&e))?;
    let text = serde_json::to_string_pretty(points).map_err(|e| failed(&e))?;
    let tmp = file.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(|e| failed(&e))?;
    fs::rename(&tmp, &file).map_err(|e| failed(&e))
}

/// The profile a command means: `profile` when given, else the Instance's default one.
///
/// # Errors
/// `no_instance` when the folder is not an Instance, `no_profile` when the profile does not exist.
pub fn resolve_profile(root: &Path, profile: Option<&str>) -> Result<String, Refusal> {
    let instance = NvmodInstance::open_read_only(root)
        .map_err(|e| refusal("no_instance", format!("{}: {e}", root.display())))?;
    instance
        .resolve_profile(profile)
        .map_err(|e| refusal("no_profile", e.to_string()))
}

/// The stable point of `profile`, `None` when no test has passed on it yet.
///
/// # Errors
/// `unreadable` when the file of the points cannot be read.
pub fn get(root: &Path, profile: &str) -> Result<Option<StablePoint>, Refusal> {
    Ok(load(root)?.remove(profile))
}

/// Records that the setup of `profile` is stable now: the position it is at in the journal.
///
/// # Errors
/// `unreadable` or `failed` when the file of the points cannot be read or written.
pub fn record(root: &Path, profile: &str, now: u64) -> Result<StablePoint, Refusal> {
    let mut points = load(root)?;
    let point = StablePoint {
        journal: current_position(root),
        at_secs: now,
        signature: Some(setup_now(root, profile)),
    };
    points.insert(profile.to_owned(), point.clone());
    save(root, &points)?;
    Ok(point)
}

/// [`record`] for the Instance's default profile: what a passed stability test in the window does.
///
/// # Errors
/// As [`resolve_profile`] and [`record`].
pub fn record_default(root: &Path, now: u64) -> Result<StablePoint, Refusal> {
    let profile = resolve_profile(root, None)?;
    record(root, &profile, now)
}

/// Whether the default profile has a stable point that a revert can reach now.
#[must_use]
pub fn reachable_default(root: &Path) -> bool {
    resolve_profile(root, None).is_ok_and(|profile| plan(root, &profile).is_ok())
}

fn setup_now(root: &Path, profile: &str) -> String {
    profile_signature(&root.join("profiles").join(profile))
}

/// The setup of `profile` that was recorded as stable, as its signature. For a point of an older build, which has none,
/// it is known only while nothing changed since.
///
/// # Errors
/// `unreadable` when the file of the points cannot be read.
pub fn setup(root: &Path, profile: &str) -> Result<Option<String>, Refusal> {
    Ok(get(root, profile)?.and_then(|point| {
        point
            .signature
            .or_else(|| (point.journal == current_position(root)).then(|| setup_now(root, profile)))
    }))
}

/// Where a profile stands against its stable point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// The point.
    pub point: StablePoint,
    /// The changes since, newest first: what [`go_back`] undoes.
    pub later: Vec<NextUndo>,
    /// Whether the mods and plugins of now are those of the point; `None` when the point does not say.
    pub same_setup: Option<bool>,
}

/// Where `profile` stands against its stable point, `None` without one. Reads only.
///
/// # Errors
/// A [`Refusal`] when the journal cannot reach the point.
pub fn standing(root: &Path, profile: &str) -> Result<Option<Standing>, Refusal> {
    let Some(point) = get(root, profile)? else {
        return Ok(None);
    };
    let same_setup = point
        .signature
        .as_ref()
        .map(|then| *then == setup_now(root, profile));
    let later = later(root, profile)?
        .into_iter()
        .map(|entry| NextUndo {
            // An entry without a time has it in its id, as in the journal itself.
            at_ms: entry.at_ms.unwrap_or_else(|| {
                let millis = entry.id.split('-').next().unwrap_or_default();
                millis.parse().unwrap_or_default()
            }),
            cut_off: entry.status == "in-progress",
            journal: entry.id,
            kind: entry.kind,
            r#mod: entry.r#mod,
            profile: entry.profile,
            label: entry.label,
        })
        .collect();
    Ok(Some(Standing {
        point,
        later,
        same_setup,
    }))
}

/// What a revert would undo for `profile`, newest first, without changing anything.
///
/// # Errors
/// A [`Refusal`] when there is no stable point, or the journal cannot reach it.
pub fn plan(root: &Path, profile: &str) -> Result<Vec<String>, Refusal> {
    Ok(later(root, profile)?.into_iter().map(|e| e.id).collect())
}

/// The journal entries after the stable point of `profile`, newest first.
fn later(root: &Path, profile: &str) -> Result<Vec<Entry>, Refusal> {
    let Some(point) = get(root, profile)? else {
        return Err(refusal(
            "no_stable_point",
            format!(
                "Profile {profile} has no stable point yet. Run a stability test that passes, then there is something to go back to."
            ),
        ));
    };
    let all = entries(root);
    if !point.journal.is_empty() {
        match all.iter().find(|e| e.id == point.journal) {
            None => {
                return Err(refusal(
                    "cannot_reach",
                    "The change history no longer holds the stable point, so the setup cannot be taken back to it."
                        .to_owned(),
                ));
            }
            Some(e) if !in_force(e) => {
                return Err(refusal(
                    "cannot_reach",
                    "The changes that made the stable setup were undone since, so the history cannot take the setup back to it."
                        .to_owned(),
                ));
            }
            Some(_) => {}
        }
    }
    let later: Vec<Entry> = all
        .into_iter()
        .filter(|e| e.id > point.journal && in_force(e))
        .collect();
    if let Some(other) = later
        .iter()
        .find(|e| !e.profile.is_empty() && e.profile != profile)
    {
        return Err(refusal(
            "other_profile",
            format!(
                "Profile {} was changed since the stable point, and going back would undo that too. Undo it first, or go back by hand.",
                other.profile
            ),
        ));
    }
    Ok(later.into_iter().rev().collect())
}

/// Takes `profile` back to its stable point by undoing every change after it, newest first.
///
/// # Errors
/// A [`Refusal`] when there is no stable point, the journal cannot reach it, the Instance is in use, or an undo
/// failed (the undos before it stay done; run it again after fixing the cause).
pub fn revert(root: &Path, profile: &str) -> Result<Reverted, Refusal> {
    let _guard = InstanceGuard::acquire(root, "revert-stable")
        .map_err(|e| refusal("in_use", e.to_string()))?;
    go_back(root, profile)
}

/// [`revert`] for a caller that holds the Instance lock already.
///
/// # Errors
/// As [`revert`], but never `in_use`.
pub fn go_back(root: &Path, profile: &str) -> Result<Reverted, Refusal> {
    let todo = plan(root, profile)?;
    let mut kept = Vec::new();
    if todo.is_empty() {
        return Ok(Reverted { undone: todo, kept });
    }
    let instance = NvmodInstance::open(root)
        .map_err(|e| refusal("failed", format!("The Instance cannot be opened: {e:?}")))?;
    let mut undone = Vec::new();
    for id in todo {
        let report = nvmod_journal::rollback(&instance).map_err(|e| {
            refusal(
                "failed",
                format!("A change could not be undone, so the setup stayed partly reverted: {e:?}"),
            )
        })?;
        if report.journal != id {
            return Err(refusal(
                "failed",
                format!(
                    "The history changed while going back (expected {id}, undid {}); run it again.",
                    report.journal
                ),
            ));
        }
        undone.push(id);
        kept.extend(report.kept);
    }
    Ok(Reverted { undone, kept })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;

    fn entry(root: &Path, id: &str, profile: &str, status: &str, kind: &str) {
        let dir = journal_dir(root).join(id);
        fs::create_dir_all(&dir).unwrap();
        let doc =
            format!(r#"{{"id":"{id}","profile":"{profile}","status":"{status}","kind":"{kind}"}}"#);
        fs::write(dir.join("journal.json"), doc).unwrap();
    }

    #[test]
    fn the_position_skips_undone_entries_and_sweeps() {
        let t = TempDir::new("sp-position");
        assert_eq!(current_position(t.path()), "");
        entry(t.path(), "001", "P", "complete", "mods");
        entry(t.path(), "002", "P", "rolled-back", "mods");
        entry(t.path(), "003", "P", "complete", "sweep");
        assert_eq!(current_position(t.path()), "001");
    }

    #[test]
    fn a_plan_lists_the_later_entries_newest_first() {
        let t = TempDir::new("sp-plan");
        entry(t.path(), "001", "P", "complete", "mods");
        record(t.path(), "P", 5).unwrap();
        entry(t.path(), "002", "P", "complete", "mods");
        entry(t.path(), "003", "", "complete", "mods");
        assert_eq!(plan(t.path(), "P").unwrap(), ["003", "002"]);
        assert_eq!(get(t.path(), "P").unwrap().unwrap().at_secs, 5);
    }

    #[test]
    fn the_setup_of_a_point_of_an_older_build_is_known_until_the_first_change() {
        let t = TempDir::new("sp-older");
        entry(
            t.path(),
            "0000000000000005-000001-9",
            "P",
            "complete",
            "mods",
        );
        fs::create_dir_all(t.path().join(FOLDER)).unwrap();
        let old = r#"{"P":{"journal":"0000000000000005-000001-9","at_secs":5}}"#;
        fs::write(points_file(t.path()), old).unwrap();
        let now = setup_now(t.path(), "P");
        assert_eq!(setup(t.path(), "P").unwrap(), Some(now.clone()));
        entry(
            t.path(),
            "0000000000000007-000001-9",
            "P",
            "in-progress",
            "sort",
        );
        assert_eq!(setup(t.path(), "P").unwrap(), None);
        let standing = standing(t.path(), "P").unwrap().unwrap();
        assert_eq!(standing.same_setup, None);
        record(t.path(), "P", 6).unwrap();
        assert_eq!(setup(t.path(), "P").unwrap(), Some(now));
    }

    #[test]
    fn another_profiles_change_after_the_point_refuses() {
        let t = TempDir::new("sp-other");
        record(t.path(), "P", 1).unwrap();
        entry(t.path(), "002", "Q", "complete", "mods");
        let why = plan(t.path(), "P").unwrap_err();
        assert_eq!(why.code, "other_profile");
        assert!(why.to_string().contains("Profile Q"));
    }

    #[test]
    fn a_point_whose_entry_is_gone_or_undone_cannot_be_reached() {
        let t = TempDir::new("sp-gone");
        entry(t.path(), "001", "P", "complete", "mods");
        record(t.path(), "P", 1).unwrap();
        fs::remove_dir_all(journal_dir(t.path()).join("001")).unwrap();
        assert_eq!(plan(t.path(), "P").unwrap_err().code, "cannot_reach");
        entry(t.path(), "001", "P", "rolled-back", "mods");
        assert_eq!(plan(t.path(), "P").unwrap_err().code, "cannot_reach");
    }

    #[test]
    fn an_unreadable_points_file_is_refused() {
        let t = TempDir::new("sp-bad");
        fs::create_dir_all(t.path().join(FOLDER)).unwrap();
        fs::write(points_file(t.path()), "not json").unwrap();
        assert_eq!(get(t.path(), "P").unwrap_err().code, "unreadable");
        assert_eq!(record(t.path(), "P", 1).unwrap_err().code, "unreadable");
        fs::remove_file(points_file(t.path())).unwrap();
        fs::create_dir(points_file(t.path())).unwrap();
        assert_eq!(get(t.path(), "P").unwrap_err().code, "unreadable");
    }

    #[test]
    fn reverting_a_folder_that_is_not_an_instance_fails_plainly() {
        let t = TempDir::new("sp-noinst");
        entry(t.path(), "001", "P", "complete", "mods");
        record(t.path(), "P", 1).unwrap();
        entry(t.path(), "002", "P", "complete", "mods");
        assert_eq!(revert(t.path(), "P").unwrap_err().code, "failed");
        assert_eq!(
            revert(t.path(), "Nope").unwrap_err().code,
            "no_stable_point"
        );
    }
}
