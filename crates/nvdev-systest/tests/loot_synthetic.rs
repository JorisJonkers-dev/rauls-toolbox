// SPDX-License-Identifier: GPL-3.0-only
//! The load-order sorter on synthetic plugin sets with a masterlist.
//!
//! Joins: `nvdev-synth` (plugin files and masterlists), `loot-api` (the sort) and `loot-core` (its rules). What no
//! lower level could show: that the files a set writes, read from a `Data` folder as a manager hands them over,
//! sort into an order that honours masters, flags and rules, that conflicts are reported with their documented
//! error, that the result does not depend on the order the plugins were given in, and how long a set of hundreds
//! to thousands of plugins takes.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use loot_api::api::{Masterlist, PluginSlot, SortError, SortOptions, SortOutput, sort};
use nvdata_testkit::TempDir;
use nvdev_synth::loot::{Entry, Set, Shape, set, write};

fn run(set: &Set) -> (Result<SortOutput, SortError>, Duration) {
    let dir = TempDir::new("loot-synth");
    let data = dir.path().join("Data");
    write(set, &data).unwrap();
    let slots: Vec<PluginSlot> = set
        .plugins
        .iter()
        .map(|p: &Entry| PluginSlot::new(p.name.clone(), p.active))
        .collect();
    let masterlist = Masterlist::parse(&set.masterlist).expect("the masterlist parses");
    let start = Instant::now();
    let result = sort(&slots, &masterlist, &data, &SortOptions::default());
    (result, start.elapsed())
}

fn positions(out: &SortOutput) -> BTreeMap<&str, usize> {
    out.order
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), i))
        .collect()
}

fn assert_valid(set: &Set, out: &SortOutput) {
    let pos = positions(out);
    assert_eq!(out.order.len(), set.plugins.len(), "every plugin once");
    for p in &set.plugins {
        for m in &p.masters {
            assert!(
                pos[m.as_str()] < pos[p.name.as_str()],
                "{m} before {}",
                p.name
            );
        }
    }
    let last_master = set
        .plugins
        .iter()
        .filter(|p| p.master_flag)
        .map(|p| pos[p.name.as_str()])
        .max();
    let first_plain = set
        .plugins
        .iter()
        .filter(|p| !p.master_flag)
        .map(|p| pos[p.name.as_str()])
        .min();
    if let (Some(m), Some(p)) = (last_master, first_plain) {
        assert!(m < p, "masters (by flag) come first");
    }
    for (before, after) in &set.rules {
        assert!(
            pos[before.as_str()] < pos[after.as_str()],
            "rule {before} before {after}"
        );
    }
}

#[test]
fn a_chain_of_masters_sorts_into_chain_order_from_the_reverse() {
    let s = set(Shape::Chain(40), 1);
    let (out, _) = run(&s);
    let out = out.unwrap();
    assert_valid(&s, &out);
    assert_eq!(out.order[0], "SynthLink0000.esp");
}

#[test]
fn after_rules_and_groups_are_honoured() {
    for shape in [Shape::AfterRules, Shape::Groups] {
        let s = set(shape, 1);
        let out = run(&s).0.unwrap();
        assert_valid(&s, &out);
        assert!(out.dropped_group_rules.is_empty(), "{shape:?}");
    }
}

#[test]
fn rules_that_want_each_other_first_are_reported_as_a_conflict() {
    let s = set(Shape::RuleCycle, 1);
    match run(&s).0 {
        Err(SortError::Conflict { first, second }) => {
            assert!(first.starts_with("SynthLeft") || first.starts_with("SynthRight"));
            assert_ne!(first, second);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn masters_that_name_each_other_are_reported_as_a_conflict() {
    let s = set(Shape::MasterCycle, 1);
    match run(&s).0 {
        Err(SortError::Conflict { .. }) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_master_that_is_not_installed_is_a_finding_and_the_rest_still_sorts() {
    let s = set(Shape::MissingMaster, 1);
    let out = run(&s).0.unwrap();
    assert_eq!(out.order, ["SynthBase.esm", "SynthNeedy.esp"]);
    let needy = out
        .plugins
        .iter()
        .find(|p| p.name == "SynthNeedy.esp")
        .unwrap();
    assert!(!needy.missing_masters.is_empty(), "{needy:?}");
}

#[test]
fn the_result_is_the_same_across_runs_and_a_sorted_order_sorts_to_itself() {
    // Plugins no rule orders keep their given relative order, so another input order may give another valid order;
    // what is promised is repeatability, and that sorting a sorted order changes nothing.
    let a = set(Shape::Bulk(300), 3);
    let first = run(&a).0.unwrap();
    assert_eq!(run(&a).0.unwrap().order, first.order, "stable across runs");
    let mut sorted = a.clone();
    sorted.plugins = first
        .order
        .iter()
        .map(|n| a.plugins.iter().find(|p| &p.name == n).unwrap().clone())
        .collect();
    let again = run(&sorted).0.unwrap();
    assert_valid(&sorted, &again);
    assert_eq!(again.order, first.order);
}

fn bulk(n: usize, bound: Duration) {
    let s = set(Shape::Bulk(n), 9);
    let (out, took) = run(&s);
    let out = out.unwrap();
    assert_valid(&s, &out);
    eprintln!("sorted {n} synthetic plugins in {took:?}");
    assert!(took < bound, "{n} plugins took {took:?}");
}

#[test]
fn three_hundred_plugins_sort_within_a_generous_bound() {
    bulk(300, Duration::from_secs(20));
}

#[test]
fn a_thousand_plugins_sort_within_a_generous_bound() {
    bulk(1000, Duration::from_secs(60));
}

/// Found by this synthetic world and fixed: a fixed limit of 1024 plugins refused a set of 5000 (ADR 0049). It sorts,
/// and the order is valid.
#[test]
fn five_thousand_plugins_sort_within_a_generous_bound() {
    bulk(5000, Duration::from_secs(300));
}

#[test]
fn twenty_thousand_plugins_sort_within_a_generous_bound() {
    if nvdev_synth::large_enabled("twenty_thousand_plugins_sort_within_a_generous_bound") {
        bulk(20_000, Duration::from_mins(30));
    }
}

#[test]
fn a_caller_that_does_not_trust_its_list_can_still_set_a_lower_limit() {
    let s = set(Shape::Bulk(300), 9);
    let dir = TempDir::new("loot-synth-limit");
    let data = dir.path().join("Data");
    write(&s, &data).unwrap();
    let slots: Vec<PluginSlot> = s
        .plugins
        .iter()
        .map(|p: &Entry| PluginSlot::new(p.name.clone(), p.active))
        .collect();
    let masterlist = Masterlist::parse(&s.masterlist).expect("the masterlist parses");
    let options = SortOptions::default().with_max_plugins(100);
    let out = sort(&slots, &masterlist, &data, &options);
    assert!(matches!(out, Err(SortError::TooManyPlugins(_))), "{out:?}");
}
