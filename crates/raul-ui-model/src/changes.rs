// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! What changed since the current version of a profile (ADR-0025): the changes bar and the View changes dialog read it.
//!
//! A [`Snapshot`] holds what a version keeps of a profile: the mods in load order with their enabled state, the
//! groups and which group each mod is in, the plugins in load order, whether Tale of Two Wastelands is on, and the LOD
//! settings. [`between`] lists what differs between the current version and the live profile, in the sections the
//! dialog shows. [`Undo`] names the one change a line of the dialog takes back, and [`Snapshot::undo`] takes it back
//! in the live snapshot; [`Snapshot::restore`] puts the whole profile back to a version (Discard all). Nothing here
//! writes a version: a version is made only when the person saves (ADR-0025).

use crate::mods::ModRow;

/// A group of mods, as a version keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Group {
    /// The group's id, which stays when it is renamed.
    pub id: String,
    /// The name the group shows.
    pub name: String,
}

/// What a version holds of a profile that the Toolbox shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snapshot {
    /// The mods in load priority order, the first with the highest priority.
    pub mods: Vec<ModRow>,
    /// The groups in their order.
    pub groups: Vec<Group>,
    /// Which group each mod is in, by group id. A mod with no entry is in no group.
    pub membership: Vec<(String, String)>,
    /// The plugins in load order, with whether each is enabled.
    pub plugins: Vec<(String, bool)>,
    /// Whether Tale of Two Wastelands is enabled.
    pub tale: bool,
    /// The LOD settings as (name, value) pairs, in the order the page shows them.
    pub lod: Vec<(String, String)>,
}

/// The sections of the dialog, in the order it shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Mods that are in the live profile and not in the version.
    Installed,
    /// Mods that are in the version and not in the live profile.
    Removed,
    /// Mods whose enabled state differs.
    Enabled,
    /// Mods that moved in the load order.
    Order,
    /// Groups added, deleted, renamed or moved, and mods that changed group.
    Groups,
    /// Plugins whose enabled state or load order differs.
    Plugins,
    /// LOD settings whose value differs.
    Lod,
    /// Whether Tale of Two Wastelands is enabled.
    Tale,
}

impl Kind {
    /// Every section, in the order the dialog shows them.
    pub const ALL: [Kind; 8] = [
        Kind::Installed,
        Kind::Removed,
        Kind::Enabled,
        Kind::Order,
        Kind::Groups,
        Kind::Plugins,
        Kind::Lod,
        Kind::Tale,
    ];

    /// The section's title, as the dialog writes it before its count.
    pub const fn title(self) -> &'static str {
        match self {
            Kind::Installed => "Mods installed",
            Kind::Removed => "Mods removed",
            Kind::Enabled => "Enabled or disabled",
            Kind::Order => "Load order",
            Kind::Groups => "Groups",
            Kind::Plugins => "Plugins",
            Kind::Lod => "LOD settings",
            Kind::Tale => "Tale of Two Wastelands",
        }
    }
}

/// A change a line of the dialog takes back. Each names what it puts back; the undo of a line never touches the
/// other lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Undo {
    /// The enabled state of this mod.
    Enabled(String),
    /// Takes this installed mod out of the profile again.
    Installed(String),
    /// Puts this removed mod back into the profile.
    Removed(String),
    /// The group of this mod.
    Membership(String),
    /// This group: added groups are taken out, deleted ones put back, renamed ones renamed back.
    Group(String),
    /// The order of the groups.
    GroupOrder,
    /// The load order of the mods.
    Order,
    /// The enabled state of this plugin.
    Plugin(String),
    /// The load order of the plugins.
    PluginOrder,
    /// The value of this LOD setting.
    Lod(String),
    /// Whether Tale of Two Wastelands is enabled.
    Tale,
}

/// One change in a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// What changed: a mod, a group, a plugin, a LOD setting or Tale of Two Wastelands.
    pub name: String,
    /// The value before, when there is one (`disabled`, `#3`, `Balanced`, a group name).
    pub from: Option<String>,
    /// The value after, or the word that says what happened (`installed`, `removed`, `added`, `deleted`).
    pub to: String,
    /// The undo of this change.
    pub undo: Option<Undo>,
}

