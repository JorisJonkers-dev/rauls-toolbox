// SPDX-License-Identifier: GPL-3.0-only
//! The four lists of the first Raul stay whole. `first-raul.tsv` has one line for each group and each Mod of them, in
//! their order, with a digest of all that the list says about it. It was made from the lists as the first Raul has them
//! (`lists/` of rauls-trusty-toolbox at 12564708), when they were still written out four times.
//!
//! Who changes a list on purpose changes its lines in that file too, so the change of an entry is always in the diff.

use nvbase_digest::Sha256;
use raul_modlist::bundled;
use raul_testkit::{covers, ids};
use serde::Serialize;

/// The digests of the entries.
const KEPT: &str = include_str!("first-raul.tsv");

/// Each list with how many groups and Mods it has.
const COUNTS: [(&str, usize, usize); 4] = [
    ("essentials", 3, 48),
    ("vanilla-plus", 7, 98),
    ("beautiful-lite", 7, 76),
    ("beautiful", 39, 332),
];

/// The first half of the digest of all that is said of one entry, whatever the order in which it is written.
fn digest(entry: &impl Serialize) -> String {
    let said = serde_json::to_value(entry).unwrap().to_string();
    Sha256::of(said.as_bytes()).to_hex()[..16].to_owned()
}

/// The lines of the list `id`, as Raul carries it now.
fn now(id: &str) -> Vec<String> {
    let list = bundled(id).unwrap().unwrap();
    let groups = list
        .groups
        .iter()
        .map(|group| format!("{id}\tgroup\t{}\t{}", group.id, digest(group)));
    let mods = list
        .mods
        .iter()
        .map(|entry| format!("{id}\tmod\t{}\t{}", entry.id, digest(entry)));
    groups.chain(mods).collect()
}

#[test]
fn no_list_of_the_first_raul_has_lost_a_group_or_a_mod() {
    covers(&[ids::mods::modlist::FIRST_RAUL_KEPT]);
    for (id, groups, mods) in COUNTS {
        let list = bundled(id).unwrap().unwrap();
        assert_eq!((list.groups.len(), list.mods.len()), (groups, mods), "{id}");
    }
}

#[test]
fn every_entry_says_what_it_said_in_the_first_raul_and_stands_where_it_stood() {
    covers(&[ids::mods::modlist::FIRST_RAUL_KEPT]);
    for (id, ..) in COUNTS {
        let kept = KEPT.lines().filter(|line| !line.starts_with('#'));
        let kept: Vec<&str> = kept
            .filter(|line| line.split('\t').next() == Some(id))
            .collect();
        let now = now(id);
        for (at, (was, is)) in kept.iter().zip(&now).enumerate() {
            assert_eq!(was, is, "{id}, line {}", at + 1);
        }
        assert_eq!(kept.len(), now.len(), "{id}");
    }
}
