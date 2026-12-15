// SPDX-License-Identifier: GPL-3.0-only
//! Plugin sets with a masterlist for the load-order sorter: master chains, rules that conflict, groups, after
//! rules, dirty-plugin data, a missing master, and bulk sets of hundreds to thousands of plugins. The plugin files
//! are headers only (a header record with the master flag and the master list); the masterlist is the YAML form the
//! sorter reads (`globals`, `groups`, `plugins` with `group`, `after`, `dirty` and `msg`). Names are made up.

use std::fmt::Write as _;
use std::io;
use std::path::Path;

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::rng::Rng;

/// What kind of set to build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A chain: every plugin names the one before it as a master; the given order is reversed.
    Chain(usize),
    /// Two plugins whose `after` rules want each other first.
    RuleCycle,
    /// Two plugins that name each other as master.
    MasterCycle,
    /// A plugin whose master is not in the load order.
    MissingMaster,
    /// Groups with an order between them, plugins assigned to the groups.
    Groups,
    /// Plain `after` rules between plugins that have no master relation.
    AfterRules,
    /// `n` plugins: masters, `after` rules and groups, in a shuffled load order.
    Bulk(usize),
}

/// One plugin of a set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// File name.
    pub name: String,
    /// The master flag.
    pub master_flag: bool,
    /// Masters named in the header.
    pub masters: Vec<String>,
    /// Active in the load order given to the sorter.
    pub active: bool,
}

/// A set: plugins in the (scrambled) order a manager would hand over, and the masterlist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Set {
    /// The plugins in the order given to the sorter.
    pub plugins: Vec<Entry>,
    /// The masterlist text.
    pub masterlist: String,
    /// Rules the sorted order must honour: (loads first, loads later).
    pub rules: Vec<(String, String)>,
}

fn entry(name: &str, master_flag: bool, masters: &[&str]) -> Entry {
    Entry {
        name: name.to_owned(),
        master_flag,
        masters: masters.iter().map(|m| (*m).to_owned()).collect(),
        active: true,
    }
}

fn after_rule(name: &str, after: &[&str], group: Option<&str>) -> String {
    let mut text = format!("  - name: '{}'\n", name.replace('.', "\\."));
    if let Some(group) = group {
        let _ = writeln!(text, "    group: {group}");
    }
    if !after.is_empty() {
        let list: Vec<String> = after.iter().map(|a| format!("'{a}'")).collect();
        let _ = writeln!(text, "    after: [{}]", list.join(", "));
    }
    text
}

fn shuffle<T>(items: &mut [T], rng: &mut Rng) {
    for i in (1..items.len()).rev() {
        let j = rng.below(u32::try_from(i + 1).unwrap_or(1)) as usize;
        items.swap(i, j);
    }
}

