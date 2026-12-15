// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! Versions of the Profile (the Versions page, ADR-0025): the saved points of a Profile, the one it is on, what has
//! changed since, and what each takes on disk.
//!
//! The page reads `raul versions list --json` and makes a change with `raul versions save|update|revert|discard|delete`.
//! This module is toolkit-free: it parses those documents, holds the commands and says the numbers the page shows.

use serde::Deserialize;

use super::mods::{date_text, size_text};
use super::settings::Command;
use crate::changes::{Changes, Group, Snapshot, between};
use crate::dialog::{NameError, validate_name};
use crate::mods::ModRow;

/// A version smaller than this is shown as `< 0.1 GB`, the demo's wording.
const SMALL_BYTES: u64 = 100_000_000;

/// One saved version, as `raul versions list` reports it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Saved {
    /// The stable id the commands take.
    pub id: String,
    /// The name the person gave it.
    pub name: String,
    /// Unix seconds when it was saved or last updated.
    pub saved_at: i64,
    /// The setup signature, what a stability test is matched with.
    pub signature: String,
    /// Bytes its snapshot takes on disk.
    #[serde(default)]
    pub bytes: u64,
    /// Whether the setup it holds passed a stability test and has not changed since.
    #[serde(default)]
    pub stable: bool,
    /// How many mods the version lists.
    #[serde(default)]
    pub mods: usize,
    /// How many of them are enabled.
    #[serde(default)]
    pub enabled: usize,
    /// How many plugins are active.
    #[serde(default)]
    pub plugins: usize,
    /// Whether it enables Tale of Two Wastelands.
    #[serde(default)]
    pub tale: bool,
}

/// What a profile holds, as `raul versions list --json` prints it: the mods in priority order, the groups and which
/// group each mod is in, the active plugins in load order and whether Tale of Two Wastelands is on.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct ContentsDoc {
    /// The mods, highest priority first.
    #[serde(default)]
    pub mods: Vec<ModDoc>,
    /// The groups in order.
    #[serde(default)]
    pub groups: Vec<GroupDoc>,
    /// `(mod, group id)` for each mod in a group.
    #[serde(default)]
    pub membership: Vec<(String, String)>,
    /// `(plugin, active)` in load order.
    #[serde(default)]
    pub plugins: Vec<(String, bool)>,
    /// Whether Tale of Two Wastelands is on.
    #[serde(default)]
    pub tale: bool,
}

/// One mod of a [`ContentsDoc`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ModDoc {
    /// The mod's folder name.
    pub name: String,
    /// Whether it is enabled.
    pub enabled: bool,
}

/// One group of a [`ContentsDoc`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GroupDoc {
    /// The group's id.
    pub id: String,
    /// The name it shows.
    pub name: String,
}

impl ContentsDoc {
    /// The document as the change model reads a snapshot.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            mods: self
                .mods
                .iter()
                .map(|m| ModRow {
                    name: m.name.clone(),
                    enabled: m.enabled,
                })
                .collect(),
            groups: self
                .groups
                .iter()
                .map(|g| Group {
                    id: g.id.clone(),
                    name: g.name.clone(),
                })
                .collect(),
            membership: self.membership.clone(),
            plugins: self.plugins.clone(),
            tale: self.tale,
            lod: Vec::new(),
        }
    }
}

/// One file of the Profile that differs from its current version.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Difference {
    /// The file, relative to the Profile folder.
    pub path: String,
    /// `added`, `changed` or `removed`.
    pub kind: String,
}

/// What `raul versions list --json` says about the Profile.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Listed {
    /// The Profile.
    pub profile: String,
    /// The version the Profile is on.
    pub current: Option<Saved>,
    /// `Some(true)` when the Profile differs from its current version (or its baseline); `None` when there is nothing
    /// to compare with.
    pub changed: Option<bool>,
    /// The files that differ.
    #[serde(default)]
    pub differences: Vec<Difference>,
    /// The versions, oldest first.
    #[serde(default)]
    pub versions: Vec<Saved>,
    /// What the Profile holds now.
    #[serde(default)]
    pub live: Option<ContentsDoc>,
    /// What the current version holds.
    #[serde(default)]
    pub current_contents: Option<ContentsDoc>,
}

impl Listed {
    /// The versions newest first, as the page lists them.
    pub fn newest_first(&self) -> Vec<&Saved> {
        let mut all: Vec<&Saved> = self.versions.iter().collect();
        all.sort_by_key(|v| std::cmp::Reverse(v.saved_at));
        all
    }

