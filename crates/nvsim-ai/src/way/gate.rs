// SPDX-License-Identifier: GPL-3.0-only

//! [`Gate`]: where a side of a triangle can be crossed.

use crate::grounds::Grounds;
use crate::lines::{Point, between, length_over, turn};
use crate::numbers::{BODY, KEPT_FROM_A_CORNER};

/// How much a line may be beside a gate and still go through it. A bend of a line lies on the end of a gate, up to the last
/// bit of a number.
const BESIDE: f64 = 1e-6;

/// A side of a triangle, for somebody who leaves the triangle over it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gate {
    /// The end of the side that is on the left.
    left: Point,
    /// The one on the right.
    right: Point,
    /// Between which shares of the side a way crosses it, counted from the left. Both are one when there is no room.
    open: [f64; 2],
    /// Between which shares a body can still pass.
    passable: [f64; 2],
}

impl Gate {
    /// The gate over this side. Nothing for a triangle that is not there.
    ///
    /// A way bends [`KEPT_FROM_A_CORNER`] away from an end at which the ground ends, and passes over any other. A side that
    /// has no room for that is crossed in one place, as far from both as it goes. A straight line can come a little nearer
    /// to such an end, as near as a [`BODY`] is wide.
    pub fn new(grounds: &Grounds, mesh: u32, triangle: u16, side: u8) -> Option<Self> {
        let corners = grounds.corners(mesh, triangle)?;
        let edges = grounds.edges(mesh, triangle)?;
        let numbers = [side % 3, (side + 1) % 3].map(usize::from);
        let ends = numbers.map(|number| (corners[number], edges[number]));
        let [a, b, c] = corners;
        // Which end is on which side is counted, so it does not matter which way round the corners go.
        let [(right, ends_right), (left, ends_left)] = if turn(a, b, c) >= 0.0 {
            ends
        } else {
            [ends[1], ends[0]]
        };
        let long = length_over(left, right);
        let ends = [ends_left, ends_right];
        Some(Self {
            left,
            right,
            open: open(long, ends, KEPT_FROM_A_CORNER),
            passable: open(long, ends, BODY),
        })
    }

    /// Its left end and its right end.
    pub fn ends(&self) -> [Point; 2] {
        self.open.map(|share| self.at(share))
    }

    /// Where a way can cross it: at its two ends and in the middle, or in the one place that it has.
    pub fn crossings(&self) -> impl Iterator<Item = Point> {
        let [left, right] = self.open;
        let shares = [left, f64::midpoint(left, right), right];
        let count = if left < right { 3 } else { 1 };
        let gate = *self;
        shares
            .into_iter()
            .take(count)
            .map(move |share| gate.at(share))
    }

    fn at(&self, share: f64) -> Point {
        between(self.left, self.right, share)
    }

    /// Whether the line from `from` to `to` runs along this side.
    pub fn is_beside(&self, from: Point, to: Point) -> bool {
        let area = BESIDE * length_over(from, to);
        [self.left, self.right]
            .iter()
            .all(|end| turn(from, to, *end).abs() <= area)
    }

    /// Whether the line from `from` to `to` leaves the triangle over this side, when it goes on for ever.
    pub fn is_crossed(&self, from: Point, to: Point) -> bool {
        let [left, right] = [self.left, self.right].map(|end| turn(from, to, end));
        left >= 0.0 && right <= 0.0 && left > right
    }

    /// Where that line crosses it, when a body can cross it there.
    pub fn crossing(&self, from: Point, to: Point) -> Option<Point> {
        let [left, right] = [self.left, self.right].map(|end| turn(from, to, end));
        let share = left / (left - right);
        let beside = BESIDE / length_over(self.left, self.right);
        let [low, high] = self.passable;
        (share >= low - beside && share <= high + beside).then(|| self.at(share))
    }
}