/// Builds the set of `shape` from `seed`.
///
/// # Panics
/// Never for a shape (a bulk set needs at least ten plugins).
#[must_use]
pub fn set(shape: Shape, seed: u64) -> Set {
    let mut rng = Rng::new(seed ^ 0x100F_5EED);
    let head = "globals:\n  - {type: say, content: 'A synthetic masterlist'}\n";
    match shape {
        Shape::Chain(n) => {
            let names: Vec<String> = (0..n).map(|i| format!("SynthLink{i:04}.esp")).collect();
            let mut plugins: Vec<Entry> = (0..n)
                .map(|i| {
                    let masters: Vec<&str> = if i == 0 {
                        vec![]
                    } else {
                        vec![names[i - 1].as_str()]
                    };
                    entry(&names[i], false, &masters)
                })
                .collect();
            plugins.reverse();
            let rules = (1..n)
                .map(|i| (names[i - 1].clone(), names[i].clone()))
                .collect();
            Set {
                plugins,
                masterlist: head.to_owned(),
                rules,
            }
        }
        Shape::RuleCycle => {
            let ml = format!(
                "{head}plugins:\n{}{}",
                after_rule("SynthLeft.esp", &["SynthRight.esp"], None),
                after_rule("SynthRight.esp", &["SynthLeft.esp"], None)
            );
            Set {
                plugins: vec![
                    entry("SynthLeft.esp", false, &[]),
                    entry("SynthRight.esp", false, &[]),
                ],
                masterlist: ml,
                rules: vec![],
            }
        }
        Shape::MasterCycle => Set {
            plugins: vec![
                entry("SynthOne.esp", false, &["SynthTwo.esp"]),
                entry("SynthTwo.esp", false, &["SynthOne.esp"]),
            ],
            masterlist: head.to_owned(),
            rules: vec![],
        },
        Shape::MissingMaster => Set {
            plugins: vec![
                entry("SynthBase.esm", true, &[]),
                entry("SynthNeedy.esp", false, &["SynthAbsent.esm"]),
            ],
            masterlist: head.to_owned(),
            rules: vec![],
        },
        Shape::Groups => {
            let ml = format!(
                "{head}groups:\n  - name: early\n  - name: late\n    after: [early]\nplugins:\n{}{}",
                after_rule("SynthTail.esp", &[], Some("late")),
                after_rule("SynthHead.esp", &[], Some("early")),
            );
            Set {
                plugins: vec![
                    entry("SynthTail.esp", false, &[]),
                    entry("SynthMid.esp", false, &[]),
                    entry("SynthHead.esp", false, &[]),
                ],
                masterlist: ml,
                rules: vec![("SynthHead.esp".to_owned(), "SynthTail.esp".to_owned())],
            }
        }
        Shape::AfterRules => {
            let ml = format!(
                "{head}plugins:\n{}{}",
                after_rule("SynthZulu.esp", &["SynthAlpha.esp"], None),
                after_rule("SynthAlpha.esp", &["SynthMike.esp"], None),
            );
            Set {
                plugins: vec![
                    entry("SynthZulu.esp", false, &[]),
                    entry("SynthMike.esp", false, &[]),
                    entry("SynthAlpha.esp", false, &[]),
                ],
                masterlist: ml,
                rules: vec![
                    ("SynthMike.esp".to_owned(), "SynthAlpha.esp".to_owned()),
                    ("SynthAlpha.esp".to_owned(), "SynthZulu.esp".to_owned()),
                ],
            }
        }
        Shape::Bulk(n) => {
            assert!(n >= 10, "a bulk set has at least ten plugins");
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
            let mut plugins = Vec::with_capacity(n);
            for i in 0..n {
                let mut masters = Vec::new();
                if i > 0 {
                    for _ in 0..rng.below(3) {
                        // masters of a plugin that is a master are masters themselves
                        let m = rng.below(u32::try_from(i).unwrap_or(1)) as usize;
                        if !masters.contains(&names[m].as_str())
                            && (i >= masters_count || m < masters_count)
                        {
                            masters.push(names[m].as_str());
                        }
                    }
                }
                let mut e = entry(&names[i], i < masters_count, &masters);
                e.active = rng.below(10) != 0;
                plugins.push(e);
            }
            let mut ml = format!(
                "{head}groups:\n  - name: early\n  - name: late\n    after: [early]\nplugins:\n"
            );
            let mut rules = Vec::new();
            for k in 0..n / 20 {
                let a = masters_count
                    + rng.below(u32::try_from(n - masters_count).unwrap_or(1)) as usize;
                let b = masters_count
                    + rng.below(u32::try_from(n - masters_count).unwrap_or(1)) as usize;
                // a rule goes from the lower index to the higher, so no rule set can be a cycle
                let (first, second) = if a < b { (a, b) } else { (b, a) };
                if first == second {
                    continue;
                }
                let group = if k % 2 == 0 {
                    Some("early")
                } else {
                    Some("late")
                };
                ml.push_str(&after_rule(&names[second], &[names[first].as_str()], group));
                rules.push((names[first].clone(), names[second].clone()));
            }
            shuffle(&mut plugins, &mut rng);
            Set {
                plugins,
                masterlist: ml,
                rules,
            }
        }
    }
}

/// Writes the plugins of `set` into `data` (created when missing) and `masterlist.yaml` beside it.
///
/// # Errors
/// The first I/O error.
pub fn write(set: &Set, data: &Path) -> io::Result<()> {
    std::fs::create_dir_all(data)?;
    for e in &set.plugins {
        let mut b = if e.master_flag {
            PluginBuilder::master()
        } else {
            PluginBuilder::new()
        };
        for m in &e.masters {
            b = b.requires(m);
        }
        std::fs::write(data.join(&e.name), b.build())?;
    }
    if let Some(parent) = data.parent() {
        std::fs::write(parent.join("masterlist.yaml"), &set.masterlist)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Shape, set};

    #[test]
    fn a_set_is_the_same_for_the_same_seed() {
        assert_eq!(set(Shape::Bulk(300), 5), set(Shape::Bulk(300), 5));
        assert_ne!(set(Shape::Bulk(300), 5), set(Shape::Bulk(300), 6));
    }

    #[test]
    fn bulk_sets_have_the_size_asked_with_masters_before_plugins_by_flag() {
        for n in [300, 1000, 5000] {
            let s = set(Shape::Bulk(n), 1);
            assert_eq!(s.plugins.len(), n);
            let masters = s.plugins.iter().filter(|p| p.master_flag).count();
            assert_eq!(masters, n / 10);
            let names: std::collections::BTreeSet<_> = s.plugins.iter().map(|p| &p.name).collect();
            assert_eq!(names.len(), n, "names are unique");
        }
    }

    #[test]
    fn a_master_of_a_bulk_plugin_exists_and_a_master_flag_plugin_needs_only_masters() {
        let s = set(Shape::Bulk(300), 2);
        let by_name: std::collections::BTreeMap<_, _> =
            s.plugins.iter().map(|p| (&p.name, p)).collect();
        for p in &s.plugins {
            for m in &p.masters {
                let master = by_name.get(m).expect("the master is in the set");
                assert!(!p.master_flag || master.master_flag);
            }
        }
    }

    #[test]
    fn the_chain_is_given_in_reverse_and_names_the_previous_link_as_master() {
        let s = set(Shape::Chain(5), 1);
        assert_eq!(s.plugins[0].name, "SynthLink0004.esp");
        assert_eq!(s.plugins[0].masters, ["SynthLink0003.esp"]);
        assert_eq!(s.rules.len(), 4);
    }
}
