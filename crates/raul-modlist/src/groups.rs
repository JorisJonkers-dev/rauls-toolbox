// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The groups of a list on the Installed mods page (#1035). A group there is a separator of the Profile's
//! `modlist.txt`; a list's own groups become separators with the same titles, in the list's order, and the list's
//! Mods go into them. Nothing here reads a disk: the caller says what `modlist.txt` holds now and which Mods may be
//! moved, and does the steps.
//!
//! The rules: one separator for each list group that has a Mod to place (an existing one with that title is used,
//! so a run never makes a second); a Mod that may be moved goes into the group of the list, last in it; a Mod that
//! may not be moved (the person put it in a group by hand) stays; groups the list does not name are never touched;
//! nothing is ever removed, so switching the list off keeps its groups.

use crate::model::ModList;

/// The suffix of a separator's entry name in `modlist.txt`.
pub const SEPARATOR_SUFFIX: &str = "_separator";

/// One entry of `modlist.txt`, in file order (highest priority first).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The entry's name; a separator's carries [`SEPARATOR_SUFFIX`].
    pub name: String,
    /// Whether it is a separator.
    pub separator: bool,
    /// The label of the group it is in (the next separator below it); `None` below the last separator.
    pub group: Option<String>,
}

/// One change to make, in this order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Make the separator `label`, right under the separator named `after`, or first in the list without one.
    AddSeparator {
        /// The label.
        label: String,
        /// The entry name of the separator it goes under.
        after: Option<String>,
    },
    /// Move the Mod `name` to just above the separator named `separator`, so last in its group.
    Move {
        /// The Mod.
        name: String,
        /// The entry name of the separator.
        separator: String,
    },
}

/// The label of a separator's entry name.
fn label_of(name: &str) -> &str {
    name.strip_suffix(SEPARATOR_SUFFIX).unwrap_or(name)
}

/// The steps that put the Mods of `list` that are in `entries` and in `movable` into the list's groups.
///
/// `movable` names the Mods that may be moved (compared without regard to case): the ones a run has just
/// installed, or the ones in no group. A Mod already in its group is not moved, and a list Mod without a group is
/// left where it is.
#[must_use]
pub fn plan_groups(list: &ModList, entries: &[Entry], movable: &[String]) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut previous: Option<String> = None;
    // Two headings of a list can have one title: then they share the separator that the first one makes.
    let mut made: Vec<String> = Vec::new();
    for group in &list.groups {
        // The Mods of the group that may move, highest priority first: the list has the lowest first.
        let wanted: Vec<&str> = list
            .mods
            .iter()
            .rev()
            .filter(|m| m.group.as_deref() == Some(group.id.as_str()))
            .filter_map(|m| {
                let entry = entries
                    .iter()
                    .find(|e| !e.separator && e.name.eq_ignore_ascii_case(&m.name))?;
                let may = movable.iter().any(|n| n.eq_ignore_ascii_case(&m.name));
                let there = entry
                    .group
                    .as_deref()
                    .is_some_and(|g| g.eq_ignore_ascii_case(&group.title));
                (may && !there).then_some(entry.name.as_str())
            })
            .collect();
        let present = entries
            .iter()
            .find(|e| e.separator && label_of(&e.name).eq_ignore_ascii_case(&group.title));
        let mut before = made.iter();
        let before = before.find(|title| title.eq_ignore_ascii_case(&group.title));
        let separator = match (present, before) {
            (Some(e), _) => e.name.clone(),
            (None, _) if wanted.is_empty() => continue,
            (None, Some(title)) => format!("{title}{SEPARATOR_SUFFIX}"),
            (None, None) => {
                steps.push(Step::AddSeparator {
                    label: group.title.clone(),
                    after: previous.clone(),
                });
                made.push(group.title.clone());
                format!("{}{SEPARATOR_SUFFIX}", group.title)
            }
        };
        for name in wanted {
            steps.push(Step::Move {
                name: name.to_owned(),
                separator: separator.clone(),
            });
        }
        previous = Some(separator);
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"
schema = "raul-modlist/1"
id = "tiny"
name = "Tiny"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[groups]]
id = "essential"
title = "Essential mods"
[[groups]]
id = "fixes"
title = "Fixes"

