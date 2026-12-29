// SPDX-License-Identifier: GPL-3.0-only

//! From metres with the axes of the town to the units and the axes of a plugin. Nothing else knows both.
//!
//! A plugin has X to the east, Y to the north and Z upwards, and 70 units are a metre: the claims C3 to C5 of
//! `specs/records/placed-reference.md`, and the same numbers as in `nvengine_world::axes`.

use std::f64::consts::{FRAC_PI_2, PI};

use super::shape::Turn;

/// How many units a metre has.
pub(super) const UNITS: f32 = 70.0;

/// A place or a way.
pub(super) fn to_plugin(at: [f32; 3]) -> [f32; 3] {
    direction(at).map(|part| part * UNITS)
}

/// A direction, whose length stays.
pub(super) fn direction([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x, -z, y]
}

/// The three angles of a reference for a turn of the town.
///
/// A plugin turns a thing clockwise about the axes of the world: about Z first, then about Y, last about X (the claims C6 to
/// C10 there). In the axes of the town that is a turn about Y, then about Z, then about X.
pub(super) fn angles(turn: [f32; 3]) -> [f32; 3] {
    if turn[0] == 0.0 && turn[2] == 0.0 {
        return [0.0, 0.0, -turn[1]];
    }
    let turn = Turn::new(turn);
    let [right, up, back] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        .map(|axis| turn.of(axis).map(f64::from));
    let aside = (-up[0]).clamp(-1.0, 1.0);
    let about_x = angle(up[2], up[1]);
    let about_z = angle(aside, (1.0 - aside * aside).sqrt());
    let about_y = angle(back[0], right[0]);
    #[allow(clippy::cast_possible_truncation, reason = "less exact is enough")]
    [-about_x, about_z, -about_y].map(|angle| angle as f32)
}

/// The angle whose tangent is `y` through `x`, in the right quarter, with the same bits on every system.
fn angle(y: f64, x: f64) -> f64 {
    let (high, wide) = (y.abs(), x.abs());
    let long = high.max(wide);
    if long < 1e-12 {
        return 0.0;
    }
    let mut tangent = high.min(wide) / long;
    // Three times half of the angle, and then the series needs few terms.
    for _ in 0..3 {
        tangent /= 1.0 + (1.0 + tangent * tangent).sqrt();
    }
    let square = tangent * tangent;
    let series = [15.0, 13.0, 11.0, 9.0, 7.0, 5.0, 3.0, 1.0];
    let sum = series
        .into_iter()
        .fold(0.0, |sum, odd| 1.0 / odd - square * sum);
    let near = 8.0 * tangent * sum;
    let first = if high > wide { FRAC_PI_2 - near } else { near };
    let half = if x < 0.0 { PI - first } else { first };
    if y < 0.0 { -half } else { half }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_angle_is_that_of_the_standard_library() {
        for y in -6_i8..=6 {
            for x in -6_i8..=6 {
                let [y, x] = [y, x].map(|n| f64::from(n) * 0.37);
                assert!((angle(y, x) - y.atan2(x)).abs() < 1e-9, "{y} {x}");
            }
        }
    }

    /// The rule of `nvengine_world::axes::turn_to_bevy`: about Y, then Z, then X of the town, each the way that a plugin has.
    fn by_the_plugin([x, y, z]: [f32; 3], point: [f32; 3]) -> [f32; 3] {
        let first = Turn::new([0.0, -z, 0.0]).of(point);
        let second = Turn::new([0.0, 0.0, y]).of(first);
        Turn::new([-x, 0.0, 0.0]).of(second)
    }

    #[test]
    fn the_angles_of_a_plugin_give_the_same_turn() {
        let turns = [
            [0.0, 0.7, 0.0],
            [0.3, 0.0, 0.0],
            [0.0, 0.0, -0.4],
            [0.31, 2.2, -0.17],
            [-1.2, -2.9, 0.8],
        ];
        for turn in turns {
            for point in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.3, -0.2, 0.9]] {
                let there = by_the_plugin(angles(turn), point);
                for (a, b) in there.into_iter().zip(Turn::new(turn).of(point)) {
                    assert!((a - b).abs() < 1e-5, "{turn:?}: {a} and {b}");
                }
            }
        }
    }
}
