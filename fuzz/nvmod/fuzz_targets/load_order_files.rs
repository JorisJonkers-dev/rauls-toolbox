// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
//! The files that hold a load order: `loadorder.txt`, `plugins.txt` in both styles, and `lockedorder.txt`. What a
//! reader accepts is written again and read back as the same list, and a plugin is never listed twice.
use libfuzzer_sys::fuzz_target;
use nvdata_loadorder::lockedorder::LockedOrder;
use nvdata_loadorder::{
    LoadOrder, PluginsStyle, parse_loadorder_txt, parse_plugins_txt, write_loadorder_txt,
    write_plugins_txt,
};
use std::collections::BTreeSet;

fn listed_once(order: &LoadOrder) {
    let names: BTreeSet<&str> = order
        .entries()
        .iter()
        .map(|entry| entry.name.key())
        .collect();
    assert_eq!(names.len(), order.entries().len());
    for (at, entry) in order.entries().iter().enumerate() {
        assert_eq!(order.position(&entry.name), Some(at));
    }
}

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let starred = parse_plugins_txt(&text, PluginsStyle::Starred).order;
    let plain = parse_plugins_txt(&text, PluginsStyle::Plain).order;
    let order = parse_loadorder_txt(&text).order;
    let (merged, problems) = LoadOrder::from_files(&order, &starred);
    for list in [&starred, &plain, &order, &merged] {
        listed_once(list);
    }
    assert_eq!(
        merged.entries().len(),
        order.entries().len() + problems.len()
    );
    // A comment goes first, because a byte order mark at the start of a file is not part of the first name.
    let again = format!("#\n{}", write_plugins_txt(&starred, PluginsStyle::Starred));
    assert_eq!(
        parse_plugins_txt(&again, PluginsStyle::Starred).order,
        starred
    );
    let again = format!("#\n{}", write_loadorder_txt(&order));
    assert_eq!(parse_loadorder_txt(&again).order, order);

    // The same input as the file of the locks.
    if let Ok(locked) = LockedOrder::parse(data) {
        let again = LockedOrder::parse(&locked.render()).expect("what was written reads");
        assert_eq!(again.entries, locked.entries);
    }
});
