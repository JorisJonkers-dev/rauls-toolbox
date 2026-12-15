// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The groups of the Mods page: which mods sit in which group, the sections the page draws for a search and a
//! filter, the group menu and the drag and drop rules (F-MODS-02, F-MODS-06, F-MODS-09, F-MODS-12).
//!
//! Nothing here is stored. A group is a separator of the profile's `modlist.txt`, and the model reads the groups
//! off the rows `raul mods list` printed ([`Groups::from_entries`]); every change is a `raul mods` command that the
//! page starts, and the model only says which one: where a group goes ([`Spot`]), where a new group goes, where a
//! Mod dropped on a card goes ([`Landing`]), where an installed Mod goes ([`Install`]) and what a delete does to the
//! Mods of the group ([`Groups::delete_note`]). The groups, their order and their members are per profile (the file
//! is); the separator folders, and so the labels, are shared by every profile (nvmod's decision of 2026-11-29).
//!
//! In the file a separator closes its group: the entries above it, back to the previous separator, are its
//! members, and the entries below the last separator are in no group. They fall into the implicit [`UNGROUPED`]
//! bucket, which always comes last and cannot be renamed, moved or deleted.

use crate::dialog::{NameError, validate_name};
use crate::mods::ModRow;
use crate::pages::mods::ModEntry;

/// The implicit bucket of mods that are in no group.
pub const UNGROUPED: &str = "Ungrouped";
/// Menu item: rename a group (not offered for [`UNGROUPED`]).
pub const MENU_RENAME: &str = "Rename…";
/// Menu item: move a group one place up.
pub const MENU_MOVE_UP: &str = "Move up";
/// Menu item: move a group one place down.
pub const MENU_MOVE_DOWN: &str = "Move down";
/// Menu item: delete a group (not offered for [`UNGROUPED`]).
pub const MENU_DELETE: &str = "Delete group…";
/// Tooltip of [`MENU_DELETE`] when the group is the last one.
pub const MENU_DELETE_HINT: &str = "Its Mods move to Ungrouped";
/// The button that opens the new-group dialog.
pub const NEW_GROUP_BUTTON: &str = "New group";
/// Title of the new-group dialog.
pub const NEW_GROUP_TITLE: &str = "New group";
/// The OK button of the new-group dialog.
pub const NEW_GROUP_OK: &str = "Create group";
/// Title of the rename dialog.
pub const RENAME_TITLE: &str = "Rename group";
/// The OK button of the rename dialog.
pub const RENAME_OK: &str = "Rename";
/// The OK button of the delete confirmation.
pub const DELETE_OK: &str = "Delete group";
/// Body of the delete confirmation for the last group.
pub const DELETE_BODY: &str = "Its Mods move to Ungrouped. Nothing is uninstalled.";
/// Text of an empty group.
pub const EMPTY_GROUP: &str =
    "Empty group. Drag mods here, or use Move to group in a mod’s details.";
/// Text of an empty [`UNGROUPED`] bucket.
pub const EMPTY_UNGROUPED: &str = "Mods without a group land here.";
/// Text when a search or filter matches no mod (without the quoted query).
pub const NO_MATCH: &str = "No mods match";
/// The button next to [`NO_MATCH`].
pub const CLEAR_FILTERS: &str = "Clear filters";

/// Title of the delete confirmation for a group.
#[must_use]
pub fn delete_title(group: &str) -> String {
    format!("Delete the group “{group}”?")
}

/// The “no mods match” line: with the query in quotes when there is one.
#[must_use]
pub fn no_match_text(query: &str) -> String {
    if query.is_empty() {
        format!("{NO_MATCH}.")
    } else {
        format!("{NO_MATCH} “{query}”.")
    }
}

/// Which mods the page lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    /// Every mod.
    #[default]
    All,
    /// The mods that are on.
    On,
    /// The mods that are off.
    Off,
    /// The mods the caller marks as needing attention (for example a missing master).
    Attention,
}

/// The on state of the members of a section, for the group switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    /// Every member is on.
    On,
    /// No member is on.
    Off,
    /// Some members are on and some off.
    Mixed,
}

