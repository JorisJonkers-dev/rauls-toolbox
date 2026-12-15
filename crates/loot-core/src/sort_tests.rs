// Ported-From: loot-rs/loot-rs
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Several tests are translated from libloot's tests of `sort_plugins` (https://github.com/loot/libloot,
// `src/sorting/plugins.rs`, GPL-3.0-or-later, Copyright (C) the libloot authors).

//! Unit tests of `sort`: the algorithm on plain inputs.

use super::*;
use loot_testkit::{covers, ids};

fn plugin(name: &str, group: &str) -> PluginInput {
    let mut plugin = PluginInput::new(name);
    plugin.group = group.to_string();
    plugin
}

fn groups() -> Vec<GroupInput> {
    vec![
        GroupInput {
            name: "A".into(),
            after: vec![],
        },
        GroupInput {
            name: "B".into(),
            after: vec!["A".into()],
        },
        GroupInput {
            name: "default".into(),
            after: vec!["B".into()],
        },
    ]
}

fn names(plugins: &[PluginInput], sorted: &Sorted) -> Vec<String> {
    sorted
        .order
        .iter()
        .map(|&index| plugins[index].name.clone())
        .collect()
}

fn run(plugins: &[PluginInput]) -> Result<Sorted, GraphError> {
    sort(plugins, &groups(), &[], &NoOverlaps)
}

#[test]
fn nothing_to_sort_is_an_empty_order() {
    let sorted = run(&[]).expect("sorts");
    assert_eq!(sorted.order, Vec::<usize>::new());
    assert!(sorted.unique);
}

#[test]
fn without_rules_the_given_order_is_kept() {
    let plugins: Vec<_> = ["c.esp", "a.esp", "b.esp"]
        .iter()
        .map(|name| PluginInput::new(name))
        .collect();
    let sorted = run(&plugins).expect("sorts");
    assert_eq!(names(&plugins, &sorted), ["c.esp", "a.esp", "b.esp"]);
    assert!(sorted.unique);
}

#[test]
fn sorting_its_own_output_changes_nothing() {
    let plugins = vec![plugin("B.esp", "B"), plugin("A.esp", "A")];
    let first = run(&plugins).expect("sorts");
    assert_eq!(names(&plugins, &first), ["A.esp", "B.esp"]);
    let again: Vec<_> = first.order.iter().map(|&i| plugins[i].clone()).collect();
    let second = run(&again).expect("sorts");
    assert_eq!(second.order, [0, 1]);
}

#[test]
fn masters_load_before_the_others_and_each_group_keeps_its_order() {
    covers(&[ids::sorting::stages::SEPARATE_GRAPHS]);
    let mut master = PluginInput::new("M.esm");
    master.is_master = true;
    let mut other_master = PluginInput::new("N.esm");
    other_master.is_master = true;
    let plugins = vec![
        PluginInput::new("z.esp"),
        other_master,
        PluginInput::new("y.esp"),
        master,
    ];
    let sorted = run(&plugins).expect("sorts");
    assert_eq!(
        names(&plugins, &sorted),
        ["N.esm", "M.esm", "z.esp", "y.esp"]
    );
}

#[test]
fn groups_decide_the_relative_positions() {
    covers(&[
        ids::groups::behaviour::SORTING,
        ids::sorting::stages::GROUP_EDGES,
    ]);
    let plugins = vec![plugin("B.esp", "B"), plugin("A.esp", "A")];
    let sorted = run(&plugins).expect("sorts");
    assert_eq!(names(&plugins, &sorted), ["A.esp", "B.esp"]);
    assert!(
        sorted
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeType::MasterlistGroup && edge.from == 1 && edge.to == 0)
    );
}

#[test]
fn a_plugin_in_a_group_nobody_defined_has_no_group_edges() {
    let plugins = vec![plugin("B.esp", "B"), plugin("A.esp", "missing")];
    let sorted = run(&plugins).expect("sorts");
    assert_eq!(names(&plugins, &sorted), ["B.esp", "A.esp"]);
}