    /// The bytes all versions take, each snapshot counted once.
    pub fn total_bytes(&self) -> u64 {
        self.versions.iter().map(|v| v.bytes).sum()
    }

    /// What changed since the current version, mod by mod: `None` when the Profile's contents were not read. Before
    /// the first save the current version holds nothing, so every mod then counts as installed.
    pub fn changes(&self) -> Option<Changes> {
        let live = self.live.as_ref()?.snapshot();
        let current = self
            .current_contents
            .as_ref()
            .map_or_else(Snapshot::default, ContentsDoc::snapshot);
        Some(between(&current, &live))
    }

    /// Whether the version with `id` is the one the Profile is on.
    pub fn is_current(&self, id: &str) -> bool {
        self.current.as_ref().is_some_and(|c| c.id == id)
    }
}

/// Reads the document of `raul versions list --json`.
///
/// # Errors
/// The parser's message when the text is not that document.
pub fn parse_list(stdout: &str) -> Result<Listed, String> {
    serde_json::from_str(stdout.trim()).map_err(|e| e.to_string())
}

/// `raul versions list --instance <dir> --profile <name> --json`, read only.
pub fn list_command(instance: &str) -> Command {
    Command::read(
        "versions-list",
        2,
        &["versions", "list", "--instance", instance],
    )
}

/// `raul versions save <name> --instance <dir>`: a new version, which becomes the current one.
pub fn save_command(instance: &str, name: &str) -> Command {
    Command::write(
        "versions-save",
        2,
        &["versions", "save", name, "--instance", instance],
    )
}

/// `raul versions update --instance <dir>`: the current version becomes the Profile as it is now.
pub fn update_command(instance: &str) -> Command {
    Command::write(
        "versions-update",
        2,
        &["versions", "update", "--instance", instance],
    )
}

/// `raul versions revert <id> --instance <dir>`: the Profile goes back to that version and is on it.
pub fn revert_command(instance: &str, id: &str) -> Command {
    Command::write(
        "versions-revert",
        2,
        &["versions", "revert", id, "--instance", instance],
    )
}

/// `raul versions discard --instance <dir>`: the changes since the current version are dropped.
pub fn discard_command(instance: &str) -> Command {
    Command::write(
        "versions-discard",
        2,
        &["versions", "discard", "--instance", instance],
    )
}

/// `raul versions delete <id> --instance <dir>`: a version the Profile is not on goes; its files stay.
pub fn delete_command(instance: &str, id: &str) -> Command {
    Command::write(
        "versions-delete",
        2,
        &["versions", "delete", id, "--instance", instance],
    )
}

/// The size a version shows: `< 0.1 GB` below a tenth of a gigabyte, else the size of the Mods page.
pub fn version_size(bytes: u64) -> String {
    if bytes < SMALL_BYTES {
        "< 0.1 GB".to_owned()
    } else {
        size_text(bytes)
    }
}

/// The date a version was saved, as the Mods page writes days: `29 Nov 2026`.
pub fn saved_on(saved_at: i64) -> String {
    date_text(
        u64::try_from(saved_at.max(0))
            .unwrap_or(0)
            .saturating_mul(1000),
    )
}

/// The header's line: `2 versions · 0.1 GB`.
pub fn header_line(versions: usize, bytes: u64) -> String {
    let count = if versions == 1 {
        "1 version".to_owned()
    } else {
        format!("{versions} versions")
    };
    format!("{count} · {}", version_size(bytes))
}

/// Checks a name typed for a new version against the names already saved.
///
/// # Errors
/// The model's [`NameError`]: an empty or too long name, or one that is taken.
pub fn check_name(listed: &Listed, typed: &str) -> Result<String, NameError> {
    let existing: Vec<&str> = listed.versions.iter().map(|v| v.name.as_str()).collect();
    validate_name(typed, &existing, None)
}

/// The sentence under "Create new version": the current mods and order stay under the name.
pub fn create_body(current: &str) -> String {
    format!("The current mods and order are kept under this name. {current} stays as it was.")
}

/// What a revert to a version says it does, from the list: the version is on the Profile, the others stay.
pub fn revert_body(name: &str, changed: bool) -> String {
    if changed {
        format!(
            "Mods and order become \u{201c}{name}\u{201d} again, and the changes since the current version are dropped. Other versions stay in the list."
        )
    } else {
        format!(
            "Mods and order become \u{201c}{name}\u{201d} again. Other versions stay in the list."
        )
    }
}

