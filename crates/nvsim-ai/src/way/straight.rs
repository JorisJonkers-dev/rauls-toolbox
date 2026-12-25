// SPDX-License-Identifier: GPL-3.0-only

//! What a straight line over the ground costs, and a way without the bends that it does not need.

use super::gate::Gate;
use super::weight;
use crate::grounds::{Grounds, On};
use crate::lines::{Point, length, length_over, onto};
use crate::numbers::{ORDINARY, SAME_FLOOR};

/// How many triangles a straight line crosses at most. It ends a line that goes round and round one corner because of the
/// last bit of a number.
const TRIANGLES: u32 = 4096;

/// How near the end of a line has to be to the triangle on which it is: the last bits of its numbers.
const BESIDE: f64 = 1e-6;

/// How much dearer a straight line may be than the bends that it saves: nothing but the last bits of the numbers.
const DEARER: f64 = 1.0 + 1e-9;

/// The places of a way without the bends that it does not need.
///
/// A line that is tight inside its triangles can still bend at a corner in the middle of open ground, because the triangles
/// lie on the wrong side of that corner. So from each place it goes straight to the furthest one that can be seen, as long
/// as that costs no more. Every place is tried twice at most.
pub fn straighten(grounds: &Grounds, from: On, line: Vec<On>) -> Vec<On> {
    let mut kept: Vec<On> = Vec::with_capacity(line.len());
    let (mut start, mut so_far) = (from, 0.0);
    let mut last: Option<On> = None;
    for next in line {
        if let Some(bend) = last {
            let part = cost(grounds, bend, next);
            let straight = straight(grounds, start, next.at);
            if straight.is_some_and(|straight| straight <= (so_far + part) * DEARER) {
                so_far = straight.unwrap_or_default();
            } else {
                kept.push(bend);
                (start, so_far) = (bend, part);
            }
        } else {
            so_far = cost(grounds, start, next);
        }
        last = Some(next);
    }
    kept.extend(last);
    kept
}

/// What a part of a tight line costs. The last bit of a number can hide a line that is there. Then it counts as cheap, and
/// no other line takes its place.
fn cost(grounds: &Grounds, from: On, to: On) -> f64 {
    let line = straight(grounds, from, to.at);
    line.unwrap_or_else(|| length(from.at, to.at) * number(ORDINARY))
}

/// How much a step costs on a line over this triangle. One that runs along a side is on both of its triangles, and the
/// cheaper one counts, as in the search.
fn least_weight(grounds: &Grounds, here: (u32, u16), from: Point, to: Point) -> u64 {
    let (mesh, triangle) = here;
    let beside = (0..3).filter_map(|side| {
        let gate = Gate::new(grounds, mesh, triangle, side)?;
        let next = grounds.behind(mesh, triangle, side.into())?;
        gate.is_beside(from, to).then(|| weight(grounds, next))
    });
    beside.fold(weight(grounds, here), u64::min)
}

#[allow(clippy::cast_precision_loss, reason = "it is a small number")]
const fn number(weight: u64) -> f64 {
    weight as f64
}

