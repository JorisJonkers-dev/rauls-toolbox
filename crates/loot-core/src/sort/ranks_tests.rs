// SPDX-License-Identifier: GPL-3.0-only
//! Unit tests of `ranks`: the order stays a topological order while edges are added, and the questions about paths
//! are answered as a search of the whole graph would.

use super::*;
use crate::sort::EdgeType;

/// A tiny generator, so that the random cases are the same every run.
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

struct Graph {
    outgoing: Adjacency,
    incoming: Vec<Vec<usize>>,
}

impl Graph {
    fn new(n: usize) -> Self {
        Self {
            outgoing: vec![Vec::new(); n],
            incoming: vec![Vec::new(); n],
        }
    }

    fn add(&mut self, from: usize, to: usize) {
        self.outgoing[from].push((to, EdgeType::TieBreak));
        self.incoming[to].push(from);
    }

    /// Whether a search of the whole graph finds a path.
    fn reaches(&self, from: usize, to: usize) -> bool {
        let mut seen = vec![false; self.outgoing.len()];
        let mut stack = vec![from];
        seen[from] = true;
        while let Some(vertex) = stack.pop() {
            if vertex == to {
                return true;
            }
            for &(next, _) in &self.outgoing[vertex] {
                if !seen[next] {
                    seen[next] = true;
                    stack.push(next);
                }
            }
        }
        false
    }
}

fn is_valid(ranks: &Ranks, graph: &Graph) -> bool {
    let n = graph.outgoing.len();
    let mut permutation: Vec<usize> = ranks.at.clone();
    permutation.sort_unstable();
    permutation == (0..n).collect::<Vec<_>>()
        && (0..n).all(|vertex| ranks.at[ranks.place[vertex]] == vertex)
        && graph
            .outgoing
            .iter()
            .enumerate()
            .all(|(from, edges)| edges.iter().all(|&(to, _)| ranks.before(from, to)))
}

#[test]
fn a_new_order_places_each_vertex_where_it_was_given() {
    let ranks = Ranks::new(&[2, 0, 1]);
    assert!(ranks.before(2, 0) && ranks.before(0, 1) && ranks.before(2, 1));
    assert!(!ranks.before(1, 2) && !ranks.before(0, 0));
}

#[test]
fn a_vertex_not_placed_before_another_has_no_path_to_it_and_costs_nothing() {
    let mut graph = Graph::new(4);
    (0..3).for_each(|i| graph.add(i, i + 1));
    let mut ranks = Ranks::new(&[0, 1, 2, 3]);
    assert_eq!(ranks.reaches(&graph.outgoing, 3, 0), (false, 1));
    assert_eq!(ranks.reaches(&graph.outgoing, 2, 1), (false, 1));
    assert_eq!(ranks.reaches(&graph.outgoing, 1, 1), (true, 1));
    assert_eq!(ranks.visited().len(), 0);
}

#[test]
fn a_path_is_found_along_edges_and_the_vertices_visited_are_all_reachable() {
    let mut graph = Graph::new(6);
    for (from, to) in [(0, 1), (1, 2), (2, 5), (0, 3), (4, 5)] {
        graph.add(from, to);
    }
    let mut ranks = Ranks::new(&[0, 1, 2, 3, 4, 5]);
    let (found, steps) = ranks.reaches(&graph.outgoing, 0, 5);
    assert!(found && steps > 1);
    assert!(ranks.visited().iter().all(|&v| graph.reaches(0, v)));
    assert!(ranks.visited().contains(&0));
    // 3 is placed before 5 and reachable from 0 but leads nowhere: no path 3 -> 5
    assert!(!ranks.reaches(&graph.outgoing, 3, 5).0);
    // 4 and 0 are unrelated
    assert!(!ranks.reaches(&graph.outgoing, 0, 4).0);
}

#[test]
fn the_search_stays_between_the_two_vertices() {
    // 0 -> 1 -> 3, and 0 -> 2 -> 4 with 4 placed after 3: asking for 3 never looks at 4
    let mut graph = Graph::new(5);
    for (from, to) in [(0, 1), (1, 3), (0, 2), (2, 4)] {
        graph.add(from, to);
    }
    let mut ranks = Ranks::new(&[0, 1, 2, 3, 4]);
    assert!(!ranks.reaches(&graph.outgoing, 2, 3).0);
    assert!(!ranks.visited().contains(&4), "{:?}", ranks.visited());
    assert!(ranks.reaches(&graph.outgoing, 0, 3).0);
}

#[test]
fn an_edge_that_agrees_with_the_order_changes_nothing() {
    let mut graph = Graph::new(4);
    graph.add(0, 3);
    let mut ranks = Ranks::new(&[0, 1, 2, 3]);
    let before = ranks.at.clone();
    assert_eq!(ranks.insert(&graph.outgoing, &graph.incoming, 0, 3), 1);
    assert_eq!(ranks.at, before);
}

#[test]
fn an_edge_against_the_order_moves_only_the_vertices_between() {
    // 3 must now load before 1; 0 and 4 are outside the places 1..=3
    let mut graph = Graph::new(5);
    graph.add(3, 1);
    let mut ranks = Ranks::new(&[0, 1, 2, 3, 4]);
    ranks.insert(&graph.outgoing, &graph.incoming, 3, 1);
    assert!(is_valid(&ranks, &graph));
    assert_eq!(ranks.place[0], 0);
    assert_eq!(ranks.place[4], 4);
    assert!(ranks.before(3, 1));
}

#[test]
fn what_hangs_off_the_ends_of_a_moved_edge_moves_with_it() {
    // 2 -> 3 and 1 -> 5 already; the new edge 3 -> 1 drags the predecessors of 3 and the successors of 1
    let mut graph = Graph::new(6);
    graph.add(2, 3);
    graph.add(1, 5);
    let mut ranks = Ranks::new(&[0, 1, 2, 3, 4, 5]);
    graph.add(3, 1);
    ranks.insert(&graph.outgoing, &graph.incoming, 3, 1);
    assert!(is_valid(&ranks, &graph));
    assert!(ranks.before(2, 3) && ranks.before(3, 1) && ranks.before(1, 5));
}

#[test]
fn the_order_stays_valid_and_the_answers_are_exact_over_random_graphs() {
    for seed in 0..40u64 {
        let mut random = Lcg(seed + 1);
        let n = 3 + random.below(25);
        let mut graph = Graph::new(n);
        let mut ranks = Ranks::new(&(0..n).collect::<Vec<_>>());
        for _ in 0..n * 3 {
            let (from, to) = (random.below(n), random.below(n));
            if from == to || graph.reaches(to, from) {
                continue; // it would close a cycle
            }
            graph.add(from, to);
            ranks.insert(&graph.outgoing, &graph.incoming, from, to);
            assert!(is_valid(&ranks, &graph), "seed {seed}");
        }
        for from in 0..n {
            for to in 0..n {
                assert_eq!(
                    ranks.reaches(&graph.outgoing, from, to).0,
                    graph.reaches(from, to),
                    "seed {seed}: {from} -> {to}"
                );
            }
        }
    }
}

#[test]
fn the_buffers_start_again_after_the_most_rounds_they_count() {
    let mut graph = Graph::new(3);
    graph.add(0, 1);
    graph.add(1, 2);
    let mut ranks = Ranks::new(&[0, 1, 2]);
    ranks.round = u32::MAX - 1;
    for _ in 0..3 {
        assert!(ranks.reaches(&graph.outgoing, 0, 2).0);
    }
    assert!(ranks.round < 10, "{}", ranks.round);
    assert!(!ranks.reaches(&graph.outgoing, 2, 0).0);
}
