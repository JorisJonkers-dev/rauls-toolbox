// SPDX-License-Identifier: GPL-3.0-only

//! Synthetic load orders of any size, for tests at scale (ADR 0049, point 8).
//!
//! A load order here is a list of made-up plugins in order. Each plugin names masters drawn
//! from the plugins before it, at most 255 as the file format allows, in a random order, and
//! some master names are written in another case so that name folding is exercised. The list
//! depends on the seed alone.

use std::collections::HashSet;

use crate::rng::Rng;

/// The most masters a plugin file names.
pub const MAX_MASTERS: usize = 255;

/// One made-up plugin: its file name and its master list as its file would write it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntheticPlugin {
    /// The file name, such as `Made-Up-00042.esp`. Unique once folded.
    pub name: String,
    /// The masters, all earlier in the load order, each once, in the plugin's own order.
    pub masters: Vec<String>,
}

fn name_of(index: usize) -> String {
    let extension = if index.is_multiple_of(7) {
        "esm"
    } else {
        "esp"
    };
    format!("Made-Up-{index:05}.{extension}")
}

/// A load order of `count` plugins, deterministic from `seed`.
///
/// The master count of a plugin is drawn from a skewed range: mostly a handful, sometimes a few
/// dozen, now and then the full 255 when enough plugins come before it.
#[must_use]
pub fn synthetic_load_order(count: usize, seed: u64) -> Vec<SyntheticPlugin> {
    let mut rng = Rng::new(seed);
    let mut plugins = Vec::with_capacity(count);
    for index in 0..count {
        let available = index.min(MAX_MASTERS);
        let wanted = match rng.below(20) {
            0 => available,
            1..=3 => rng.below(u32::try_from(available + 1).unwrap_or(0)) as usize,
            _ => rng.below(u32::try_from(available.min(8) + 1).unwrap_or(0)) as usize,
        };
        let mut chosen = HashSet::with_capacity(wanted);
        let mut masters = Vec::with_capacity(wanted);
        while masters.len() < wanted {
            let earlier = rng.below(u32::try_from(index).unwrap_or(u32::MAX)) as usize;
            if chosen.insert(earlier) {
                let master = name_of(earlier);
                masters.push(if rng.below(4) == 0 {
                    master.to_uppercase()
                } else {
                    master
                });
            }
        }
        plugins.push(SyntheticPlugin {
            name: name_of(index),
            masters,
        });
    }
    plugins
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_gives_the_same_load_order() {
        assert_eq!(synthetic_load_order(200, 9), synthetic_load_order(200, 9));
        assert_ne!(synthetic_load_order(200, 9), synthetic_load_order(200, 10));
    }

    #[test]
    fn the_size_is_the_size_asked_for() {
        assert_eq!(synthetic_load_order(0, 1).len(), 0);
        assert_eq!(synthetic_load_order(1, 1)[0].masters.len(), 0);
        assert_eq!(synthetic_load_order(1234, 1).len(), 1234);
    }

    #[test]
    fn names_are_unique_once_folded() {
        let plugins = synthetic_load_order(1000, 3);
        let names: HashSet<String> = plugins.iter().map(|p| p.name.to_lowercase()).collect();
        assert_eq!(names.len(), 1000);
    }

    #[test]
    fn masters_are_earlier_distinct_and_at_most_255() {
        let plugins = synthetic_load_order(700, 5);
        let position: std::collections::HashMap<String, usize> = plugins
            .iter()
            .enumerate()
            .map(|(index, p)| (p.name.to_lowercase(), index))
            .collect();
        for (index, plugin) in plugins.iter().enumerate() {
            assert!(plugin.masters.len() <= MAX_MASTERS);
            let mut seen = HashSet::new();
            for master in &plugin.masters {
                let at = position[&master.to_lowercase()];
                assert!(at < index, "{} names a later master", plugin.name);
                assert!(seen.insert(at), "{} names a master twice", plugin.name);
            }
        }
    }

    #[test]
    fn the_masters_are_varied() {
        let plugins = synthetic_load_order(2000, 11);
        assert!(plugins.iter().any(|p| p.masters.len() == MAX_MASTERS));
        assert!(plugins.iter().any(|p| p.masters.is_empty()));
        assert!(
            plugins
                .iter()
                .flat_map(|p| &p.masters)
                .any(|m| m.contains(".ESP"))
        );
    }
}