/// One group: the label of its separator and the entries it holds, in file order (position 1 first).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The group's label, as `raul mods list` names it.
    pub name: String,
    /// The name of its separator entry in the list (`<label>_separator`): what a Mod is placed before to be last in
    /// the group, and after to be first in the next one.
    pub separator: String,
    /// The names of its entries, in the order of the list.
    pub members: Vec<String>,
}

/// What the page draws for one group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The group's name ([`UNGROUPED`] for the bucket).
    pub title: String,
    /// Whether this is the implicit bucket (no rename, no delete).
    pub ungrouped: bool,
    /// The count as the page shows it, the number of members (the switch beside it says how many are on); it counts every
    /// member, not only the visible ones.
    pub count: String,
    /// The group switch: `None` when the group has no mods (no switch is drawn).
    pub toggle: Option<Tri>,
    /// Whether the group is drawn unfolded (a search or filter unfolds every group).
    pub open: bool,
    /// The mods to draw, in load order.
    pub rows: Vec<ModRow>,
    /// The text of an empty group, when it has no mods at all.
    pub empty_text: Option<&'static str>,
}

/// Where a group goes, as `raul mods separator move` takes it: next to another group, named by its label. The group
/// goes to the place of the group it is dropped on, so the one it passes shifts the other way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spot {
    /// `--before <label>`: above that group.
    Before(String),
    /// `--after <label>`: below that group.
    After(String),
}

/// Where a Mod goes when it is dropped on a card and not on a row, as `raul mods reorder` takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Landing {
    /// `--before <label>_separator`: last in that group, which is also the way into an empty one.
    EndOf(String),
    /// `--bottom`: out of every group, last among the Mods that belong to none.
    Bottom,
}

/// Where an installed Mod goes, as `raul install` takes it: first in the group that was picked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Install {
    /// No flag, the top of the list: the first group starts there, and a list with no group has nothing else.
    Top,
    /// `--after <separator>`: right after the separator that closes the group above, which is the top of the group.
    After(String),
}

/// What a new group's separator is placed next to, as `raul mods separator add` takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewSpot {
    /// `--top`: the list has no separator yet, and a separator at the top is an empty group above every Mod.
    Top,
    /// `--after <separator>`: below the last group, above the Mods that belong to none. Never `--bottom`, which
    /// would take them into the new group.
    After(String),
}

/// The ordered groups read off the list, with the implicit [`UNGROUPED`] bucket after them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Groups {
    list: Vec<Group>,
    loose: Vec<String>,
}

impl Groups {
    /// The groups of a list as `raul mods list` printed it: a separator that is not the game's own closes a group,
    /// and each entry belongs to the group its `group` field names.
    #[must_use]
    pub fn from_entries(entries: &[ModEntry]) -> Self {
        let mut list: Vec<Group> = entries
            .iter()
            .filter(|e| e.boundary())
            .map(|e| Group {
                name: e.label().to_owned(),
                separator: e.name.clone(),
                members: Vec::new(),
            })
            .collect();
        let mut loose = Vec::new();
        for e in entries.iter().filter(|e| !e.boundary()) {
            match e
                .group
                .as_deref()
                .and_then(|g| list.iter_mut().find(|x| x.name == g))
            {
                Some(group) => group.members.push(e.name.clone()),
                None => loose.push(e.name.clone()),
            }
        }
        Self { list, loose }
    }

    /// The groups in order, without the implicit bucket.
    #[must_use]
    pub fn list(&self) -> &[Group] {
        &self.list
    }

    /// The names of the entries that belong to no group.
    #[must_use]
    pub fn loose(&self) -> &[String] {
        &self.loose
    }

    fn index(&self, name: &str) -> Option<usize> {
        self.list.iter().position(|g| g.name == name)
    }

    /// The name of the group a mod is in, or `None` for [`UNGROUPED`].
    #[must_use]
    pub fn group_of(&self, mod_name: &str) -> Option<&str> {
        self.list
            .iter()
            .find(|g| g.members.iter().any(|m| m == mod_name))
            .map(|g| g.name.as_str())
    }

