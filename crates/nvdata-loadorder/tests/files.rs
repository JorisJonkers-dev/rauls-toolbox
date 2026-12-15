// SPDX-License-Identifier: GPL-3.0-only

//! The two files together, and round trips, through the public interface only.

use nvdata_loadorder::{
    LoadOrder, PluginName, PluginsStyle, Problem, parse_loadorder_txt, parse_plugins_txt,
    write_loadorder_txt, write_plugins_txt,
};
use nvdata_testkit::loadorder::LoadOrderFiles;
use proptest::prelude::*;

fn state(order: &LoadOrder) -> Vec<(String, bool)> {
    order
        .entries()
        .iter()
        .map(|entry| (entry.name.as_str().to_owned(), entry.active))
        .collect()
}

#[test]
fn order_comes_from_loadorder_txt_and_active_state_from_plugins_txt() {
    let files = LoadOrderFiles::new()
        .comment("made by a test")
        .plugin("Base.esm", true)
        .plugin("Off.esp", false)
        .plugin("On.esp", true);
    let order = parse_loadorder_txt(&files.loadorder_txt());
    let active = parse_plugins_txt(&files.plugins_txt_plain(), PluginsStyle::Plain);
    assert_eq!(order.problems, Vec::new());
    assert_eq!(active.problems, Vec::new());

    let (merged, problems) = LoadOrder::from_files(&order.order, &active.order);
    assert_eq!(problems, Vec::new());
    assert_eq!(
        state(&merged),
        [
            ("Base.esm".to_owned(), true),
            ("Off.esp".to_owned(), false),
            ("On.esp".to_owned(), true)
        ]
    );
}

#[test]
fn the_starred_file_alone_gives_the_same_list() {
    let files = LoadOrderFiles::new()
        .plugin("Base.esm", true)
        .plugin("Off.esp", false)
        .plugin("On.esp", true);
    let starred = parse_plugins_txt(&files.plugins_txt_starred(), PluginsStyle::Starred);
    let order = parse_loadorder_txt(&files.loadorder_txt());
    let active = parse_plugins_txt(&files.plugins_txt_plain(), PluginsStyle::Plain);
    let (merged, _) = LoadOrder::from_files(&order.order, &active.order);
    assert_eq!(starred.order, merged);
}

#[test]
fn an_active_plugin_without_a_place_goes_last_and_is_reported() {
    let order = parse_loadorder_txt("A.esm\nB.esp\n");
    let active = parse_plugins_txt("New.esp\nb.ESP\n", PluginsStyle::Plain);
    let (merged, problems) = LoadOrder::from_files(&order.order, &active.order);
    assert_eq!(
        problems,
        vec![Problem::ActiveButNotOrdered {
            name: "New.esp".to_owned()
        }]
    );
    assert_eq!(
        state(&merged),
        [
            ("A.esm".to_owned(), false),
            ("B.esp".to_owned(), true),
            ("New.esp".to_owned(), true)
        ]
    );
}

/// Load orders with valid names, each plugin once.
fn load_order() -> impl Strategy<Value = LoadOrder> {
    let name = "[A-Za-z0-9][A-Za-z0-9 _'()&-]{0,14}\\.(esm|esp|ESM|ESP)";
    prop::collection::vec((name, any::<bool>()), 0..12).prop_map(|entries| {
        let mut order = LoadOrder::new();
        for (text, active) in entries {
            order.push(PluginName::new(&text).unwrap(), active);
        }
        order
    })
}

proptest! {
    #[test]
    fn the_starred_file_round_trips(order in load_order()) {
        let text = write_plugins_txt(&order, PluginsStyle::Starred);
        let parsed = parse_plugins_txt(&text, PluginsStyle::Starred);
        prop_assert_eq!(parsed.problems, Vec::new());
        prop_assert_eq!(state(&parsed.order), state(&order));
    }

    #[test]
    fn the_two_plain_files_together_round_trip(order in load_order()) {
        let listed = parse_loadorder_txt(&write_loadorder_txt(&order));
        let active = parse_plugins_txt(
            &write_plugins_txt(&order, PluginsStyle::Plain),
            PluginsStyle::Plain,
        );
        prop_assert_eq!(&listed.problems, &Vec::new());
        prop_assert_eq!(&active.problems, &Vec::new());
        let (merged, problems) = LoadOrder::from_files(&listed.order, &active.order);
        prop_assert_eq!(problems, Vec::new());
        prop_assert_eq!(state(&merged), state(&order));
    }

    #[test]
    fn reading_never_panics_and_never_lists_a_plugin_twice(text in "\\PC{0,200}") {
        for parsed in [
            parse_plugins_txt(&text, PluginsStyle::Plain),
            parse_plugins_txt(&text, PluginsStyle::Starred),
            parse_loadorder_txt(&text),
        ] {
            let mut keys: Vec<&str> =
                parsed.order.entries().iter().map(|entry| entry.name.key()).collect();
            let listed = keys.len();
            keys.sort_unstable();
            keys.dedup();
            prop_assert_eq!(keys.len(), listed);
        }
    }
}
