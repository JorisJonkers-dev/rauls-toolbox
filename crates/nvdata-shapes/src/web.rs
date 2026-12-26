// SPDX-License-Identifier: GPL-3.0-only
//! How far each cell of a plant is from the ground, along the plant, and which cells of the same way belong together.
//!
//! A row of the picture is not a good step along a blade: one that hangs over goes down again. So the steps go by the way
//! that something would crawl from the ground. All cells between two such ways that touch each other are a [`Node`]. A blade is
//! then a row of nodes, a fork is a node with two above it, and the end of a blade is a node with none.

use crate::mask::{ACROSS, BESIDE, Mask, NONE, Pieces};
use crate::vector::{Flat, number, plus, times};

/// Cells of one step along the plant that touch each other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    /// Which step from the ground it is.
    pub step: u32,
    /// How many cells it has.
    pub cells: usize,
    /// The middle of its cells.
    pub middle: Flat,
    /// One of its cells.
    pub cell: usize,
}

/// The nodes of a mask and what touches what.
#[derive(Debug)]
pub struct Web {
    /// How long a step is, in cells.
    pub step: f64,
    /// For each cell the way from the ground, in fifths of a cell. That of an empty cell is [`NONE`].
    pub far: Vec<u32>,
    /// For each cell the number of its node or [`NONE`].
    pub of: Vec<u32>,
    pub nodes: Vec<Node>,
    /// The nodes of the next step that touch a node, each with how many pairs of cells touch.
    pub above: Vec<Vec<(usize, u32)>>,
    /// The same with those of the step before.
    pub below: Vec<Vec<(usize, u32)>>,
}

/// What stands within this share of the height above the lowest cell stands on the ground.
const GROUND: f64 = 0.08;

/// The lowest row of a mask that has a cell, and the highest.
pub fn rows(mask: &Mask) -> [i32; 2] {
    let first = mask.filled().next().map_or(0, |cell| mask.place(cell)[1]);
    let last = mask.cells.iter().rposition(|filled| *filled);
    [last.map_or(0, |cell| mask.place(cell)[1]), first]
}

/// The first row that counts as ground.
pub fn ground(mask: &Mask) -> i32 {
    let [lowest, highest] = rows(mask);
    lowest - crate::vector::whole(f64::from(lowest - highest) * GROUND)
}

impl Web {
    /// The nodes of a mask.
    pub fn of(mask: &Mask, pieces: &Pieces) -> Self {
        let cells = u32::try_from((mask.wide.max(mask.high) / 64).max(3)).unwrap_or(3);
        let step = cells * BESIDE;
        let far = from_ground(mask, pieces);
        let (of, nodes) = nodes(mask, &far, step);
        let mut pairs = Vec::new();
        for cell in mask.filled() {
            let own = of[cell];
            for (other, _) in mask.around(cell) {
                if far[other] / step == far[cell] / step + 1 {
                    pairs.push((own, of[other]));
                }
            }
        }
        pairs.sort_unstable();
        let mut above = vec![Vec::new(); nodes.len()];
        let mut below = above.clone();
        for same in pairs.chunk_by(|one, other| one == other) {
            let (low, high) = (same[0].0 as usize, same[0].1 as usize);
            let touching = u32::try_from(same.len()).unwrap_or(u32::MAX);
            above[low].push((high, touching));
            below[high].push((low, touching));
        }
        Self {
            step: f64::from(cells),
            far,
            of,
            nodes,
            above,
            below,
        }
    }

    /// How wide the plant is at a node, in cells.
    pub fn width(&self, node: usize) -> f64 {
        number(self.nodes[node].cells) / self.step
    }
}

/// The way along the plant from the ground to each cell.
fn from_ground(mask: &Mask, pieces: &Pieces) -> Vec<u32> {
    let mut far = vec![NONE; mask.cells.len()];
    let ground = ground(mask);
    let [lowest, _] = rows(mask);
    let height = |y: i32| (lowest - y).unsigned_abs() * BESIDE;
    let is_foot = |cell: &usize| {
        let [x, y] = mask.place(*cell);
        let last = pieces.all[pieces.of[*cell] as usize].to[1];
        if last >= ground {
            y >= ground && !mask.is_filled(x, y + 1)
        } else {
            y == last
        }
    };
    let feet = (0..mask.cells.len()).rev().filter(|cell| mask.cells[*cell]);
    // The rows come from below, so the ways of the feet only grow.
    let mut feet = feet.filter(is_foot).peekable();
    // A list for each way modulo 8, because no step is longer than 7.
    let mut next: [Vec<usize>; 8] = Default::default();
    let mut waiting = 0;
    let mut way = 0;
    loop {
        if waiting == 0 {
            let Some(cell) = feet.peek() else { break };
            way = way.max(height(mask.place(*cell)[1]));
        }
        while let Some(cell) = feet.next_if(|cell| height(mask.place(*cell)[1]) <= way) {
            if far[cell] > way {
                far[cell] = way;
                next[way as usize % 8].push(cell);
                waiting += 1;
            }
        }
        for cell in std::mem::take(&mut next[way as usize % 8]) {
            waiting -= 1;
            if far[cell] != way {
                continue;
            }
            for (other, long) in mask.around(cell) {
                debug_assert!(long <= ACROSS);
                if way + long < far[other] {
                    far[other] = way + long;
                    next[(way + long) as usize % 8].push(other);
                    waiting += 1;
                }
            }
        }
        way += 1;
    }
    far
}