/// What it costs to walk from one place to another in a straight line, or nothing when the ground ends on the way, or a
/// body would touch a corner.
fn straight(grounds: &Grounds, from: On, to: Point) -> Option<f64> {
    let (mut here, mut at, mut cost) = ((from.mesh, from.triangle), from.at, 0.0);
    let mut behind = None;
    for _ in 0..TRIANGLES {
        let (mesh, triangle) = here;
        let weight = number(least_weight(grounds, here, from.at, to));
        let there = onto(grounds.corners(mesh, triangle)?, to);
        // Above and below it there can be another floor, and the line goes on then.
        if length_over(there, to) <= BESIDE && (there[2] - to[2]).abs() <= SAME_FLOOR {
            return Some(cost + length(at, to) * weight);
        }
        // A line through a corner can leave over either of two sides. One that is open is enough.
        let (crossing, next) = (0..3).find_map(|side| {
            let next = grounds.behind(mesh, triangle, side.into())?;
            let gate = Gate::new(grounds, mesh, triangle, side)?;
            let is_next = behind != Some(next) && gate.is_crossed(from.at, to);
            let crossing = gate.crossing(from.at, to).filter(|_| is_next)?;
            Some((crossing, next))
        })?;
        cost += length(at, crossing) * weight;
        at = crossing;
        behind = Some(here);
        here = next;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made::Drawn;
    use crate::testing::{grounds, spot};

    const SIDE: f32 = 100.0;

    /// What a straight line costs between two places of a drawing.
    fn line(grounds: &Grounds, from: [f32; 3], to: [f32; 3]) -> Option<f64> {
        let from = grounds.nearest(spot(9, from)).unwrap();
        straight(grounds, from, crate::lines::point(to))
    }

    #[test]
    fn a_straight_line_costs_its_length_by_the_ground() {
        let drawn = Drawn::squares(&["..", "~*"], SIDE, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        let costs = [
            ([50.0, 150.0, 0.0], [150.0, 150.0, 0.0], 400.0),
            (
                [50.0, 40.0, 0.0],
                [150.0, 40.0, 0.0],
                50.0 * 16.0 + 50.0 * 3.0,
            ),
            ([50.0, 40.0, 0.0], [60.0, 40.0, 0.0], 160.0),
            ([60.0, 40.0, 0.0], [60.0, 40.0, 0.0], 0.0),
        ];
        for (from, to, expected) in costs {
            for (from, to) in [(from, to), (to, from)] {
                let cost = line(&grounds, from, to).unwrap();
                assert!((cost - expected).abs() < 1e-6, "{from:?} {to:?} {cost}");
            }
        }
        // Along the side between the two kinds, the cheaper one counts, whoever comes from where.
        let along = line(&grounds, [100.0, 100.0, 0.0], [200.0, 100.0, 0.0]).unwrap();
        assert!((along - 300.0).abs() < 1e-6, "{along}");
        // Right through the corner in the middle.
        for (from, to) in [([10.0; 2], [190.0; 2]), ([10.0, 190.0], [190.0, 10.0])] {
            let at = |[x, y]: [f32; 2]| [x, y, 0.0];
            assert!(line(&grounds, at(from), at(to)).is_some(), "{from:?}");
            assert!(line(&grounds, at(to), at(from)).is_some(), "{to:?}");
        }
    }

    #[test]
    fn a_line_ends_where_the_ground_does_and_keeps_away_from_corners() {
        let drawn = Drawn::squares(&["...", ".#."], SIDE, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        let south = [50.0, 50.0, 0.0];
        assert_eq!(line(&grounds, south, [250.0, 50.0, 0.0]), None);
        assert_eq!(line(&grounds, south, [50.0, -50.0, 0.0]), None);
        // The corner of the hole is at 100 along both.
        assert!(line(&grounds, [0.0, 117.0, 0.0], [299.0, 117.0, 0.0]).is_none());
        assert!(line(&grounds, [0.0, 119.0, 0.0], [299.0, 119.0, 0.0]).is_some());
    }

    #[test]
    fn a_line_does_not_end_on_another_floor() {
        let low = Drawn::squares(&["..."], SIDE, [0.0; 3]);
        let high = Drawn::squares(&["."], SIDE, [200.0, 0.0, 300.0]);
        let grounds = grounds(&[(1, 9, &low), (2, 9, &high)], &[]);
        let from = [50.0, 50.0, 0.0];
        assert!(line(&grounds, from, [250.0, 50.0, 0.0]).is_some());
        assert_eq!(line(&grounds, from, [250.0, 50.0, 300.0]), None);
        // A stage that is not a storey high is another floor too. Only at the border of two meshes heights differ a little.
        assert_eq!(line(&grounds, from, [250.0, 50.0, 60.0]), None);
        assert!(line(&grounds, from, [250.0, 50.0, 10.0]).is_some());
    }

    #[test]
    fn bends_that_nothing_needs_go_and_one_round_a_corner_stays() {
        let drawn = Drawn::squares(&["....", "....", ".##.", "...."], SIDE, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        let on = |x, y| grounds.nearest(spot(9, [x, y, 0.0])).unwrap();
        let line = |places: &[On]| straighten(&grounds, on(10.0, 370.0), places.to_vec());
        let open = [on(100.0, 300.0), on(200.0, 250.0), on(390.0, 370.0)];
        assert_eq!(line(&open), open[2..]);
        let round = [
            on(100.0, 300.0),
            on(76.0, 224.0),
            on(76.0, 90.0),
            on(150.0, 50.0),
        ];
        assert_eq!(line(&round), round[2..]);
        assert_eq!(line(&[]), []);
    }

    #[test]
    fn a_straight_line_is_not_taken_when_it_costs_more() {
        let drawn = Drawn::squares(&["...", ".~."], SIDE, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        let on = |x, y| grounds.nearest(spot(9, [x, y, 0.0])).unwrap();
        let round = vec![on(100.0, 100.0), on(200.0, 100.0), on(290.0, 50.0)];
        assert_eq!(straighten(&grounds, on(10.0, 50.0), round.clone()), round);
    }
}