#[test]
fn load_after_and_requirements_decide_the_relative_positions() {
    covers(&[
        ids::sorting::stages::EDGES_RULES,
        ids::sorting::stages::TOPOLOGICAL,
    ]);
    let mut a = PluginInput::new("A.esp");
    a.load_after = vec!["b.esp".into()];
    let plugins = vec![a.clone(), PluginInput::new("B.esp")];
    let sorted = run(&plugins).expect("sorts");
    assert_eq!(names(&plugins, &sorted), ["B.esp", "A.esp"]);

    a.load_after.clear();
    a.requirements = vec!["B.esp".into()];
    let plugins = vec![a, PluginInput::new("B.esp")];
    let sorted = run(&plugins).expect("sorts");
    assert_eq!(names(&plugins, &sorted), ["B.esp", "A.esp"]);
    assert!(
        sorted
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeType::MasterlistRequirement)
    );
}

#[test]
fn header_masters_load_first_and_names_are_compared_without_case() {
    let mut a = PluginInput::new("A.esp");
    a.masters = vec!["b.ESP".into(), "not installed.esm".into()];
    let plugins = vec![a, PluginInput::new("B.esp")];
    let sorted = run(&plugins).expect("sorts");
    assert_eq!(names(&plugins, &sorted), ["B.esp", "A.esp"]);
}

#[test]
fn an_early_loader_loads_before_everything_else_of_its_kind() {
    covers(&[ids::sorting::stages::EARLY_LOADER]);
    let plugins = vec![PluginInput::new("B.esp"), PluginInput::new("A.esp")];
    let sorted = sort(&plugins, &groups(), &["A.esp".to_string()], &NoOverlaps).expect("sorts");
    assert_eq!(names(&plugins, &sorted), ["A.esp", "B.esp"]);
    assert!(
        sorted
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeType::Hardcoded)
    );
}

#[test]
fn a_cycle_among_the_metadata_names_the_plugins_and_edges() {
    covers(&[ids::sorting::stages::CYCLE_ERROR]);
    let mut a = PluginInput::new("A.esp");
    a.masters = vec!["B.esp".into()];
    let mut b = PluginInput::new("B.esp");
    b.masters = vec!["A.esp".into()];
    assert_eq!(
        run(&[a, b]),
        Err(GraphError::Cycle(vec![
            (0, EdgeType::Master),
            (1, EdgeType::Master)
        ]))
    );
    let mut selfish = PluginInput::new("S.esp");
    selfish.load_after = vec!["s.esp".into()];
    assert_eq!(
        run(&[selfish]),
        Err(GraphError::Cycle(vec![(0, EdgeType::MasterlistLoadAfter)]))
    );
}

#[test]
fn a_rule_that_puts_a_non_master_before_a_master_is_an_error() {
    let mut a = PluginInput::new("A.esp");
    a.is_master = true;
    for (setter, kind) in [
        (
            (|a: &mut PluginInput| a.masters = vec!["B.esp".into()]) as fn(&mut PluginInput),
            EdgeType::Master,
        ),
        (
            |a: &mut PluginInput| a.load_after = vec!["B.esp".into()],
            EdgeType::MasterlistLoadAfter,
        ),
        (
            |a: &mut PluginInput| a.requirements = vec!["B.esp".into()],
            EdgeType::MasterlistRequirement,
        ),
    ] {
        let mut plugin = a.clone();
        setter(&mut plugin);
        assert_eq!(
            run(&[plugin, PluginInput::new("B.esp")]),
            Err(GraphError::MasterOrder {
                plugin: 1,
                master: 0,
                kind
            })
        );
    }
}