fn nodes(mask: &Mask, far: &[u32], step: u32) -> (Vec<u32>, Vec<Node>) {
    let mut of = vec![NONE; far.len()];
    let mut nodes = Vec::new();
    let mut next = Vec::new();
    for first in mask.filled() {
        if of[first] != NONE {
            continue;
        }
        let own = u32::try_from(nodes.len()).unwrap_or(NONE);
        let mut node = Node {
            step: far[first] / step,
            cells: 0,
            middle: [0.0; 2],
            cell: first,
        };
        of[first] = own;
        next.push(first);
        while let Some(cell) = next.pop() {
            node.cells += 1;
            node.middle = plus(node.middle, mask.middle(cell));
            for (other, _) in mask.around(cell) {
                if of[other] == NONE && far[other] / step == node.step {
                    of[other] = own;
                    next.push(other);
                }
            }
        }
        node.middle = times(node.middle, 1.0 / number(node.cells));
        nodes.push(node);
    }
    (of, nodes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mask::FINEST;
    use crate::tests::made::Sheet;

    fn web(is_seen: impl Fn(u32, u32) -> bool) -> (Mask, Web) {
        let sheet = Sheet::from(192, 192, is_seen);
        let mask = Mask::of(&sheet.picture(), [1.0, 1.0], FINEST).unwrap();
        let web = Web::of(&mask, &mask.pieces(true));
        (mask, web)
    }

    #[test]
    fn the_way_goes_along_the_plant_and_not_by_the_height() {
        // A stem of 10 cells, a bar to the right on top of it, and an end that hangs down from the bar.
        let (mask, web) = web(|x, y| {
            let stem = (20..30).contains(&x) && y >= 32;
            let bar = (20..100).contains(&x) && (32..42).contains(&y);
            let end = (90..100).contains(&x) && (32..132).contains(&y);
            stem || bar || end
        });
        let far = |x, y| web.far[mask.at(x, y).unwrap()] / BESIDE;
        assert_eq!([far(25, 191), far(25, 91)], [0, 100]);
        // Up along the stem, across, and down again. The corners are cut.
        assert!((240..320).contains(&far(95, 131)), "{}", far(95, 131));
        assert!(far(95, 131) > far(95, 60));
        let ends: Vec<_> = (0..web.nodes.len())
            .filter(|node| web.above[*node].is_empty())
            .collect();
        assert!(
            ends.iter()
                .any(|node| web.nodes[*node].middle[1] > 125.0 && web.nodes[*node].middle[0] > 90.0)
        );
        assert!(ends.iter().all(|node| web.nodes[*node].middle[1] < 132.0));
    }

    #[test]
    fn a_fork_is_a_node_with_two_above_it() {
        let (_, web) = web(|x, y| {
            let stem = y >= 100 && (90..100).contains(&x);
            let fork = (90..100).contains(&y) && (60..130).contains(&x);
            let arms = y < 100 && ((60..70).contains(&x) || (120..130).contains(&x));
            stem || fork || arms
        });
        let forks = web.above.iter().filter(|above| above.len() == 2).count();
        assert_eq!(forks, 1);
        let ends = web.above.iter().filter(|above| above.is_empty()).count();
        let feet = web.below.iter().filter(|below| below.is_empty()).count();
        assert_eq!([feet, ends], [1, 2]);
    }

    #[test]
    fn what_floats_starts_with_its_height_above_the_ground() {
        let (mask, web) = web(|x, y| x < 10 || ((50..70).contains(&x) && (40..60).contains(&y)));
        let far = |x, y| web.far[mask.at(x, y).unwrap()] / BESIDE;
        assert_eq!([far(60, 59), far(60, 40)], [132, 151]);
        assert_eq!(web.far[mask.at(30, 30).unwrap()], NONE);
    }

    #[test]
    fn a_node_is_as_wide_as_the_plant_there() {
        let (_, web) = web(|x, _| (40..61).contains(&x));
        let middle = (0..web.nodes.len()).find(|node| web.nodes[*node].step == 20);
        let node = middle.unwrap();
        assert!((web.width(node) - 21.0).abs() < 1e-9);
        assert!((web.nodes[node].middle[0] - 50.5).abs() < 1e-9);
    }
}
