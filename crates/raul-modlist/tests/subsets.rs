// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The lists that are subsets of Beautiful (`lists/essentials.toml`, `lists/beautiful-lite.toml`,
//! `lists/vanilla-plus.toml`). They copy Beautiful's entries, so a fix to Beautiful that is not carried over to
//! them must fail here, naming the Mod. Which Mods are in them is the lists' own business; what each entry says is
//! Beautiful's.

use raul_modlist::{ModEntry, ModList, Source, bundled};
use raul_testkit as _;

const SUBSETS: &[&str] = &["essentials", "beautiful-lite", "vanilla-plus"];

fn carried(id: &str) -> ModList {
    bundled(id)
        .unwrap_or_else(|| panic!("raul carries {id}"))
        .unwrap_or_else(|e| panic!("{id} passes the rules: {e}"))
}

fn field_differences(a: &ModEntry, b: &ModEntry) -> Vec<&'static str> {
    let mut out = Vec::new();
    macro_rules! cmp {
        ($($f:ident),*) => { $(if a.$f != b.$f { out.push(stringify!($f)); })* };
    }
    cmp!(
        name, group, enabled, why_off, version, plugins, hide, source, how, note, fomod
    );
    out
}

#[test]
fn the_three_subsets_are_carried_under_their_own_ids_and_say_what_they_are() {
    for id in SUBSETS {
        let list = carried(id);
        assert_eq!(&list.id, id);
        assert!(!list.name.is_empty(), "{id} has no name");
        assert!(
            list.description.as_deref().is_some_and(|d| d.len() > 20),
            "{id} has no description"
        );
        assert!(!list.mods.is_empty(), "{id} holds no Mods");
    }
}

#[test]
fn every_subset_has_the_same_game_target_and_requirements_as_beautiful() {
    let full = carried("beautiful");
    for id in SUBSETS {
        let list = carried(id);
        assert_eq!(list.game, full.game, "{id}: game");
        assert_eq!(list.target, full.target, "{id}: target");
        assert_eq!(list.plugins, full.plugins, "{id}: plugin order");
        assert_eq!(list.requires, full.requires, "{id}: requires");
    }
}

#[test]
fn every_mod_of_a_subset_equals_beautifuls_entry_with_the_same_id_field_for_field() {
    let full = carried("beautiful");
    for id in SUBSETS {
        for m in &carried(id).mods {
            let theirs = full
                .mods
                .iter()
                .find(|b| b.id == m.id)
                .unwrap_or_else(|| panic!("{id}: `{}` is not in Beautiful", m.id));
            let differs = field_differences(m, theirs);
            assert!(
                differs.is_empty(),
                "{id}: `{}` differs from Beautiful's entry in {}; carry the fix over",
                m.id,
                differs.join(", ")
            );
        }
    }
}

#[test]
fn every_group_of_a_subset_exists_in_beautiful_with_the_same_title_and_every_mod_group_is_declared()
{
    let full = carried("beautiful");
    for id in SUBSETS {
        let list = carried(id);
        for g in &list.groups {
            let theirs = full
                .groups
                .iter()
                .find(|b| b.id == g.id)
                .unwrap_or_else(|| panic!("{id}: group `{}` is not in Beautiful", g.id));
            assert_eq!(g.title, theirs.title, "{id}: group `{}`", g.id);
        }
        for m in &list.mods {
            if let Some(g) = &m.group {
                assert!(
                    list.groups.iter().any(|x| &x.id == g),
                    "{id}: `{}` is in group `{g}`, which the list does not declare",
                    m.id
                );
            }
        }
    }
}

#[test]
fn a_subset_keeps_beautifuls_relative_order_of_the_mods_it_holds() {
    let full = carried("beautiful");
    let at = |id: &str| full.mods.iter().position(|m| m.id == id).unwrap();
    for id in SUBSETS {
        let positions: Vec<usize> = carried(id).mods.iter().map(|m| at(&m.id)).collect();
        assert!(
            positions.windows(2).all(|w| w[0] < w[1]),
            "{id}: the Mods are not in Beautiful's order, so a later Mod would win other conflicts"
        );
    }
}

#[test]
fn every_subset_starts_with_tale_of_two_wastelands_built_by_the_tool_from_the_players_own_files() {
    for id in SUBSETS {
        let list = carried(id);
        let first = &list.mods[0];
        assert_eq!(first.id, "tale-of-two-wastelands", "{id}");
        assert!(matches!(first.source, Source::Tool { .. }), "{id}");
        assert!(
            list.requires.iter().any(|r| r == "fo3"),
            "{id}: needs Fallout 3"
        );
    }
}

#[test]
fn a_mod_that_a_subset_mod_says_it_requires_is_in_the_subset_when_beautiful_has_it() {
    // The format records no Mod-to-Mod requirement; the only place one is written is the free text of `how` and
    // `note` ("Requires xNVSE, JIP LN NVSE and MCM."). That text is read here, each named Mod is looked up by name
    // in Beautiful, and at least one of the matches must be in the subset.
    let full = carried("beautiful");
    let mut checked = 0;
    for id in SUBSETS {
        let list = carried(id);
        for m in &list.mods {
            for text in [m.how.as_deref(), m.note.as_deref()].into_iter().flatten() {
                for token in required_names(text) {
                    let matches: Vec<&ModEntry> = full
                        .mods
                        .iter()
                        .filter(|b| b.name.to_lowercase().contains(&token))
                        .collect();
                    if matches.is_empty() {
                        continue;
                    }
                    checked += 1;
                    assert!(
                        matches
                            .iter()
                            .any(|b| list.mods.iter().any(|x| x.id == b.id)),
                        "{id}: `{}` requires `{token}`, which Beautiful has ({}) and {id} does not",
                        m.id,
                        matches
                            .iter()
                            .map(|b| b.id.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                }
            }
        }
    }
    assert!(checked > 0, "the check found no requirement to look at");
}

/// The lower-case Mod names after "Requires" in a remark, without version numbers.
fn required_names(text: &str) -> Vec<String> {
    let Some(at) = text.find("Requires ") else {
        return Vec::new();
    };
    let rest = &text[at + "Requires ".len()..];
    let rest = rest.split(". ").next().unwrap_or(rest);
    let rest = rest.split(" (").next().unwrap_or(rest);
    rest.replace(" and ", ", ")
        .split(", ")
        .map(|t| {
            let t = t.trim().trim_end_matches('.');
            let t = t.rsplit_once(' ').map_or(t, |(head, tail)| {
                if tail
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == '.' || c == '+')
                {
                    head
                } else {
                    t
                }
            });
            t.to_lowercase()
        })
        .filter(|t| t.len() >= 3)
        .collect()
}