[[mods]]
id = "a"
name = "Alpha"
group = "essential"
source = { type = "manual" }
[[mods]]
id = "b"
name = "Beta"
group = "fixes"
source = { type = "manual" }
[[mods]]
id = "c"
name = "Gamma"
group = "essential"
source = { type = "manual" }
[[mods]]
id = "d"
name = "Loose"
source = { type = "manual" }
"#;

    fn list() -> ModList {
        ModList::parse(LIST).expect("the fixture is a list")
    }

    fn m(name: &str, group: Option<&str>) -> Entry {
        Entry {
            name: name.to_owned(),
            separator: false,
            group: group.map(str::to_owned),
        }
    }

    fn sep(label: &str, group: &str) -> Entry {
        Entry {
            name: format!("{label}{SEPARATOR_SUFFIX}"),
            separator: true,
            group: Some(group.to_owned()),
        }
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    fn mv(name: &str, separator: &str) -> Step {
        Step::Move {
            name: name.to_owned(),
            separator: separator.to_owned(),
        }
    }

    #[test]
    fn a_new_install_makes_the_groups_in_the_lists_order_and_fills_them() {
        let entries = [m("Gamma", None), m("Beta", None), m("Alpha", None)];
        let steps = plan_groups(&list(), &entries, &names(&["Alpha", "Beta", "Gamma"]));
        assert_eq!(
            steps,
            [
                Step::AddSeparator {
                    label: "Essential mods".into(),
                    after: None
                },
                mv("Gamma", "Essential mods_separator"),
                mv("Alpha", "Essential mods_separator"),
                Step::AddSeparator {
                    label: "Fixes".into(),
                    after: Some("Essential mods_separator".into())
                },
                mv("Beta", "Fixes_separator"),
            ],
            "highest priority first, so the lowest ends last in its group"
        );
    }

    #[test]
    fn two_headings_with_one_title_share_one_separator() {
        let list = ModList::parse(&LIST.replace("\"Fixes\"", "\"Essential mods\"")).unwrap();
        let entries = [m("Gamma", None), m("Beta", None), m("Alpha", None)];
        let steps = plan_groups(&list, &entries, &names(&["Alpha", "Beta", "Gamma"]));
        let label = "Essential mods_separator";
        assert_eq!(steps.len(), 4);
        assert!(matches!(&steps[0], Step::AddSeparator { label, .. } if label == "Essential mods"));
        assert_eq!(
            steps[1..],
            [mv("Gamma", label), mv("Alpha", label), mv("Beta", label)]
        );
    }

    #[test]
    fn a_mod_the_person_put_in_a_group_is_not_moved() {
        let entries = [
            m("Alpha", Some("Mine")),
            sep("Mine", "Mine"),
            m("Gamma", None),
        ];
        let steps = plan_groups(&list(), &entries, &names(&["Gamma"]));
        assert!(
            !steps
                .iter()
                .any(|s| matches!(s, Step::Move { name, .. } if name == "Alpha")),
            "{steps:?}"
        );
        assert!(steps.contains(&mv("Gamma", "Essential mods_separator")));
    }

    #[test]
    fn the_persons_own_groups_are_left_alone_and_an_existing_group_is_reused() {
        let entries = [
            m("Alpha", Some("Essential mods")),
            sep("Essential mods", "Essential mods"),
            m("Beta", Some("Mine")),
            sep("Mine", "Mine"),
            m("Gamma", None),
        ];
        let steps = plan_groups(&list(), &entries, &names(&["Gamma", "Beta"]));
        assert_eq!(
            steps,
            [
                mv("Gamma", "Essential mods_separator"),
                Step::AddSeparator {
                    label: "Fixes".into(),
                    after: Some("Essential mods_separator".into())
                },
                mv("Beta", "Fixes_separator"),
            ]
        );
        assert!(steps.iter().all(|s| !matches!(
            s,
            Step::AddSeparator { label, .. } if label == "Mine"
        )));
    }

    #[test]
    fn a_mod_already_in_its_group_and_a_run_with_nothing_to_do_make_no_step() {
        let entries = [
            m("Gamma", Some("Essential mods")),
            m("Alpha", Some("Essential mods")),
            sep("Essential mods", "Essential mods"),
        ];
        assert_eq!(
            plan_groups(&list(), &entries, &names(&["Alpha", "Gamma"])),
            []
        );
        assert_eq!(plan_groups(&list(), &[], &names(&["Alpha"])), []);
    }

    #[test]
    fn switched_off_mods_keep_their_groups_because_nothing_is_ever_removed() {
        // A disabled Mod is still an entry of the file: running again moves nothing and removes nothing.
        let entries = [
            m("Beta", Some("Fixes")),
            sep("Fixes", "Fixes"),
            m("Gamma", Some("Essential mods")),
            m("Alpha", Some("Essential mods")),
            sep("Essential mods", "Essential mods"),
        ];
        assert_eq!(
            plan_groups(&list(), &entries, &names(&["Alpha", "Beta", "Gamma"])),
            []
        );
    }

    #[test]
    fn a_mod_without_a_group_in_the_list_and_a_mod_that_is_not_installed_stay_out() {
        let entries = [m("Loose", None)];
        assert_eq!(
            plan_groups(&list(), &entries, &names(&["Loose", "Alpha"])),
            []
        );
    }
}