/// Between which shares of a side of this length one keeps so far away from the ends at which the ground ends.
fn open(long: f64, ends: [bool; 2], away: f64) -> [f64; 2] {
    let [left, right] = ends.map(|ends| if ends { away } else { 0.0 });
    let kept = left + right;
    if long > kept {
        [left / long, 1.0 - right / long]
    } else if kept > 0.0 {
        [left / kept; 2]
    } else {
        [0.5; 2]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made::Drawn;
    use crate::testing::grounds;

    /// The gates of a square of this size. Its first triangle has the corners to the south and west, to the south and east,
    /// and to the north and east. The ground ends at its first two sides.
    fn gate(size: f32, number: u8) -> Gate {
        let drawn = Drawn::squares(&["."], size, [0.0; 3]);
        Gate::new(&grounds(&[(1, 9, &drawn)], &[]), 0, 0, number).unwrap()
    }

    #[test]
    fn a_gate_is_seen_from_inside_and_keeps_a_body_off_the_corners() {
        let east = gate(100.0, 1);
        assert_eq!(east.ends(), [[100.0, 76.0, 0.0], [100.0, 24.0, 0.0]]);
        let crossings: Vec<_> = east.crossings().map(|at| at[1]).collect();
        assert_eq!(crossings, [76.0, 50.0, 24.0]);
        let narrow = gate(40.0, 1);
        assert_eq!(narrow.ends(), [[40.0, 20.0, 0.0]; 2]);
        assert_eq!(narrow.crossings().count(), 1);
    }

    #[test]
    fn it_does_not_matter_which_way_the_corners_go() {
        let mut drawn = Drawn::squares(&["."], 100.0, [0.0; 3]);
        for triangle in &mut drawn.triangles {
            triangle.corners.reverse();
            triangle.edges = [-1; 3];
        }
        drawn.join_sides();
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        // Now the east is behind the first side.
        assert_eq!(Gate::new(&grounds, 0, 0, 0), Some(gate(100.0, 1)));
        assert_eq!(Gate::new(&grounds, 0, 7, 0), None);
    }

    #[test]
    fn a_corner_in_the_middle_of_the_ground_is_no_obstacle() {
        let drawn = Drawn::squares(&["..", ".."], 100.0, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        let [first, _] = drawn.at(0, 0);
        // To the east of the first square, from the wall in the south to the middle of the room.
        let gate = Gate::new(&grounds, 0, first, 1).unwrap();
        assert_eq!(gate.ends(), [[100.0, 100.0, 0.0], [100.0, 24.0, 0.0]]);
        let small = Drawn::squares(&["..", ".."], 20.0, [0.0; 3]);
        let grounds = crate::testing::grounds(&[(1, 9, &small)], &[]);
        let gate = Gate::new(&grounds, 0, first, 1).unwrap();
        assert_eq!(gate.ends(), [[20.0, 20.0, 0.0]; 2], "as far as it goes");
    }

    #[test]
    fn a_line_crosses_a_gate_from_inside_and_only_where_there_is_room() {
        let (gate, from) = (gate(100.0, 1), [40.0, 30.0, 0.0]);
        let east = |y| [200.0, y, 0.0];
        assert!(gate.is_crossed(from, east(30.0)));
        assert_eq!(gate.crossing(from, east(30.0)), Some([100.0, 30.0, 0.0]));
        assert_eq!(gate.crossing(from, east(-10.0)), None, "too near the end");
        // A straight line comes nearer than a bend, and no nearer than the body is wide.
        let near = |y| gate.crossing([0.0, y, 0.0], [200.0, y, 0.0]).is_some();
        assert_eq!(
            [17.9, 18.0, 82.0, 82.1].map(near),
            [false, true, true, false]
        );
        assert!(!gate.is_crossed(from, [-200.0, 30.0, 0.0]), "it goes west");
        assert!(!gate.is_crossed(from, [40.0, 90.0, 0.0]), "it goes beside");
        assert!(
            !gate.is_crossed([100.0, 0.0, 0.0], [100.0, 9.0, 0.0]),
            "it goes along"
        );
    }

    #[test]
    fn a_line_is_beside_a_gate_only_where_it_runs_along_its_side() {
        let gate = gate(100.0, 1);
        // The east side runs from [100, 0] to [100, 100]. A line along it is beside it, and one that passes half a unit
        // away is not, however long it is.
        let along = |x| gate.is_beside([x, 0.0, 0.0], [x, 100.0, 0.0]);
        assert!(along(100.0));
        assert!(!along(100.5), "half a unit east of the side");
        assert!(!along(99.5), "half a unit west of the side");
    }
}