    /// The sections to draw: the groups in order, then [`UNGROUPED`]. Rows are in load order. A search (case
    /// insensitive, on the mod name) or a filter other than `All` hides the sections without a match and
    /// unfolds the rest; without them every group shows, empty ones too. `open` says whether a group is unfolded
    /// (the page keeps that; it is not part of the list).
    pub fn sections(
        &self,
        rows: &[ModRow],
        filter: Filter,
        query: &str,
        attention: impl Fn(&ModRow) -> bool,
        open: impl Fn(&str) -> bool,
    ) -> Vec<Section> {
        let needle = query.to_lowercase();
        let filtered = !needle.is_empty() || filter != Filter::All;
        let matches = |row: &ModRow| {
            (needle.is_empty() || row.name.to_lowercase().contains(&needle))
                && match filter {
                    Filter::All => true,
                    Filter::On => row.enabled,
                    Filter::Off => !row.enabled,
                    Filter::Attention => attention(row),
                }
        };
        let build = |title: &str, ungrouped: bool, open: bool, members: Vec<&ModRow>| {
            let on = members.iter().filter(|r| r.enabled).count();
            let toggle = if members.is_empty() {
                None
            } else if on == members.len() {
                Some(Tri::On)
            } else if on == 0 {
                Some(Tri::Off)
            } else {
                Some(Tri::Mixed)
            };
            let empty_text = members.is_empty().then_some(if ungrouped {
                EMPTY_UNGROUPED
            } else {
                EMPTY_GROUP
            });
            Section {
                title: title.to_owned(),
                ungrouped,
                count: members.len().to_string(),
                toggle,
                open: open || filtered,
                rows: members
                    .iter()
                    .filter(|r| matches(r))
                    .map(|r| (*r).clone())
                    .collect(),
                empty_text,
            }
        };
        // One pass over the rows puts each in its group's bucket, the last bucket being the Mods of none: a list of
        // thousands of Mods is not searched once per Mod.
        let owner: std::collections::HashMap<&str, usize> = self
            .list
            .iter()
            .enumerate()
            .flat_map(|(i, g)| g.members.iter().map(move |m| (m.as_str(), i)))
            .collect();
        let mut buckets: Vec<Vec<&ModRow>> = vec![Vec::new(); self.list.len() + 1];
        for row in rows {
            let at = owner
                .get(row.name.as_str())
                .copied()
                .unwrap_or(self.list.len());
            buckets[at].push(row);
        }
        let loose = buckets.pop().unwrap_or_default();
        let mut out: Vec<Section> = self
            .list
            .iter()
            .zip(buckets)
            .map(|(g, members)| build(&g.name, false, open(&g.name), members))
            .collect();
        out.push(build(UNGROUPED, true, true, loose));
        if filtered {
            out.retain(|s| !s.rows.is_empty());
        }
        out
    }

    /// The label a new group is refused for, in the page's field: [`validate_name`] over the labels in use and
    /// [`UNGROUPED`].
    ///
    /// # Errors
    /// The [`NameError`] of the first rule the name breaks.
    pub fn check_label(&self, name: &str, current: Option<&str>) -> Result<String, NameError> {
        let mut taken: Vec<&str> = self.list.iter().map(|g| g.name.as_str()).collect();
        taken.push(UNGROUPED);
        validate_name(name, &taken, current)
    }

    /// Where a new group goes: below the last group and above the Mods that belong to none.
    #[must_use]
    pub fn new_group_spot(&self) -> NewSpot {
        self.list
            .last()
            .map_or(NewSpot::Top, |g| NewSpot::After(g.separator.clone()))
    }

    /// Where the group `name` goes when it takes the place of the group `onto`; `None` when it is dropped on
    /// itself, on [`UNGROUPED`] while it is the last group (nothing changes), or either is unknown. A drop on
    /// [`UNGROUPED`] puts the group last.
    #[must_use]
    pub fn spot_onto(&self, name: &str, onto: &str) -> Option<Spot> {
        let from = self.index(name)?;
        let last = self.list.len() - 1;
        let to = if onto == UNGROUPED {
            last
        } else {
            self.index(onto)?
        };
        self.spot_at(from, to)
    }

    /// Where the group `name` goes when it moves one place up (`delta` -1) or down (1); `None` at the end.
    #[must_use]
    pub fn spot_step(&self, name: &str, delta: i8) -> Option<Spot> {
        let from = self.index(name)?;
        let to = if delta < 0 {
            from.checked_sub(1)?
        } else {
            from + 1
        };
        self.spot_at(from, to)
    }

