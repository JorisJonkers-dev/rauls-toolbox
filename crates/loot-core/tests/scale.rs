// SPDX-License-Identifier: GPL-3.0-only
//! The sorter at scale (ADR 0049): 300, 1,000, 5,000 and 20,000 plugins with header masters, `after` rules and two
//! groups, in a shuffled load order, as the synthetic plugin sets of `nvdev-synth` have them (this crate cannot
//! depend on it, so the shape is made here).
//!
//! The bounds are generous on purpose: they must not fail on a slow machine, and they must fail if the sort turns
//! quadratic in the work per question again, which cost minutes at 5,000 plugins. Measured on a development
//! machine, test profile: about 3 ms, 60 ms, 0.7 s and 7 s.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use loot_core::sort::{GroupInput, NoOverlaps, PluginInput, sort};

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from((self.0 >> 11) % u64::try_from(n).unwrap()).unwrap()
    }
}

fn bulk(n: usize, seed: u64) -> Vec<PluginInput> {
    let mut rng = Rng(seed | 1);
    let masters_count = n / 10;
    let names: Vec<String> = (0..n)
        .map(|i| {
            if i < masters_count {
                format!("SynthMaster{i:04}.esm")
            } else {
                format!("SynthPlugin{i:05}.esp")
            }
        })
        .collect();
    let mut plugins: Vec<PluginInput> = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let mut plugin = PluginInput::new(name);
        plugin.is_master = i < masters_count;
        if i > 0 {
            for _ in 0..rng.below(3) {
                let m = rng.below(i);
                if !plugin.masters.contains(&names[m]) && (i >= masters_count || m < masters_count)
                {
                    plugin.masters.push(names[m].clone());
                }
            }
        }
        plugins.push(plugin);
    }
    for k in 0..n / 20 {
        let a = masters_count + rng.below(n - masters_count);
        let b = masters_count + rng.below(n - masters_count);
        let (first, second) = (a.min(b), a.max(b));
        if first == second {
            continue;
        }
        plugins[second].load_after.push(names[first].clone());
        plugins[second].group = if k % 2 == 0 { "early" } else { "late" }.into();
    }
    for i in (1..plugins.len()).rev() {
        let j = rng.below(i + 1);
        plugins.swap(i, j);
    }
    plugins
}

fn groups() -> Vec<GroupInput> {
    vec![
        GroupInput {
            name: "early".into(),
            after: vec![],
        },
        GroupInput {
            name: "late".into(),
            after: vec!["early".into()],
        },
        GroupInput {
            name: "default".into(),
            after: vec![],
        },
    ]
}

fn run(n: usize, bound: Duration) {
    let plugins = bulk(n, 9);
    let started = Instant::now();
    let sorted = sort(&plugins, &groups(), &[], &NoOverlaps).expect("the set sorts");
    let took = started.elapsed();
    eprintln!("sorted {n} plugins in {took:?}");
    assert!(took < bound, "{n} plugins took {took:?}");
    assert!(sorted.unique);
    let mut place: HashMap<&str, usize> = HashMap::new();
    for (at, &index) in sorted.order.iter().enumerate() {
        place.insert(plugins[index].name.as_str(), at);
    }
    assert_eq!(place.len(), n, "every plugin once");
    for plugin in &plugins {
        for before in plugin.masters.iter().chain(&plugin.load_after) {
            assert!(
                place[before.as_str()] < place[plugin.name.as_str()],
                "{before} before {}",
                plugin.name
            );
        }
        if !plugin.is_master {
            assert!(place[plugin.name.as_str()] >= n / 10, "masters come first");
        }
    }
}

#[test]
fn three_hundred_plugins() {
    run(300, Duration::from_secs(10));
}

#[test]
fn a_thousand_plugins() {
    run(1000, Duration::from_secs(20));
}

#[test]
fn five_thousand_plugins() {
    run(5000, Duration::from_secs(60));
}

#[test]
fn twenty_thousand_plugins() {
    run(20_000, Duration::from_secs(300));
}