#[test]
fn a_non_master_that_the_game_loads_first_is_an_error() {
    let mut a = PluginInput::new("A.esp");
    a.is_master = true;
    assert_eq!(
        sort(
            &[a, PluginInput::new("B.esp")],
            &groups(),
            &["B.esp".to_string()],
            &NoOverlaps
        ),
        Err(GraphError::MasterOrder {
            plugin: 1,
            master: 0,
            kind: EdgeType::Hardcoded
        })
    );
}

#[test]
fn a_master_that_asks_for_a_master_is_not_an_error_and_a_non_master_may_ask_for_a_master() {
    let mut esm = PluginInput::new("A.esm");
    esm.is_master = true;
    let mut other = PluginInput::new("B.esp");
    other.masters = vec!["A.esm".into()];
    let plugins = vec![other, esm];
    let sorted = run(&plugins).expect("sorts");
    assert_eq!(names(&plugins, &sorted), ["A.esm", "B.esp"]);
}

#[test]
fn groups_that_load_after_each_other_are_an_error() {
    covers(&[
        ids::groups::behaviour::CYCLIC,
        ids::sorting::stages::GROUP_CYCLE,
    ]);
    let cyclic = vec![
        GroupInput {
            name: "A".into(),
            after: vec!["B".into()],
        },
        GroupInput {
            name: "B".into(),
            after: vec!["A".into()],
        },
    ];
    let result = sort(&[PluginInput::new("a.esp")], &cyclic, &[], &NoOverlaps);
    assert!(matches!(result, Err(GraphError::GroupCycle(groups)) if groups.len() == 2));
}

#[test]
fn a_group_that_loads_after_a_group_nobody_defined_is_left_without_that_edge() {
    let groups = vec![GroupInput {
        name: "A".into(),
        after: vec!["nowhere".into()],
    }];
    let plugins = vec![plugin("b.esp", "A"), plugin("a.esp", "A")];
    let sorted = sort(&plugins, &groups, &[], &NoOverlaps).expect("sorts");
    assert_eq!(sorted.order, [0, 1]);
}

#[test]
fn a_load_order_longer_than_the_old_limit_of_1024_plugins_is_sorted() {
    // Fault found by the synthetic world: a fixed limit of 1024 refused 5,000 plugins (ADR 0049).
    let plugins: Vec<_> = (0..1500)
        .map(|index| PluginInput::new(&format!("{index:04}.esp")))
        .collect();
    let sorted = run(&plugins).expect("sorts");
    assert_eq!(sorted.order, (0..1500).collect::<Vec<_>>());
}

#[test]
fn the_plugin_count_guard_is_a_parameter_with_the_load_orders_limit_as_default() {
    assert_eq!(DEFAULT_MAX_PLUGINS, nvdata_resolve::LoadOrder::MAX_PLUGINS);
    const {
        assert!(
            DEFAULT_MAX_PLUGINS > 1_000_000,
            "no fixed limit of the old kind"
        );
    };
    assert_eq!(check_plugin_count(3, 3), Ok(()));
    assert_eq!(check_plugin_count(0, 0), Ok(()));
    assert_eq!(check_plugin_count(4, 3), Err(GraphError::TooMany(4)));
    assert_eq!(
        check_plugin_count(5000, 1024),
        Err(GraphError::TooMany(5000))
    );
    assert_eq!(check_plugin_count(5000, DEFAULT_MAX_PLUGINS), Ok(()));
}

struct Everything;

impl Overlaps for Everything {
    fn records(&self, _: usize, _: usize) -> bool {
        true
    }
    fn assets(&self, _: usize, _: usize) -> bool {
        true
    }
    fn work(&self) -> u64 {
        u64::MAX
    }
}

#[test]
fn a_comparison_that_costs_too_much_stops_the_sort() {
    let mut a = PluginInput::new("a.esp");
    a.override_records = 2;
    let mut b = PluginInput::new("b.esp");
    b.override_records = 1;
    assert_eq!(
        sort(&[a, b], &groups(), &[], &Everything),
        Err(GraphError::TooMuchWork)
    );
}