    fn spot_at(&self, from: usize, to: usize) -> Option<Spot> {
        let other = self.list.get(to)?;
        match to.cmp(&from) {
            std::cmp::Ordering::Less => Some(Spot::Before(other.name.clone())),
            std::cmp::Ordering::Greater => Some(Spot::After(other.name.clone())),
            std::cmp::Ordering::Equal => None,
        }
    }

    /// Where a Mod dropped on the card of `group` goes: last in it, or out of every group for [`UNGROUPED`].
    #[must_use]
    pub fn drop_on(&self, group: &str) -> Landing {
        if group == UNGROUPED {
            Landing::Bottom
        } else {
            Landing::EndOf(group.to_owned())
        }
    }

    /// Where an installed Mod goes to be first in `group` (`None` for [`UNGROUPED`]).
    #[must_use]
    pub fn install_in(&self, group: Option<&str>) -> Install {
        let above = match group {
            None => self.list.last(),
            Some(name) => self
                .index(name)
                .and_then(|i| i.checked_sub(1))
                .and_then(|i| self.list.get(i)),
        };
        above.map_or(Install::Top, |g| Install::After(g.separator.clone()))
    }

    /// What deleting the group `name` does to its Mods, for the confirmation: they join the group below, or no
    /// group when it is the last one. Their priority does not change, so nothing else moves.
    #[must_use]
    pub fn delete_note(&self, name: &str) -> Option<String> {
        let at = self.index(name)?;
        Some(match self.list.get(at + 1) {
            Some(below) => format!(
                "Its Mods join {}, the group below, and keep their priority. Nothing is uninstalled.",
                below.name
            ),
            None => DELETE_BODY.to_owned(),
        })
    }

    /// The enabled changes the group switch makes: if every mod of the group is on they all go off, otherwise
    /// they all go on. Only the mods that change are returned, as the mod name and its new state; the caller
    /// applies them to the profile.
    #[must_use]
    pub fn toggle_group(&self, rows: &[ModRow], group: &str) -> Vec<(String, bool)> {
        let members: Vec<&ModRow> = if group == UNGROUPED {
            rows.iter()
                .filter(|r| self.group_of(&r.name).is_none())
                .collect()
        } else {
            self.index(group).map_or_else(Vec::new, |at| {
                rows.iter()
                    .filter(|r| self.list[at].members.contains(&r.name))
                    .collect()
            })
        };
        let on = !members.iter().all(|r| r.enabled);
        members
            .into_iter()
            .filter(|r| r.enabled != on)
            .map(|r| (r.name.clone(), on))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, enabled: bool) -> ModRow {
        ModRow {
            name: name.to_owned(),
            enabled,
        }
    }

    fn entry(name: &str, group: Option<&str>) -> ModEntry {
        ModEntry {
            group: group.map(str::to_owned),
            ..ModEntry::named(name, 1)
        }
    }

    fn sep(label: &str) -> ModEntry {
        ModEntry {
            separator: true,
            group: Some(label.to_owned()),
            ..ModEntry::named(format!("{label}_separator"), 1)
        }
    }

    /// The file as nvmod lists it: a separator closes the group of the entries above it.
    fn entries() -> Vec<ModEntry> {
        vec![
            entry("YUP", Some("Fixes")),
            entry("NVAC", Some("Fixes")),
            entry("WRP", Some("Fixes")),
            sep("Fixes"),
            entry("Ojo Bueno", Some("Textures")),
            sep("Textures"),
            sep("Spare"),
            entry("FCO", None),
        ]
    }

    fn rows() -> Vec<ModRow> {
        vec![
            row("YUP", true),
            row("NVAC", false),
            row("WRP", true),
            row("Ojo Bueno", true),
            row("FCO", false),
        ]
    }

    fn groups() -> Groups {
        Groups::from_entries(&entries())
    }

    fn names(s: &Section) -> Vec<&str> {
        s.rows.iter().map(|r| r.name.as_str()).collect()
    }

    fn none(_: &ModRow) -> bool {
        false
    }

    fn unfolded(name: &str) -> bool {
        name != "Textures"
    }

