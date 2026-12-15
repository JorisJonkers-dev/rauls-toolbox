// SPDX-License-Identifier: GPL-3.0-only
//! A topological order of the plugin graph that is kept valid while edges are added, so that "is there a path from
//! `a` to `b`" is answered without a search whenever `a` is not before `b` in it, and with a search only through
//! the plugins between them when it is.
//!
//! This is the dynamic topological order of Pearce and Kelly (2006): an edge `u -> v` that agrees with the order
//! costs nothing; one that does not moves only the plugins whose places lie between `v` and `u`. The sorter's edges
//! follow the load order the plugins are given in, so nearly all of them agree, and a question about two plugins
//! far apart in the order is answered by comparing two numbers. libloot's search, which the sorter used alone
//! before, looks at every plugin it can reach from both ends: on thousands of plugins that is most of them for
//! every question.

use super::search::Adjacency;

/// The places of the plugins in a topological order, and the buffers of the searches over it.
#[derive(Debug, Default)]
pub(super) struct Ranks {
    /// `place[v]` is the place of vertex `v`: every edge `a -> b` has `place[a] < place[b]`.
    place: Vec<usize>,
    /// The vertex at each place.
    at: Vec<usize>,
    /// Vertices visited by the search of this round, by round number.
    seen: Vec<u32>,
    round: u32,
    /// Vertices visited by the last search, in the order visited.
    visited: Vec<usize>,
    stack: Vec<usize>,
}

impl Ranks {
    /// The order given: every vertex once, every edge from an earlier to a later vertex.
    pub(super) fn new(order: &[usize]) -> Self {
        let mut place = vec![0; order.len()];
        for (at, &vertex) in order.iter().enumerate() {
            place[vertex] = at;
        }
        Self {
            place,
            at: order.to_vec(),
            seen: vec![0; order.len()],
            ..Self::default()
        }
    }

    fn next_round(&mut self) -> u32 {
        if self.round == u32::MAX {
            self.seen.fill(0);
            self.round = 0;
        }
        self.round += 1;
        self.visited.clear();
        self.round
    }

    /// Is `a` placed before `b`? When it is not, no path leads from `a` to `b`.
    pub(super) fn before(&self, a: usize, b: usize) -> bool {
        self.place[a] < self.place[b]
    }

    /// The vertices the last search visited: all reachable from where it began.
    pub(super) fn visited(&self) -> &[usize] {
        &self.visited
    }

    /// Is there a path from `from` to `to`? Only the vertices placed before `to` are looked at. Returns the answer
    /// and the steps taken (vertices and edges looked at).
    pub(super) fn reaches(&mut self, outgoing: &Adjacency, from: usize, to: usize) -> (bool, u64) {
        let round = self.next_round();
        if from == to {
            return (true, 1);
        }
        if !self.before(from, to) {
            return (false, 1);
        }
        let limit = self.place[to];
        let mut steps = 1;
        self.seen[from] = round;
        self.visited.push(from);
        self.stack.clear();
        self.stack.push(from);
        while let Some(vertex) = self.stack.pop() {
            steps += 1 + outgoing[vertex].len() as u64;
            for &(next, _) in &outgoing[vertex] {
                if next == to {
                    return (true, steps);
                }
                if self.seen[next] != round && self.place[next] < limit {
                    self.seen[next] = round;
                    self.visited.push(next);
                    self.stack.push(next);
                }
            }
        }
        (false, steps)
    }

    /// The edge `u -> v` has been added to `outgoing` and `incoming`: move the vertices between `v` and `u` so that
    /// `u` is placed before `v` again. The edge must not close a cycle (the caller has asked that no path leads
    /// from `v` to `u`). Returns the steps taken.
    pub(super) fn insert(
        &mut self,
        outgoing: &Adjacency,
        incoming: &[Vec<usize>],
        u: usize,
        v: usize,
    ) -> u64 {
        if self.place[u] < self.place[v] {
            return 1;
        }
        let (low, high) = (self.place[v], self.place[u]);
        let mut steps = 1;

        // Forward from v, over the vertices placed no later than u.
        let round = self.next_round();
        let mut forward = vec![v];
        self.seen[v] = round;
        self.stack.clear();
        self.stack.push(v);
        while let Some(vertex) = self.stack.pop() {
            steps += 1 + outgoing[vertex].len() as u64;
            for &(next, _) in &outgoing[vertex] {
                if self.seen[next] != round && self.place[next] <= high {
                    self.seen[next] = round;
                    forward.push(next);
                    self.stack.push(next);
                }
            }
        }
        // Backward from u, over the vertices placed no earlier than v.
        let mut backward = vec![u];
        self.seen[u] = round;
        self.stack.clear();
        self.stack.push(u);
        while let Some(vertex) = self.stack.pop() {
            steps += 1 + incoming[vertex].len() as u64;
            for &previous in &incoming[vertex] {
                if self.seen[previous] != round && self.place[previous] >= low {
                    self.seen[previous] = round;
                    backward.push(previous);
                    self.stack.push(previous);
                }
            }
        }

        // The places of both sets, in order, are handed out again: the backward set first, then the forward set,
        // each in the order it had.
        backward.sort_unstable_by_key(|&vertex| self.place[vertex]);
        forward.sort_unstable_by_key(|&vertex| self.place[vertex]);
        let mut places: Vec<usize> = backward
            .iter()
            .chain(&forward)
            .map(|&vertex| self.place[vertex])
            .collect();
        places.sort_unstable();
        for (&vertex, &place) in backward.iter().chain(&forward).zip(&places) {
            self.place[vertex] = place;
            self.at[place] = vertex;
        }
        steps + places.len() as u64
    }
}

#[cfg(test)]
#[path = "ranks_tests.rs"]
mod tests;
