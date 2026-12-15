// SPDX-License-Identifier: GPL-3.0-only

//! The load order at scale (ADR 0049, point 8): 300, 1,000 and 5,000 plugins of made-up names,
//! each with its own master list, 300,000 raw ids resolved, turned into keys and back.
//!
//! The time budget is generous on purpose: it must not fail on a slow machine, and it must
//! fail if a lookup is linear in the number of plugins, which would cost about 5,000 times as
//! much at the largest size.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use nvdata_resolve::{Error, LoadOrder, MasterMap, PluginKey, PluginSlot, RawFormId};
use nvdata_testkit::rng::Rng;
use nvdata_testkit::synthetic_order::synthetic_load_order;

/// Raw ids resolved at every size.
const RAW_IDS: usize = 300_000;

/// Builds the load order and every master map, resolves `RAW_IDS` raw ids, checks each answer
/// against the generator's own list, and returns the time all of that took (the generator and
/// the checks against its list are not counted).
fn run(count: usize, seed: u64) -> Duration {
    let plugins = synthetic_load_order(count, seed);
    let index: HashMap<String, usize> = plugins
        .iter()
        .enumerate()
        .map(|(at, plugin)| (plugin.name.to_lowercase(), at))
        .collect();
    let mut rng = Rng::new(seed ^ 0xA5A5);
    let per_plugin = RAW_IDS.div_ceil(count);
    let mut spent = Duration::ZERO;
    let mut resolved = 0usize;
    let mut beyond_the_original = 0usize;

    let started = Instant::now();
    let order = LoadOrder::from_names(plugins.iter().map(|plugin| &plugin.name)).unwrap();
    spent += started.elapsed();
    assert_eq!(order.len(), count);

    for (at, plugin) in plugins.iter().enumerate() {
        let key = PluginKey::new(&plugin.name).unwrap();
        let started = Instant::now();
        let map = MasterMap::new(&order, &key, &plugin.masters).unwrap();
        spent += started.elapsed();
        assert_eq!(map.master_count(), plugin.masters.len());

        for _ in 0..per_plugin {
            let byte = rng.below(u32::try_from(plugin.masters.len() + 1).unwrap());
            let local = rng.below(0x100_0000);
            let raw = RawFormId::new(byte << 24 | local);

            let started = Instant::now();
            let id = map.resolve(raw).unwrap();
            let back = order.to_key(id).unwrap();
            let again = order.from_key(&back).unwrap();
            spent += started.elapsed();

            let expected_slot = plugin
                .masters
                .get(byte as usize)
                .map_or(at, |master| index[&master.to_lowercase()]);
            // The plugin at position n is at slot n below 255 and n + 1 above: 255 is skipped.
            let slot_of_position = expected_slot + usize::from(expected_slot >= 255);
            assert_eq!(id.slot().get() as usize, slot_of_position);
            assert_ne!(id.slot().get(), 255);
            assert_eq!(id.local().get(), local);
            assert_eq!(back.plugin.as_str(), plugins[expected_slot].name);
            assert_eq!(again, id);
            assert_eq!(id.legacy_u32().is_some(), slot_of_position < 255);
            if let Some(legacy) = id.legacy_u32() {
                assert_eq!(u64::from(legacy), id.as_u64());
            }
            beyond_the_original += usize::from(expected_slot >= 255);
            resolved += 1;
        }
    }
    assert!(resolved >= RAW_IDS);
    if count > 255 {
        assert!(beyond_the_original > 0, "no id fell beyond slot 255");
    }
    spent
}

// Measured in a debug build (the repository's dev profile, Apple silicon), the time spent
// in the crate: 300 plugins 8 ms, 1,000 plugins 10 ms, 5,000 plugins 24 ms. The budgets are
// 1 s, 1 s and 2 s: 40 to 125 times the measurement, and still far below what a lookup that
// scans the list would take (300,000 lookups over 5,000 plugins is 1.5 billion comparisons).

#[test]
fn three_hundred_plugins_resolve_within_the_budget() {
    let spent = run(300, 1);
    eprintln!("300 plugins: {spent:?}");
    assert!(spent < Duration::from_secs(1), "took {spent:?}");
}

#[test]
fn a_thousand_plugins_resolve_within_the_budget() {
    let spent = run(1_000, 2);
    eprintln!("1000 plugins: {spent:?}");
    assert!(spent < Duration::from_secs(1), "took {spent:?}");
}

#[test]
fn five_thousand_plugins_resolve_within_the_budget() {
    let spent = run(5_000, 3);
    eprintln!("5000 plugins: {spent:?}");
    assert!(spent < Duration::from_secs(2), "took {spent:?}");
}

#[test]
fn a_load_order_one_longer_than_the_slots_allow_is_refused_without_building_it() {
    let too_long = LoadOrder::MAX_PLUGINS + 1;
    let expected = Err(Error::TooManyPlugins {
        len: too_long,
        max: LoadOrder::MAX_PLUGINS,
    });
    assert_eq!(LoadOrder::check_len(too_long), expected);
    assert_eq!(LoadOrder::check_len(LoadOrder::MAX_PLUGINS), Ok(()));
    // A lazy list of that length is refused before a single name is read from it.
    let lazy = std::iter::repeat_n("A.esp", too_long);
    assert_eq!(
        LoadOrder::from_names(lazy).map(|order| order.len()),
        expected.map(|()| 0)
    );
    // The last position that fits sits in the last slot.
    assert_eq!(
        PluginSlot::from_position(LoadOrder::MAX_PLUGINS - 1).unwrap(),
        PluginSlot::MAX
    );
}