/// A section of the dialog and its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Which section it is.
    pub kind: Kind,
    /// Its lines, in the order the changes were found.
    pub lines: Vec<Line>,
}

/// Everything that differs between the current version and the live profile, by section. Sections with no change
/// are left out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Changes {
    sections: Vec<Section>,
}

impl Changes {
    /// The sections that have changes, in the dialog's order.
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// Whether nothing differs, so the bar goes away.
    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    /// How many changes there are in all.
    pub fn len(&self) -> usize {
        self.sections.iter().map(|s| s.lines.len()).sum()
    }
}

impl Changes {
    /// The same changes with no undo on any line: for a Profile whose changes are undone only as a whole.
    #[must_use]
    pub fn without_undo(&self) -> Changes {
        Changes {
            sections: self
                .sections
                .iter()
                .map(|s| Section {
                    kind: s.kind,
                    lines: s
                        .lines
                        .iter()
                        .map(|l| Line {
                            undo: None,
                            ..l.clone()
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

/// The changes from `current` (the version) to `now` (the live profile).
pub fn between(current: &Snapshot, now: &Snapshot) -> Changes {
    let sections = [
        // A mod that was only added to the profile is not a change to save: it counts once it is enabled.
        (Kind::Installed, installed_lines(current, now)),
        (Kind::Removed, removed_lines(current, now)),
        (Kind::Enabled, enabled_lines(current, now)),
        (Kind::Order, order_lines(current, now)),
        (Kind::Groups, groups_lines(current, now)),
        (Kind::Plugins, plugin_lines(current, now)),
        (Kind::Lod, lod_lines(current, now)),
        (Kind::Tale, tale_lines(current, now)),
    ];
    Changes {
        sections: sections
            .into_iter()
            .filter(|(_, lines)| !lines.is_empty())
            .map(|(kind, lines)| Section { kind, lines })
            .collect(),
    }
}

fn line(name: &str, from: Option<String>, to: String, undo: Option<Undo>) -> Line {
    Line {
        name: name.to_owned(),
        from,
        to,
        undo,
    }
}

fn mod_names(s: &Snapshot) -> Vec<String> {
    s.mods.iter().map(|m| m.name.clone()).collect()
}

fn group_ids(s: &Snapshot) -> Vec<String> {
    s.groups.iter().map(|g| g.id.clone()).collect()
}

fn plugin_names(s: &Snapshot) -> Vec<String> {
    s.plugins.iter().map(|(n, _)| n.clone()).collect()
}

fn installed_lines(current: &Snapshot, now: &Snapshot) -> Vec<Line> {
    now.mods
        .iter()
        .filter(|m| m.enabled && !current.mods.iter().any(|c| c.name == m.name))
        .map(|m| {
            line(
                &m.name,
                None,
                "installed".to_owned(),
                Some(Undo::Installed(m.name.clone())),
            )
        })
        .collect()
}

fn removed_lines(current: &Snapshot, now: &Snapshot) -> Vec<Line> {
    current
        .mods
        .iter()
        // A disabled mod that is deleted changes nothing the profile runs; an enabled one does.
        .filter(|c| c.enabled && !now.mods.iter().any(|m| m.name == c.name))
        .map(|c| {
            line(
                &c.name,
                None,
                "removed".to_owned(),
                Some(Undo::Removed(c.name.clone())),
            )
        })
        .collect()
}

fn enabled_lines(current: &Snapshot, now: &Snapshot) -> Vec<Line> {
    now.mods
        .iter()
        .filter_map(|m| {
            let c = current.mods.iter().find(|c| c.name == m.name)?;
            (c.enabled != m.enabled).then(|| {
                line(
                    &m.name,
                    Some(word(c.enabled).to_owned()),
                    word(m.enabled).to_owned(),
                    Some(Undo::Enabled(m.name.clone())),
                )
            })
        })
        .collect()
}

/// The names of `names` that `other` has too, in `names`' order: the order of what both have, so a mod added or
/// deleted by itself moves nobody.
fn shared(names: Vec<String>, other: &[String]) -> Vec<String> {
    names.into_iter().filter(|n| other.contains(n)).collect()
}

/// The mods that changed group, as lines of the Groups section.
fn membership_lines(current: &Snapshot, now: &Snapshot) -> Vec<Line> {
    now.mods
        .iter()
        .filter_map(|m| {
            current.mods.iter().find(|c| c.name == m.name)?;
            let (was, is) = (current.group_of(&m.name), now.group_of(&m.name));
            (was != is).then(|| {
                line(
                    &m.name,
                    Some(current.group_name(was)),
                    now.group_name(is),
                    Some(Undo::Membership(m.name.clone())),
                )
            })
        })
        .collect()
}

fn order_lines(current: &Snapshot, now: &Snapshot) -> Vec<Line> {
    moved(
        &shared(mod_names(current), &mod_names(now)),
        &shared(mod_names(now), &mod_names(current)),
    )
    .into_iter()
    .map(|(name, from, to)| {
        line(
            &name,
            Some(format!("#{from}")),
            format!("#{to}"),
            Some(Undo::Order),
        )
    })
    .collect()
}

/// Membership, groups added, renamed or deleted, and the order of the groups.
fn groups_lines(current: &Snapshot, now: &Snapshot) -> Vec<Line> {
    let mut lines = membership_lines(current, now);
    for g in &now.groups {
        match current.groups.iter().find(|x| x.id == g.id) {
            None => lines.push(line(
                &format!("{} group", g.name),
                None,
                "added".to_owned(),
                Some(Undo::Group(g.id.clone())),
            )),
            Some(old) if old.name != g.name => lines.push(line(
                &format!("{} group", g.name),
                None,
                format!("renamed {} → {}", old.name, g.name),
                Some(Undo::Group(g.id.clone())),
            )),
            Some(_) => {}
        }
    }
    for g in &current.groups {
        if !now.groups.iter().any(|x| x.id == g.id) {
            lines.push(line(
                &format!("{} group", g.name),
                None,
                "deleted".to_owned(),
                Some(Undo::Group(g.id.clone())),
            ));
        }
    }
    for (id, from, to) in moved(&group_ids(current), &group_ids(now)) {
        let name = now
            .groups
            .iter()
            .find(|g| g.id == id)
            .map_or(id.as_str(), |g| g.name.as_str());
        lines.push(line(
            &format!("{name} group"),
            Some(format!("#{from}")),
            format!("#{to}"),
            Some(Undo::GroupOrder),
        ));
    }
    lines
}

/// Plugins whose enabled state changed, then plugins whose load order changed.
fn plugin_lines(current: &Snapshot, now: &Snapshot) -> Vec<Line> {
    let mut lines: Vec<Line> = now
        .plugins
        .iter()
        .filter_map(|(name, on)| {
            let (_, before) = current.plugins.iter().find(|(n, _)| n == name)?;
            (before != on).then(|| {
                line(
                    name,
                    Some(word(*before).to_owned()),
                    word(*on).to_owned(),
                    Some(Undo::Plugin(name.clone())),
                )
            })
        })
        .collect();
    lines.extend(
        moved(
            &shared(plugin_names(current), &plugin_names(now)),
            &shared(plugin_names(now), &plugin_names(current)),
        )
        .into_iter()
        .map(|(name, from, to)| {
            line(
                &name,
                Some(format!("#{from}")),
                format!("#{to}"),
                Some(Undo::PluginOrder),
            )
        }),
    );
    lines
}

fn lod_lines(current: &Snapshot, now: &Snapshot) -> Vec<Line> {
    now.lod
        .iter()
        .filter_map(|(name, value)| {
            let (_, before) = current.lod.iter().find(|(n, _)| n == name)?;
            (before != value).then(|| {
                line(
                    name,
                    Some(before.clone()),
                    value.clone(),
                    Some(Undo::Lod(name.clone())),
                )
            })
        })
        .collect()
}

fn tale_lines(current: &Snapshot, now: &Snapshot) -> Vec<Line> {
    if current.tale == now.tale {
        return Vec::new();
    }
    vec![line(
        Kind::Tale.title(),
        Some(word(current.tale).to_owned()),
        word(now.tale).to_owned(),
        Some(Undo::Tale),
    )]
}

impl Snapshot {
    /// The group id of a mod, `None` when it is in no group.
    fn group_of(&self, name: &str) -> Option<&str> {
        self.membership
            .iter()
            .find(|(m, _)| m == name)
            .map(|(_, g)| g.as_str())
    }

    /// The name of a group for a line: its name, or `Ungrouped` for none.
    fn group_name(&self, id: Option<&str>) -> String {
        id.and_then(|id| self.groups.iter().find(|g| g.id == id))
            .map_or_else(|| "Ungrouped".to_owned(), |g| g.name.clone())
    }

    /// Takes one change back: the part of the profile `undo` names is put back to what `current` holds. The other
    /// lines are left alone. A name that is not in both snapshots is left alone too.
    pub fn undo(&mut self, current: &Snapshot, undo: &Undo) {
        match undo {
            Undo::Enabled(name) => {
                if let (Some(before), Some(now)) = (
                    current.mods.iter().find(|m| &m.name == name),
                    self.mods.iter_mut().find(|m| &m.name == name),
                ) {
                    now.enabled = before.enabled;
                }
            }
            Undo::Installed(name) => {
                self.mods.retain(|m| &m.name != name);
                self.membership.retain(|(m, _)| m != name);
            }
            Undo::Removed(name) => {
                if let Some(before) = current.mods.iter().find(|m| &m.name == name)
                    && !self.mods.iter().any(|m| &m.name == name)
                {
                    let at = self
                        .mods
                        .iter()
                        .position(|m| {
                            index_of(&current.mods, &m.name, |x| &x.name)
                                > index_of(&current.mods, name, |x| &x.name)
                        })
                        .unwrap_or(self.mods.len());
                    self.mods.insert(at, before.clone());
                }
                self.set_membership(current, name);
            }
            Undo::Membership(name) => self.set_membership(current, name),
            Undo::Group(id) => self.restore_group(current, id),
            Undo::GroupOrder => self
                .groups
                .sort_by_key(|g| index_of(&current.groups, &g.id, |x| &x.id)),
            Undo::Order => self
                .mods
                .sort_by_key(|m| index_of(&current.mods, &m.name, |x| &x.name)),
            Undo::Plugin(name) => {
                if let (Some((_, on)), Some((_, now))) = (
                    current.plugins.iter().find(|(n, _)| n == name),
                    self.plugins.iter_mut().find(|(n, _)| n == name),
                ) {
                    *now = *on;
                }
            }
            Undo::PluginOrder => self
                .plugins
                .sort_by_key(|(n, _)| index_of(&current.plugins, n, |x| &x.0)),
            Undo::Lod(name) => {
                if let (Some((_, value)), Some((_, now))) = (
                    current.lod.iter().find(|(n, _)| n == name),
                    self.lod.iter_mut().find(|(n, _)| n == name),
                ) {
                    now.clone_from(value);
                }
            }
            Undo::Tale => self.tale = current.tale,
        }
    }

    /// Puts one group back to `current`: renamed back, re-added at its place, or taken out again when it was added.
    fn restore_group(&mut self, current: &Snapshot, id: &str) {
        let Some(before) = current.groups.iter().find(|g| g.id == id) else {
            self.groups.retain(|g| g.id != id);
            self.membership.retain(|(_, g)| g.as_str() != id);
            return;
        };
        if let Some(now) = self.groups.iter_mut().find(|g| g.id == id) {
            now.name.clone_from(&before.name);
            return;
        }
        let at = self
            .groups
            .iter()
            .position(|g| {
                index_of(&current.groups, &g.id, |x| &x.id)
                    > index_of(&current.groups, id, |x| &x.id)
            })
            .unwrap_or(self.groups.len());
        self.groups.insert(at, before.clone());
    }

    /// Puts a mod's group back to what `current` holds.
    fn set_membership(&mut self, current: &Snapshot, name: &str) {
        self.membership.retain(|(m, _)| m != name);
        if let Some(group) = current.group_of(name) {
            self.membership.push((name.to_owned(), group.to_owned()));
        }
    }

    /// Puts the whole profile back to `current`: what Discard all does. Every line of [`between`] is gone after it.
    pub fn restore(&mut self, current: &Snapshot) {
        self.clone_from(current);
    }
}

/// The place of `key` in `list` (by `name`), or the end when it is not there: sorts follow the version's order.
fn index_of<T>(list: &[T], key: &str, name: impl Fn(&T) -> &String) -> usize {
    list.iter()
        .position(|x| name(x) == key)
        .unwrap_or(usize::MAX)
}

/// The items that moved in an order: each as its name, its 1-based place in the version and its 1-based place in
/// the live order. Items that keep their relative order (the longest run of the shared ones) do not count, so moving
/// one item is one line. Items that are only in one of the two are not compared here.
fn moved(current: &[String], live: &[String]) -> Vec<(String, usize, usize)> {
    let place = |list: &[String], name: &str| list.iter().position(|n| n == name);
    let in_version: Vec<&str> = current
        .iter()
        .map(String::as_str)
        .filter(|n| place(live, n).is_some())
        .collect();
    let in_live: Vec<&str> = live
        .iter()
        .map(String::as_str)
        .filter(|n| place(current, n).is_some())
        .collect();
    // Along the version's order, the live rank of each shared item: the longest increasing run stays in place.
    let ranks: Vec<usize> = in_version
        .iter()
        .map(|n| in_live.iter().position(|x| x == n).unwrap_or(usize::MAX))
        .collect();
    let kept = longest_increasing(&ranks);
    in_version
        .iter()
        .enumerate()
        .filter(|(i, _)| !kept.contains(i))
        .filter_map(|(_, name)| {
            let from = place(current, name)? + 1;
            let to = place(live, name)? + 1;
            Some(((*name).to_owned(), from, to))
        })
        .collect()
}

/// The indices of one longest strictly increasing run of `values`.
fn longest_increasing(values: &[usize]) -> Vec<usize> {
    let n = values.len();
    let mut len = vec![1_usize; n];
    let mut prev = vec![usize::MAX; n];
    for i in 0..n {
        for j in 0..i {
            if values[j] < values[i] && len[j] + 1 > len[i] {
                len[i] = len[j] + 1;
                prev[i] = j;
            }
        }
    }
    let Some(mut at) = (0..n).max_by_key(|&i| (len[i], std::cmp::Reverse(i))) else {
        return Vec::new();
    };
    let mut run = vec![at];
    while prev[at] != usize::MAX {
        at = prev[at];
        run.push(at);
    }
    run
}

fn word(on: bool) -> &'static str {
    if on { "enabled" } else { "disabled" }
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

    fn snap(mods: &[(&str, bool)]) -> Snapshot {
        Snapshot {
            mods: mods.iter().map(|(n, e)| row(n, *e)).collect(),
            groups: vec![Group {
                id: "ug".to_owned(),
                name: "Ungrouped".to_owned(),
            }],
            membership: Vec::new(),
            plugins: vec![("A.esp".to_owned(), true), ("B.esp".to_owned(), true)],
            tale: false,
            lod: vec![("Quality".to_owned(), "Balanced".to_owned())],
        }
    }

    fn kinds(c: &Changes) -> Vec<Kind> {
        c.sections().iter().map(|s| s.kind).collect()
    }

    #[test]
    fn nothing_changed_is_empty() {
        let a = snap(&[("A", true), ("B", false)]);
        let c = between(&a, &a.clone());
        assert!(c.is_empty());
        assert_eq!(c.len(), 0);
    }

    #[test]
    fn a_switched_mod_is_enabled_or_disabled_with_its_undo() {
        let before = snap(&[("A", false)]);
        let now = snap(&[("A", true)]);
        let c = between(&before, &now);
        assert_eq!(kinds(&c), vec![Kind::Enabled]);
        assert_eq!(
            c.sections()[0].lines,
            vec![Line {
                name: "A".to_owned(),
                from: Some("disabled".to_owned()),
                to: "enabled".to_owned(),
                undo: Some(Undo::Enabled("A".to_owned())),
            }]
        );
    }

    #[test]
    fn installed_and_removed_mods_are_named_and_undoable() {
        let before = snap(&[("A", true), ("Gone", true)]);
        let now = snap(&[("A", true), ("New", true)]);
        let c = between(&before, &now);
        assert_eq!(kinds(&c), vec![Kind::Installed, Kind::Removed]);
        assert_eq!(c.sections()[0].lines[0].to, "installed");
        assert_eq!(c.sections()[1].lines[0].to, "removed");
        assert_eq!(
            c.sections()[0].lines[0].undo,
            Some(Undo::Installed("New".to_owned()))
        );
        assert_eq!(
            c.sections()[1].lines[0].undo,
            Some(Undo::Removed("Gone".to_owned()))
        );
    }

    #[test]
    fn a_moved_mod_is_one_load_order_line_with_its_places() {
        let before = snap(&[("A", true), ("B", true), ("C", true)]);
        let now = snap(&[("B", true), ("C", true), ("A", true)]);
        let c = between(&before, &now);
        assert_eq!(kinds(&c), vec![Kind::Order]);
        assert_eq!(c.sections()[0].lines[0].name, "A");
        assert_eq!(c.sections()[0].lines[0].from.as_deref(), Some("#1"));
        assert_eq!(c.sections()[0].lines[0].to, "#3");
    }

    #[test]
    fn groups_membership_and_plugins_have_their_sections() {
        let before = snap(&[("A", true)]);
        let mut now = before.clone();
        now.groups.push(Group {
            id: "tg".to_owned(),
            name: "Test".to_owned(),
        });
        now.membership.push(("A".to_owned(), "tg".to_owned()));
        now.plugins[1].1 = false;
        let c = between(&before, &now);
        assert_eq!(kinds(&c), vec![Kind::Groups, Kind::Plugins]);
        let groups = &c.sections()[0].lines;
        assert_eq!(groups[0].name, "A");
        assert_eq!(groups[0].from.as_deref(), Some("Ungrouped"));
        assert_eq!(groups[0].to, "Test");
        assert_eq!(groups[1].name, "Test group");
        assert_eq!(groups[1].to, "added");
        assert_eq!(c.sections()[1].lines[0].name, "B.esp");
    }

    #[test]
    fn a_renamed_or_deleted_group_is_a_line() {
        let before = snap(&[]);
        let mut now = before.clone();
        now.groups[0].name = "Plain".to_owned();
        let c = between(&before, &now);
        assert_eq!(c.sections()[0].lines[0].to, "renamed Ungrouped → Plain");
        let mut gone = before.clone();
        gone.groups.clear();
        let c = between(&before, &gone);
        assert_eq!(c.sections()[0].lines[0].to, "deleted");
    }

    #[test]
    fn a_lod_setting_and_tale_of_two_wastelands_have_their_sections() {
        let before = snap(&[]);
        let mut now = snap(&[]);
        now.lod = vec![("Quality".to_owned(), "High".to_owned())];
        now.tale = true;
        let c = between(&before, &now);
        assert_eq!(kinds(&c), vec![Kind::Lod, Kind::Tale]);
        assert_eq!(c.sections()[0].lines[0].from.as_deref(), Some("Balanced"));
        assert_eq!(c.sections()[0].lines[0].to, "High");
        assert_eq!(c.sections()[1].lines[0].name, "Tale of Two Wastelands");
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn sections_follow_the_dialog_order() {
        let before = snap(&[("A", false), ("B", true)]);
        let mut now = snap(&[("B", true), ("A", true), ("New", true)]);
        now.tale = true;
        now.lod = vec![("Quality".to_owned(), "Far".to_owned())];
        let c = between(&before, &now);
        assert_eq!(
            kinds(&c),
            vec![
                Kind::Installed,
                Kind::Enabled,
                Kind::Order,
                Kind::Lod,
                Kind::Tale
            ]
        );
    }

    #[test]
    fn each_kind_of_change_is_undone_on_its_own() {
        let before = snap(&[("A", false), ("B", true), ("C", true)]);
        let mut now = snap(&[("C", true), ("A", true), ("New", true), ("B", true)]);
        now.groups.push(Group {
            id: "tg".to_owned(),
            name: "Test".to_owned(),
        });
        now.membership.push(("C".to_owned(), "tg".to_owned()));
        now.plugins.swap(0, 1);
        now.plugins[0].1 = false;
        now.tale = true;
        now.lod = vec![("Quality".to_owned(), "High".to_owned())];
        let c = between(&before, &now);
        let undos: Vec<Undo> = c
            .sections()
            .iter()
            .flat_map(|s| s.lines.iter().filter_map(|l| l.undo.clone()))
            .collect();
        assert!(undos.contains(&Undo::Installed("New".to_owned())));
        assert!(undos.contains(&Undo::Enabled("A".to_owned())));
        assert!(undos.contains(&Undo::Order));
        assert!(undos.contains(&Undo::Membership("C".to_owned())));
        assert!(undos.contains(&Undo::Group("tg".to_owned())));
        assert!(undos.contains(&Undo::PluginOrder));
        assert!(undos.contains(&Undo::Plugin("B.esp".to_owned())));
        assert!(undos.contains(&Undo::Tale));
        assert!(undos.contains(&Undo::Lod("Quality".to_owned())));

        for undo in &undos {
            let mut live = now.clone();
            live.undo(&before, undo);
            let rest = between(&before, &live);
            let left: usize = rest.sections().iter().map(|s| s.lines.len()).sum();
            assert!(
                left < c.len(),
                "undo {undo:?} takes its line back: {left} left of {}",
                c.len()
            );
            assert!(
                !rest
                    .sections()
                    .iter()
                    .flat_map(|s| s.lines.iter())
                    .any(|l| l.undo.as_ref() == Some(undo)),
                "undo {undo:?} is gone from the list"
            );
        }
    }

    #[test]
    fn undoing_a_removed_mod_puts_it_back_with_its_group() {
        let mut before = snap(&[("A", true), ("Gone", false)]);
        before.membership.push(("Gone".to_owned(), "ug".to_owned()));
        let mut now = snap(&[("A", true)]);
        now.undo(&before, &Undo::Removed("Gone".to_owned()));
        assert_eq!(now.mods, before.mods);
        assert_eq!(now.membership, before.membership);
    }

    #[test]
    fn restore_puts_the_whole_profile_back() {
        let before = snap(&[("A", false), ("B", true)]);
        let mut now = snap(&[("B", false), ("New", true)]);
        now.groups.clear();
        now.plugins.reverse();
        now.tale = true;
        now.lod = vec![("Quality".to_owned(), "High".to_owned())];
        let mut live = now.clone();
        live.restore(&before);
        assert!(between(&before, &live).is_empty());
        assert_eq!(live, before);
    }

    #[test]
    fn undo_of_a_name_the_version_lacks_is_a_no_op() {
        let before = snap(&[]);
        let mut now = snap(&[("New", true)]);
        now.undo(&before, &Undo::Enabled("New".to_owned()));
        now.undo(&before, &Undo::Lod("Nope".to_owned()));
        now.undo(&before, &Undo::Plugin("Nope.esp".to_owned()));
        assert!(now.mods[0].enabled);
        assert_eq!(now.lod, before.lod);
    }

    #[test]
    fn the_longest_run_stays_and_only_the_rest_moves() {
        assert_eq!(longest_increasing(&[]), Vec::<usize>::new());
        assert_eq!(longest_increasing(&[0, 1, 2]), vec![2, 1, 0]);
        assert_eq!(longest_increasing(&[2, 0, 1]), vec![2, 1]);
    }

    #[test]
    fn a_new_mod_that_is_off_is_no_change_until_it_is_enabled() {
        let before = snap(&[("A", true)]);
        let off = snap(&[("A", true), ("New", false)]);
        assert!(between(&before, &off).is_empty());
        let on = snap(&[("A", true), ("New", true)]);
        assert_eq!(kinds(&between(&before, &on)), vec![Kind::Installed]);
    }

    #[test]
    fn a_new_mod_at_the_top_moves_no_other_mod() {
        let before = snap(&[("A", true), ("B", true)]);
        let now = snap(&[("New", false), ("A", true), ("B", true)]);
        assert!(between(&before, &now).is_empty());
    }

    #[test]
    fn deleting_an_enabled_mod_is_a_change_and_a_disabled_one_is_not() {
        let before = snap(&[("A", true), ("Off", false)]);
        let gone_off = snap(&[("A", true)]);
        assert!(between(&before, &gone_off).is_empty());
        let before = snap(&[("A", true), ("On", true)]);
        let c = between(&before, &gone_off);
        assert_eq!(kinds(&c), vec![Kind::Removed]);
        assert_eq!(c.len(), 1);
    }
}