    #[test]
    fn the_groups_are_the_separators_and_each_entry_is_in_the_group_its_field_names() {
        let g = groups();
        let names: Vec<&str> = g.list().iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["Fixes", "Textures", "Spare"]);
        assert_eq!(g.list()[0].members, ["YUP", "NVAC", "WRP"]);
        assert_eq!(g.list()[0].separator, "Fixes_separator");
        assert!(
            g.list()[2].members.is_empty(),
            "a separator right after another"
        );
        assert_eq!(g.loose(), ["FCO"]);
        assert_eq!(g.group_of("Ojo Bueno"), Some("Textures"));
        assert_eq!(g.group_of("FCO"), None);
        // A separator the game manages is a member, not a boundary.
        let mut list = entries();
        list.insert(
            0,
            ModEntry {
                foreign: true,
                separator: true,
                group: Some("Fixes".to_owned()),
                ..ModEntry::named("Game_separator", 1)
            },
        );
        let g = Groups::from_entries(&list);
        assert_eq!(g.list().len(), 3);
        assert_eq!(g.list()[0].members[0], "Game_separator");
        assert!(Groups::from_entries(&[]).list().is_empty());
    }

    #[test]
    fn sections_count_and_tri_state() {
        let s = groups().sections(&rows(), Filter::All, "", none, unfolded);
        assert_eq!(s.len(), 4);
        assert_eq!(s[0].count, "3");
        assert_eq!(s[0].toggle, Some(Tri::Mixed));
        assert_eq!(names(&s[0]), ["YUP", "NVAC", "WRP"]);
        assert_eq!(s[1].toggle, Some(Tri::On));
        assert!(!s[1].open);
        assert_eq!(s[2].toggle, None);
        assert_eq!(s[2].count, "0");
        assert_eq!(s[2].empty_text, Some(EMPTY_GROUP));
        assert_eq!(s[3].title, UNGROUPED);
        assert!(s[3].ungrouped);
        assert_eq!(s[3].toggle, Some(Tri::Off));
        assert_eq!(names(&s[3]), ["FCO"]);
    }

    #[test]
    fn filters_on_off_attention() {
        let g = groups();
        let on = g.sections(&rows(), Filter::On, "", none, unfolded);
        assert_eq!(
            on.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(),
            ["Fixes", "Textures"]
        );
        assert_eq!(names(&on[0]), ["YUP", "WRP"]);
        assert_eq!(on[0].count, "3");
        assert!(on[1].open);
        let off = g.sections(&rows(), Filter::Off, "", none, unfolded);
        assert_eq!(names(&off[0]), ["NVAC"]);
        assert_eq!(names(&off[1]), ["FCO"]);
        let att = g.sections(
            &rows(),
            Filter::Attention,
            "",
            |r| r.name == "WRP",
            unfolded,
        );
        assert_eq!(att.len(), 1);
        assert_eq!(names(&att[0]), ["WRP"]);
    }

    #[test]
    fn search_is_case_insensitive_on_the_name() {
        let s = groups().sections(&rows(), Filter::All, "oJO", none, unfolded);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].title, "Textures");
        assert!(s[0].open);
        assert!(
            groups()
                .sections(&rows(), Filter::All, "zzz", none, unfolded)
                .is_empty()
        );
    }

    #[test]
    fn empty_groups_show_only_without_search_or_filter() {
        let g = groups();
        let has_spare = |filter, query| {
            g.sections(&rows(), filter, query, none, unfolded)
                .iter()
                .any(|s| s.title == "Spare")
        };
        assert!(has_spare(Filter::All, ""));
        assert!(!has_spare(Filter::On, ""));
        assert!(!has_spare(Filter::All, "y"));
        let empty = Groups::default().sections(&[], Filter::All, "", none, unfolded);
        assert_eq!(empty[0].empty_text, Some(EMPTY_UNGROUPED));
    }

    #[test]
    fn a_label_is_checked_against_the_labels_in_use_ignoring_case_and_ungrouped() {
        let g = groups();
        assert_eq!(g.check_label("  Fixes2 ", None), Ok("Fixes2".to_owned()));
        assert_eq!(
            g.check_label("fixes", None),
            Err(NameError::Duplicate),
            "a label that exists, with other capitals"
        );
        assert_eq!(g.check_label("UNGROUPED", None), Err(NameError::Duplicate));
        assert_eq!(g.check_label("  ", None), Err(NameError::Empty));
        assert_eq!(
            g.check_label("FIXES", Some("Fixes")),
            Ok("FIXES".to_owned()),
            "a rename may change the capitals of its own label"
        );
        assert_eq!(
            g.check_label("textures", Some("Fixes")),
            Err(NameError::Duplicate)
        );
    }

    #[test]
    fn a_new_group_goes_below_the_last_group_never_to_the_bottom() {
        assert_eq!(
            groups().new_group_spot(),
            NewSpot::After("Spare_separator".to_owned())
        );
        assert_eq!(Groups::default().new_group_spot(), NewSpot::Top);
    }

    #[test]
    fn a_group_takes_the_place_of_the_group_it_is_dropped_on_and_the_ones_between_shift() {
        let g = groups();
        assert_eq!(
            g.spot_onto("Fixes", "Spare"),
            Some(Spot::After("Spare".to_owned()))
        );
        assert_eq!(
            g.spot_onto("Spare", "Fixes"),
            Some(Spot::Before("Fixes".to_owned()))
        );
        assert_eq!(
            g.spot_onto("Fixes", UNGROUPED),
            Some(Spot::After("Spare".to_owned())),
            "on the bucket it goes last among the groups"
        );
        assert_eq!(g.spot_onto("Spare", UNGROUPED), None, "already last");
        assert_eq!(g.spot_onto("Fixes", "Fixes"), None, "on itself");
        assert_eq!(g.spot_onto("Nope", "Fixes"), None);
        assert_eq!(g.spot_onto("Fixes", "Nope"), None);
        assert_eq!(
            g.spot_step("Textures", -1),
            Some(Spot::Before("Fixes".to_owned()))
        );
        assert_eq!(
            g.spot_step("Textures", 1),
            Some(Spot::After("Spare".to_owned()))
        );
        assert_eq!(g.spot_step("Fixes", -1), None, "the first cannot go up");
        assert_eq!(g.spot_step("Spare", 1), None, "the last cannot go down");
        assert_eq!(g.spot_step("Nope", 1), None);
    }

    #[test]
    fn a_mod_dropped_on_a_card_goes_last_in_its_group_or_out_of_every_group() {
        let g = groups();
        assert_eq!(g.drop_on("Spare"), Landing::EndOf("Spare".to_owned()));
        assert_eq!(g.drop_on(UNGROUPED), Landing::Bottom);
    }

    #[test]
    fn an_installed_mod_goes_first_in_its_group_after_the_separator_above_it() {
        let g = groups();
        assert_eq!(g.install_in(Some("Fixes")), Install::Top);
        assert_eq!(
            g.install_in(Some("Textures")),
            Install::After("Fixes_separator".to_owned())
        );
        assert_eq!(
            g.install_in(None),
            Install::After("Spare_separator".to_owned()),
            "Ungrouped starts below the last separator"
        );
        assert_eq!(Groups::default().install_in(None), Install::Top);
        assert_eq!(g.install_in(Some("Gone")), Install::Top);
    }

    #[test]
    fn deleting_a_group_says_where_its_mods_go() {
        let g = groups();
        assert!(
            g.delete_note("Fixes")
                .is_some_and(|t| t.contains("join Textures"))
        );
        assert_eq!(g.delete_note("Spare").as_deref(), Some(DELETE_BODY));
        assert_eq!(g.delete_note("Nope"), None);
    }

    #[test]
    fn toggle_group_turns_all_on_or_all_off() {
        let g = groups();
        let mut changes = g.toggle_group(&rows(), "Fixes");
        changes.sort();
        assert_eq!(changes, [("NVAC".to_owned(), true)]);
        let all_on = [row("YUP", true), row("NVAC", true), row("WRP", true)];
        let mut off = g.toggle_group(&all_on, "Fixes");
        off.sort();
        assert_eq!(
            off,
            [
                ("NVAC".to_owned(), false),
                ("WRP".to_owned(), false),
                ("YUP".to_owned(), false)
            ]
        );
        assert_eq!(
            g.toggle_group(&rows(), UNGROUPED),
            [("FCO".to_owned(), true)]
        );
        assert!(g.toggle_group(&rows(), "Spare").is_empty());
    }
}
