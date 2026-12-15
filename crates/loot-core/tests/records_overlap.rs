// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! The record ids of synthetic plugins and the overlap between them: the reader is `nvdata_esm::loot_records`
//! (`nvdata_esm::loot_records`), the overlap is `loot_core::overlap`. These tests moved out of the reader's unit tests
//! because they need a type of this crate.

use loot_core::overlap::KeySets;
use nvdata_esm::loot_records::{
    NameIds, PluginRecords, RecordsError, read_records_from, synthetic_records,
};
use std::io::Cursor;

fn read(
    bytes: Vec<u8>,
    own: &str,
    masters: &[&str],
    names: &mut NameIds,
    budget: &mut usize,
) -> Result<PluginRecords, RecordsError> {
    let length = bytes.len() as u64;
    let masters: Vec<String> = masters.iter().map(ToString::to_string).collect();
    read_records_from(Cursor::new(bytes), length, own, &masters, names, budget)
}

#[test]
fn the_same_record_has_the_same_key_in_the_plugin_that_adds_it_and_the_one_that_overrides_it() {
    let adds = synthetic_records(1, &[], &[(*b"NPC_", &[(0x0000_0800, 0), (0x0000_0801, 0)])]);
    let overrides = synthetic_records(0, &["BASE.ESM"], &[(*b"NPC_", &[(0x0000_0800, 0)])]);
    let mut names = NameIds::default();
    let mut budget = 100;
    let base = read(adds, "base.esm", &[], &mut names, &mut budget).expect("reads");
    let patch = read(
        overrides,
        "Patch.esp",
        &["BASE.ESM"],
        &mut names,
        &mut budget,
    )
    .expect("reads");
    assert_eq!(budget, 100 - 3);
    assert_eq!((base.overridden, patch.overridden), (0, 1));
    let overlaps = KeySets::new(vec![base.keys, patch.keys, Vec::new()]);
    assert!(overlaps.share(0, 1) && overlaps.share(1, 0));
    assert!(!overlaps.share(0, 2) && !overlaps.share(2, 1));
    assert!(!overlaps.share(0, 9), "an unknown plugin overlaps nothing");
    assert!(overlaps.work() > 0);
}

#[test]
fn plugins_that_add_records_with_the_same_object_do_not_overlap() {
    let one = synthetic_records(0, &[], &[(*b"NPC_", &[(0x0000_0800, 0)])]);
    let two = synthetic_records(0, &[], &[(*b"NPC_", &[(0x0000_0800, 0)])]);
    let mut names = NameIds::default();
    let mut budget = 100;
    let a = read(one, "a.esp", &[], &mut names, &mut budget).expect("reads");
    let b = read(two, "b.esp", &[], &mut names, &mut budget).expect("reads");
    assert!(!KeySets::new(vec![a.keys, b.keys]).share(0, 1));
}

#[test]
fn overlap_is_found_by_search_when_one_plugin_is_much_smaller_and_by_merging_otherwise() {
    let large: Vec<u64> = (0..1000).map(|object| object << 32).collect();
    let overlaps = KeySets::new(vec![
        large.clone(),
        vec![500 << 32],
        vec![5000 << 32],
        (0..1000).map(|object| (object << 32) | 1).collect(),
        vec![999 << 32, 2000 << 32],
        large,
    ]);
    assert!(overlaps.share(0, 1));
    assert!(
        !overlaps.share(0, 2),
        "past the end of the other plugin's range"
    );
    assert!(!overlaps.share(0, 3), "same objects, different owners");
    assert!(overlaps.share(0, 4));
    assert!(overlaps.share(0, 5), "merged: equal sizes");
    assert!(!overlaps.share(5, 3));
    assert!(!KeySets::new(vec![vec![1, 2, 3], vec![5 << 32]]).share(0, 1));
    assert!(!KeySets::default().share(0, 0));
    // A gap in the middle that a range check does not catch.
    let gap = KeySets::new(vec![
        vec![1 << 32, 9 << 32],
        vec![2 << 32, 3 << 32, 4 << 32],
    ]);
    assert!(!gap.share(0, 1));
}