#[test]
fn the_plugin_that_changes_more_records_loads_first_and_then_the_one_with_more_assets() {
    struct Same;
    impl Overlaps for Same {
        fn records(&self, _: usize, _: usize) -> bool {
            true
        }
        fn assets(&self, _: usize, _: usize) -> bool {
            true
        }
    }
    let mut small = PluginInput::new("a.esp");
    small.override_records = 1;
    let mut big = PluginInput::new("b.esp");
    big.override_records = 5;
    let sorted = sort(&[small.clone(), big.clone()], &groups(), &[], &Same).expect("sorts");
    assert_eq!(sorted.order, [1, 0]);
    assert!(
        sorted
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeType::RecordOverlap)
    );

    small.override_records = 0;
    big.override_records = 0;
    small.assets = 1;
    big.assets = 3;
    let sorted = sort(&[small, big], &groups(), &[], &Same).expect("sorts");
    assert_eq!(sorted.order, [1, 0]);
    assert!(
        sorted
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeType::AssetOverlap)
    );
}

#[test]
fn an_overlap_edge_that_would_close_a_cycle_is_skipped_and_reported() {
    struct Same;
    impl Overlaps for Same {
        fn records(&self, _: usize, _: usize) -> bool {
            true
        }
        fn assets(&self, _: usize, _: usize) -> bool {
            false
        }
    }
    // a changes 1 record and b 5, so the overlap edge would go b -> a, but a -> c -> b already holds.
    let mut a = PluginInput::new("a.esp");
    a.override_records = 1;
    let mut b = PluginInput::new("b.esp");
    b.override_records = 5;
    b.load_after = vec!["c.esp".into()];
    let mut c = PluginInput::new("c.esp");
    c.load_after = vec!["a.esp".into()];
    let sorted = sort(&[a, b, c], &groups(), &[], &Same).expect("sorts");
    assert_eq!(sorted.order, [0, 2, 1]);
    assert!(
        sorted
            .skipped
            .iter()
            .any(|edge| edge.kind == EdgeType::RecordOverlap && edge.from == 1 && edge.to == 0)
    );
}

#[test]
fn display_texts_name_what_went_wrong() {
    assert!(GraphError::TooMany(2000).to_string().contains("2000"));
    assert!(
        GraphError::Cycle(vec![(1, EdgeType::Master), (2, EdgeType::TieBreak)])
            .to_string()
            .contains("Tie Break")
    );
    assert!(
        GraphError::MasterOrder {
            plugin: 1,
            master: 2,
            kind: EdgeType::Hardcoded
        }
        .to_string()
        .contains("Hardcoded")
    );
    assert!(
        GraphError::GroupCycle(vec!["A".into()])
            .to_string()
            .contains("\"A\"")
    );
    assert!(GraphError::TooMuchWork.to_string().contains("work"));
    assert!(GraphError::Internal("x").to_string().contains("internal"));
    for kind in [
        EdgeType::Hardcoded,
        EdgeType::MasterFlag,
        EdgeType::Master,
        EdgeType::MasterlistRequirement,
        EdgeType::MasterlistLoadAfter,
        EdgeType::MasterlistGroup,
        EdgeType::RecordOverlap,
        EdgeType::AssetOverlap,
        EdgeType::TieBreak,
    ] {
        assert_eq!(kind.to_string(), kind.label());
    }
}

/// The sorter on random inputs, as libloot's search finds paths (the oracle) and as the ranks find them: the same
/// order, the same uniqueness and the same errors. The inputs have masters, `req`, `after`, groups, early loaders
/// and overlaps; one in ten has an edge against the order, so cycles and master-flag errors occur too.
mod reachability {
    use super::*;
    use proptest::prelude::*;

    struct Lcg(u64);

