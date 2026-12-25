// SPDX-License-Identifier: GPL-3.0-only

//! The shortest line through a row of gates.

use crate::lines::{Point, turn};

/// An end of a gate, and the number of the gate.
pub type End = (Point, usize);

/// The places at which the shortest line from `from` to `to` bends, as seen from above, each with the number of the gate at
/// whose end it is. The line goes through every gate, in their order. A gate is its left end and its right end.
///
/// From the last bend one sees through the gates like into a funnel: a ray to the left end and one to the right end of what
/// all of them leave open. Each gate makes the funnel narrower. When an end of a gate lies beyond the ray on the other side,
/// the line has to bend there, round the end to which that ray goes, and a new funnel begins at that end.
pub fn tight(from: Point, gates: &[[Point; 2]], to: Point) -> Vec<End> {
    let mut line: Vec<End> = Vec::new();
    let (mut bend, mut number) = (from, 0);
    let (mut left, mut right): (End, End) = ((from, 0), (from, 0));
    while number <= gates.len() {
        // The goal is the last gate, and both of its ends are one.
        let [next_left, next_right] = gates.get(number).copied().unwrap_or([to; 2]);
        let round = if narrows(bend, right.0, next_right, 1.0) {
            if is_past(bend, right.0, left.0, next_right, 1.0) {
                Some(left)
            } else {
                right = (next_right, number);
                None
            }
        } else {
            None
        };
        let round = round.or_else(|| {
            if !narrows(bend, left.0, next_left, -1.0) {
                return None;
            }
            if is_past(bend, left.0, right.0, next_left, -1.0) {
                return Some(right);
            }
            left = (next_left, number);
            None
        });
        if let Some((end, its_number)) = round {
            line.push((end, its_number));
            bend = end;
            left = (end, its_number);
            right = left;
            number = its_number;
        }
        number += 1;
    }
    let mut before = from;
    line.retain(|(at, _)| !is_same(*at, std::mem::replace(&mut before, *at)) && !is_same(*at, to));
    line
}

/// Whether the next end on the side of `ray` makes the funnel narrower, or leaves it as it is. `side` is 1 for the right
/// ray, which narrows to the left, and -1 for the left one.
fn narrows(bend: Point, ray: Point, next: Point, side: f64) -> bool {
    is_same(bend, ray) || turn(bend, ray, next) * side >= 0.0
}

/// Whether the next end on the side of `ray` lies on or beyond the `other` ray. A funnel that has just begun has no rays
/// yet, and nothing is beyond them.
fn is_past(bend: Point, ray: Point, other: Point, next: Point, side: f64) -> bool {
    !is_same(bend, ray) && turn(bend, other, next) * side >= 0.0
}

fn is_same(a: Point, b: Point) -> bool {
    a.map(f64::to_bits) == b.map(f64::to_bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f64, y: f64) -> Point {
        [x, y, 0.0]
    }

    /// The line from the origin to the north, through gates that reach from one X to another at Y 10, 20 and so on.
    fn north(gates: &[[f64; 2]], to: Point) -> Vec<Point> {
        let gates = (1..).zip(gates).map(|(row, [left, right])| {
            let y = f64::from(row) * 10.0;
            [at(*left, y), at(*right, y)]
        });
        places(at(0.0, 0.0), &gates.collect::<Vec<_>>(), to)
    }

    /// Where the line bends. The goal is not one of the places.
    fn places(from: Point, gates: &[[Point; 2]], to: Point) -> Vec<Point> {
        tight(from, gates, to)
            .into_iter()
            .map(|(at, _)| at)
            .collect()
    }

    #[test]
    fn a_line_that_nothing_bends_is_straight() {
        let goal = at(3.0, 40.0);
        assert_eq!(north(&[[-5.0, 5.0]; 3], goal), [[0.0; 3]; 0]);
        assert_eq!(north(&[], goal), [[0.0; 3]; 0]);
        // It may touch an end.
        let goal = at(0.0, 30.0);
        let line = north(&[[0.0, 9.0], [-9.0, 0.0]], goal);
        assert!(line.iter().all(|at| at[0] == 0.0), "{line:?}");
    }

    #[test]
    fn a_line_bends_round_the_ends_that_are_in_its_way() {
        let goal = at(0.0, 40.0);
        let right = at(4.0, 20.0);
        assert_eq!(
            north(&[[-5.0, 50.0], [4.0, 50.0], [-5.0, 50.0]], goal),
            [right]
        );
        let left = at(-4.0, 20.0);
        assert_eq!(
            north(&[[-50.0, 5.0], [-50.0, -4.0], [-50.0, 5.0]], goal),
            [left]
        );
        assert_eq!(
            north(&[[4.0, 50.0], [-50.0, -4.0], [4.0, 50.0]], goal),
            [at(4.0, 10.0), at(-4.0, 20.0), at(4.0, 30.0)]
        );
        // The first bend is seen only from far behind it.
        let far = [[2.0, 50.0], [-50.0, 50.0], [-50.0, 50.0], [-50.0, 50.0]];
        let goal = at(-20.0, 50.0);
        assert_eq!(north(&far, goal), [at(2.0, 10.0)]);
    }

    #[test]
    fn a_gate_without_a_width_is_a_place_of_the_line() {
        let goal = at(0.0, 30.0);
        let narrow = [[7.0, 7.0], [7.0, 7.0]];
        assert_eq!(north(&narrow, goal), [at(7.0, 10.0), at(7.0, 20.0)]);
    }

    #[test]
    fn gates_that_share_an_end_are_gone_round_at_it() {
        // A fan of gates round one corner, from the south to the north of it.
        let corner = at(-1.0, 10.0);
        let gates = [
            [corner, at(9.0, 0.0)],
            [corner, at(9.0, 10.0)],
            [corner, at(9.0, 20.0)],
        ];
        let goal = at(-9.0, 12.0);
        assert_eq!(tight(at(-9.0, 8.0), &gates, goal), [(corner, 1)]);
        // Somebody who stands on the corner already goes on from there.
        assert_eq!(tight(corner, &gates, goal), []);
        assert_eq!(tight(corner, &gates, corner), []);
    }
}