/// The line a version's details give for its mods: `6 of 15 enabled · TTW`.
pub fn mods_line(v: &Saved) -> String {
    let ttw = if v.tale { " · TTW" } else { "" };
    format!("{} of {} enabled{ttw}", v.enabled, v.mods)
}

/// The line a version's details give for its plugins: `14 active`.
pub fn plugins_line(v: &Saved) -> String {
    format!("{} active", v.plugins)
}

/// The line under "Delete “name”?": what the delete frees.
pub fn delete_cost(bytes: u64) -> String {
    format!("Frees {}", version_size(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::changes::Kind;

    const LISTED: &str = r#"{"ok":true,"profile":"Beautiful",
        "current":{"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":300000000},
        "changed":true,"differences":[{"path":"modlist.txt","kind":"changed"}],
        "versions":[
          {"id":"a","name":"First","saved_at":1794657600,"signature":"s1","bytes":5000},
          {"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":300000000}],
        "summary":"x"}"#;

    #[test]
    fn the_list_is_read_newest_first_with_its_current_version() {
        let listed = parse_list(LISTED).unwrap();
        let names: Vec<&str> = listed
            .newest_first()
            .iter()
            .map(|v| v.name.as_str())
            .collect();
        assert_eq!(names, ["Second", "First"]);
        assert!(listed.is_current("b"));
        assert!(!listed.is_current("a"));
        assert_eq!(listed.changed, Some(true));
        assert_eq!(listed.total_bytes(), 300_005_000);
    }

    #[test]
    fn a_tiny_version_reads_under_a_tenth_of_a_gigabyte_and_the_header_counts_them() {
        assert_eq!(version_size(5_000), "< 0.1 GB");
        assert_eq!(version_size(1_200_000_000), "1.2 GB");
        assert_eq!(header_line(2, 300_005_000), "2 versions · 300 MB");
        assert_eq!(header_line(1, 0), "1 version · < 0.1 GB");
    }

    #[test]
    fn a_version_says_what_it_holds_and_its_stability() {
        let mut v = parse_list(LISTED).unwrap().versions.remove(1);
        v.mods = 15;
        v.enabled = 6;
        v.plugins = 14;
        v.tale = true;
        assert_eq!(mods_line(&v), "6 of 15 enabled · TTW");
        assert_eq!(plugins_line(&v), "14 active");
        v.tale = false;
        assert_eq!(mods_line(&v), "6 of 15 enabled");
    }

    #[test]
    fn the_changes_are_read_mod_by_mod_against_the_current_version() {
        let listed = parse_list(
            r#"{"ok":true,"profile":"Mine","current":null,"changed":true,"differences":[],"versions":[],
            "current_contents":{"mods":[{"name":"Flora","enabled":false}],"groups":[],"membership":[],"plugins":[],"tale":false},
            "live":{"mods":[{"name":"Flora","enabled":true}],"groups":[],"membership":[],"plugins":[],"tale":true}}"#,
        )
        .unwrap();
        let changes = listed.changes().unwrap();
        let kinds: Vec<_> = changes.sections().iter().map(|s| s.kind).collect();
        assert_eq!(kinds, [Kind::Enabled, Kind::Tale]);
        let none = parse_list(LISTED).unwrap();
        assert!(none.changes().is_none());
    }

    #[test]
    fn a_typed_name_is_checked_against_the_saved_versions() {
        let listed = parse_list(LISTED).unwrap();
        assert_eq!(check_name(&listed, "  Third ").unwrap(), "Third");
        assert_eq!(check_name(&listed, "first"), Err(NameError::Duplicate));
        assert_eq!(check_name(&listed, "  "), Err(NameError::Empty));
        assert_eq!(
            NameError::Duplicate.text(crate::dialog::Named::Version),
            Some("A version with that name exists.")
        );
    }

    #[test]
    fn the_commands_name_the_verbs_and_the_instance() {
        assert_eq!(
            revert_command("/i", "a").shown(),
            "raul versions revert a --instance /i"
        );
        assert_eq!(
            delete_command("/i", "a").rest(),
            ["a", "--instance", "/i"].map(str::to_owned)
        );
        assert!(delete_command("/i", "a").writes);
        assert!(!list_command("/i").writes);
    }
}