    impl Lcg {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from((self.0 >> 33) % u64::try_from(n).unwrap()).unwrap()
        }
    }

    /// Overlaps that depend on the pair and the seed only.
    struct Hashed(u64);

    impl Hashed {
        fn bit(&self, a: usize, b: usize, salt: u64) -> bool {
            let (a, b) = (a.min(b) as u64, a.max(b) as u64);
            let h = (a * 0x9E37_79B9 + b * 0x85EB_CA6B + self.0 + salt).wrapping_mul(0xC2B2_AE35);
            (h >> 17).is_multiple_of(3)
        }
    }

    impl Overlaps for Hashed {
        fn records(&self, a: usize, b: usize) -> bool {
            self.bit(a, b, 1)
        }
        fn assets(&self, a: usize, b: usize) -> bool {
            self.bit(a, b, 2)
        }
    }

    fn input(seed: u64, n: usize) -> (Vec<PluginInput>, Vec<String>) {
        let mut random = Lcg(seed | 1);
        let masters = n / 4;
        let names: Vec<String> = (0..n)
            .map(|i| {
                if i < masters {
                    format!("m{i}.esm")
                } else {
                    format!("p{i}.esp")
                }
            })
            .collect();
        let mut plugins: Vec<PluginInput> = (0..n)
            .map(|i| {
                let mut plugin = plugin(&names[i], ["A", "B", "default"][random.below(3)]);
                plugin.is_master = i < masters;
                plugin.override_records = random.below(4);
                plugin.assets = random.below(3);
                plugin
            })
            .collect();
        for i in 1..n {
            for list in 0..3 {
                for _ in 0..random.below(3) {
                    // normally an earlier plugin of the same kind; now and then anything
                    let other = if random.below(10) == 0 {
                        random.below(n)
                    } else {
                        random.below(i)
                    };
                    if other == i || (plugins[i].is_master && !plugins[other].is_master) {
                        continue;
                    }
                    let name = names[other].clone();
                    match list {
                        0 => plugins[i].masters.push(name),
                        1 => plugins[i].requirements.push(name),
                        _ => plugins[i].load_after.push(name),
                    }
                }
            }
        }
        for i in (1..n).rev() {
            plugins.swap(i, random.below(i + 1));
        }
        let early = if random.below(2) == 0 && masters > 0 {
            vec!["m0.esm".to_string()]
        } else {
            Vec::new()
        };
        (plugins, early)
    }

    fn groups() -> Vec<GroupInput> {
        vec![
            GroupInput {
                name: "A".into(),
                after: vec![],
            },
            GroupInput {
                name: "B".into(),
                after: vec!["A".into()],
            },
            GroupInput {
                name: "default".into(),
                after: vec!["B".into()],
            },
        ]
    }

    fn result(
        seed: u64,
        n: usize,
        reachability: Reachability,
    ) -> Result<(Vec<usize>, bool), GraphError> {
        let (plugins, early) = input(seed, n);
        sort_with_reachability(
            &plugins,
            &groups(),
            &[],
            &early,
            &Hashed(seed),
            reachability,
        )
        .map(|sorted| (sorted.order, sorted.unique))
    }

    /// Every hard constraint of the metadata holds in `order`, and the masters come first.
    fn holds(seed: u64, n: usize, order: &[usize]) -> bool {
        let (plugins, early) = input(seed, n);
        let mut place = vec![0; n];
        for (at, &plugin) in order.iter().enumerate() {
            place[plugin] = at;
        }
        let mut ordered: Vec<usize> = order.to_vec();
        ordered.sort_unstable();
        ordered == (0..n).collect::<Vec<_>>()
            && direct_constraints(&plugins, &early)
                .iter()
                .all(|edge| place[edge.from] < place[edge.to])
            && plugins.iter().enumerate().all(|(a, pa)| {
                plugins
                    .iter()
                    .enumerate()
                    .all(|(b, pb)| !pa.is_master || pb.is_master || place[a] < place[b])
            })
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(600))]

        #[test]
        fn the_default_gives_libloots_order_on_every_input_that_is_cheap(seed in any::<u64>(), n in 1usize..70) {
            prop_assert_eq!(result(seed, n, Reachability::Auto), result(seed, n, Reachability::Search));
        }

        #[test]
        fn the_ranked_search_gives_a_valid_order_wherever_libloots_does(seed in any::<u64>(), n in 1usize..70) {
            let search = result(seed, n, Reachability::Search);
            let ranked = result(seed, n, Reachability::Ranked);
            prop_assert_eq!(search.is_ok(), ranked.is_ok());
            if let (Ok((_, search_unique)), Ok((order, unique))) = (&search, &ranked) {
                prop_assert!(holds(seed, n, order));
                prop_assert_eq!(search_unique, unique);
            }
        }

        #[test]
        fn a_search_that_costs_too_much_falls_back_to_the_ranked_order(seed in any::<u64>(), n in 8usize..70) {
            let (plugins, early) = input(seed, n);
            let over = Hashed(seed);
            let forced = sort_limited(&plugins, &groups(), &[], &early, &over, Reachability::Auto, 0);
            let ranked = sort_with_reachability(&plugins, &groups(), &[], &early, &over, Reachability::Ranked);
            // with no steps to spend the search stops as soon as it needs one; a set that needs none is the same
            match (forced, ranked) {
                (Ok(a), Ok(b)) => prop_assert!(a.order == b.order || holds(seed, n, &a.order)),
                (Err(a), Err(b)) => prop_assert_eq!(a, b),
                (a, b) => prop_assert!(false, "{a:?} {b:?}"),
            }
        }
    }

    #[test]
    fn the_cap_on_search_work_sends_a_partition_to_the_ranks() {
        let (plugins, early) = input(3, 60);
        let over = Hashed(3);
        let ranked = sort_with_reachability(
            &plugins,
            &groups(),
            &[],
            &early,
            &over,
            Reachability::Ranked,
        );
        let capped = sort_limited(
            &plugins,
            &groups(),
            &[],
            &early,
            &over,
            Reachability::Auto,
            0,
        );
        assert_eq!(capped.map(|s| s.order), ranked.map(|s| s.order));
        let search = sort_with_reachability(
            &plugins,
            &groups(),
            &[],
            &early,
            &over,
            Reachability::Search,
        );
        let auto =
            sort_with_reachability(&plugins, &groups(), &[], &early, &over, Reachability::Auto);
        assert_eq!(auto.map(|s| s.order), search.map(|s| s.order));
    }

    #[test]
    fn the_ranked_sort_is_a_valid_order_on_a_set_the_search_could_not_do_in_time() {
        // 3,000 plugins: the search needs about a billion steps; Auto stops it at its cap and uses the ranks.
        let (plugins, early) = input(7, 3000);
        let sorted = sort_with_reachability(
            &plugins,
            &groups(),
            &[],
            &early,
            &NoOverlaps,
            Reachability::Auto,
        );
        // a random set of this size may have a cycle among its metadata; both ends are answers, not a time-out
        match sorted {
            Ok(sorted) => {
                let mut seen = sorted.order.clone();
                seen.sort_unstable();
                assert_eq!(seen, (0..3000).collect::<Vec<_>>());
                assert!(sorted.unique);
            }
            Err(error) => assert!(!matches!(error, GraphError::TooMuchWork), "{error}"),
        }
    }

    #[test]
    fn a_load_order_the_old_sorter_accepted_gets_libloots_search_for_the_whole_old_budget() {
        assert_eq!(auto_search_work(0), WORK_BUDGET);
        assert_eq!(auto_search_work(OLD_LIMIT), WORK_BUDGET);
        assert_eq!(auto_search_work(OLD_LIMIT + 1), AUTO_SEARCH_WORK);
        const { assert!(AUTO_SEARCH_WORK < WORK_BUDGET) };
    }

    #[test]
    fn the_default_is_libloots_search_that_falls_back_to_the_ranks() {
        assert_eq!(Reachability::default(), Reachability::Auto);
    }
}
