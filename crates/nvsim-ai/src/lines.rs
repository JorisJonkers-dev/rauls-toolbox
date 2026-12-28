// SPDX-License-Identifier: GPL-3.0-only

//! Lengths, triangles and directions.
//!
//! Everything here is made of `+`, `-`, `×`, `÷` and `√` over `f64`. Every system rounds these five in the same way, so
//! the results are the same bits on all of them. The sine and its like of the standard library are not.

/// A place.
pub type Point = [f64; 3];

/// A place of a file or of a store, to count with.
#[must_use]
pub fn point(at: [f32; 3]) -> Point {
    at.map(f64::from)
}

/// The nearest place that a store can hold.
#[must_use]
pub fn stored(at: Point) -> [f32; 3] {
    #[allow(clippy::cast_possible_truncation, reason = "the nearest is wanted")]
    at.map(|number| number as f32)
}

/// How far it is, over the ground and up.
#[must_use]
pub fn length(from: Point, to: Point) -> f64 {
    let [x, y, z] = [0, 1, 2].map(|axis| to[axis] - from[axis]);
    (x * x + y * y + z * z).sqrt()
}

/// How far it is as seen from above.
#[must_use]
pub fn length_over(from: Point, to: Point) -> f64 {
    let [x, y] = [0, 1].map(|axis| to[axis] - from[axis]);
    (x * x + y * y).sqrt()
}

/// An angle of a file in radians, which counts clockwise from +Y, in steps of which a whole turn has 65,536: how a `Look`
/// of `nvsim-actors` counts. No number is no turn.
#[must_use]
pub fn turned(radians: f32) -> u16 {
    let turns = f64::from(radians) / std::f64::consts::TAU;
    let part = (turns - turns.floor()) * 65_536.0;
    // A part that is rounded up to a whole turn is none, and so is a number that is none.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is a whole number from 0 to 65,536"
    )]
    let steps = part.round() as u32;
    u16::try_from(steps % 65_536).unwrap_or(0)
}

/// Which way this is as seen from above: clockwise from +Y, in steps of which a whole turn has 65,536. The arc tangent of
/// the standard library may differ from system to system, so this one is made of the four rules and `√`.
#[must_use]
pub fn heading(x: f64, y: f64) -> u16 {
    let (low, high) = (x.abs().min(y.abs()), x.abs().max(y.abs()));
    if high == 0.0 || !high.is_finite() {
        return 0;
    }
    // Half of an angle twice over: then it is so small that five parts of the row are enough.
    let half = |tangent: f64| tangent / (1.0 + (1.0 + tangent * tangent).sqrt());
    let small = half(half(low / high));
    let square = small * small;
    let row = [1.0 / 9.0, -1.0 / 7.0, 1.0 / 5.0, -1.0 / 3.0, 1.0];
    let angle = small * row.iter().fold(0.0, |sum, part| sum * square + part);
    let steps = angle * 4.0 * 65_536.0 / std::f64::consts::TAU;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is between 0 and an eighth of a turn"
    )]
    let steps = steps.round() as u16;
    // From the nearer axis to the right quarter.
    let quarter = 0x4000_u16;
    let from_y = if x.abs() > y.abs() {
        quarter - steps
    } else {
        steps
    };
    match (x < 0.0, y < 0.0) {
        (false, false) => from_y,
        (false, true) => 0x8000 - from_y,
        (true, true) => 0x8000 + from_y,
        (true, false) => from_y.wrapping_neg(),
    }
}

/// The place on the line from `a` to `b` that is this share of it away from `a`.
#[must_use]
pub fn between(a: Point, b: Point, share: f64) -> Point {
    [0, 1, 2].map(|axis| a[axis] + (b[axis] - a[axis]) * share)
}

/// Seen from above and looking from `from` to `a`: more than 0 when `b` is to the left, less than 0 when it is to the
/// right, and 0 when it is straight ahead or behind. It is twice the area between them.
#[must_use]
pub fn turn(from: Point, a: Point, b: Point) -> f64 {
    (a[0] - from[0]) * (b[1] - from[1]) - (a[1] - from[1]) * (b[0] - from[0])
}

/// The place of a triangle that is nearest to `at` as seen from above, with the height of the triangle there.
#[must_use]
pub fn onto(corners: [Point; 3], at: Point) -> Point {
    let [a, b, c] = corners;
    let area = turn(a, b, c);
    if area != 0.0 {
        let share = |from: Point, to: Point| turn(from, to, at) / area;
        let [of_c, of_a, of_b] = [share(a, b), share(b, c), share(c, a)];
        if of_a >= 0.0 && of_b >= 0.0 && of_c >= 0.0 {
            let z = a[2] * of_a + b[2] * of_b + c[2] * of_c;
            return [at[0], at[1], z];
        }
    }
    let sides = [(a, b), (b, c), (c, a)].map(|(from, to)| onto_side(from, to, at));
    let nearer = |one: Point, other: Point| {
        if length_over(other, at) < length_over(one, at) {
            other
        } else {
            one
        }
    };
    let [first, second, third] = sides;
    nearer(nearer(first, second), third)
}

/// The place of the line from `a` to `b` that is nearest to `at` as seen from above.
fn onto_side(a: Point, b: Point, at: Point) -> Point {
    let way = [b[0] - a[0], b[1] - a[1]];
    let square = way[0] * way[0] + way[1] * way[1];
    if square == 0.0 {
        return a;
    }
    let along = (at[0] - a[0]) * way[0] + (at[1] - a[1]) * way[1];
    between(a, b, (along / square).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORNERS: [Point; 3] = [[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 50.0]];

    #[test]
    fn a_place_above_a_triangle_falls_onto_it_and_one_beside_it_goes_to_its_side() {
        for (at, onto_it) in [
            ([10.0, 50.0, 900.0], [10.0, 50.0, 25.0]),
            ([30.0, -7.0, 0.0], [30.0, 0.0, 0.0]),
            ([-9.0, -9.0, 0.0], [0.0, 0.0, 0.0]),
            ([100.0, 100.0, 0.0], [50.0, 50.0, 25.0]),
            ([0.0, 0.0, 7.0], [0.0, 0.0, 0.0]),
        ] {
            assert_eq!(onto(CORNERS, at), onto_it, "{at:?}");
            // It does not matter which way round the corners go.
            let [a, b, c] = CORNERS;
            assert_eq!(onto([c, b, a], at), onto_it, "{at:?}");
        }
    }

    #[test]
    fn a_triangle_without_an_area_is_its_sides() {
        let flat = [[0.0; 3], [10.0, 0.0, 0.0], [20.0, 0.0, 10.0]];
        assert_eq!(onto(flat, [5.0, 3.0, 0.0]), [5.0, 0.0, 0.0]);
        assert_eq!(onto([[1.0; 3]; 3], [5.0, 3.0, 0.0]), [1.0; 3]);
    }

    #[test]
    fn the_left_hand_is_on_the_left() {
        let (from, ahead) = ([1.0, 1.0, 0.0], [1.0, 5.0, 0.0]);
        assert!(turn(from, ahead, [0.0, 9.0, 0.0]) > 0.0);
        assert!(turn(from, ahead, [2.0, 9.0, 0.0]) < 0.0);
        assert_eq!(turn(from, ahead, [1.0, -3.0, 8.0]), 0.0);
    }

    #[test]
    fn a_heading_counts_clockwise_from_the_north() {
        let axes = [
            (0.0, 5.0),
            (5.0, 5.0),
            (3.0, 0.0),
            (0.0, -2.0),
            (-7.0, 0.0),
            (-1.0, 1.0),
        ];
        let expected = [0, 0x2000, 0x4000, 0x8000, 0xc000, 0xe000];
        assert_eq!(axes.map(|(x, y)| heading(x, y)), expected);
        assert_eq!([heading(0.0, 0.0), heading(f64::INFINITY, 1.0)], [0, 0]);
        for step in 0..360_u16 {
            let (sin, cos) = f64::from(step).to_radians().sin_cos();
            let steps = f64::from(heading(sin * 90.0, cos * 90.0));
            let right = f64::from(step) * 65_536.0 / 360.0;
            assert!(
                (steps - right).abs() < 0.51,
                "{step}: {steps} is not {right}"
            );
        }
    }

    #[test]
    fn an_angle_in_radians_is_a_part_of_a_turn() {
        use std::f32::consts::{FRAC_PI_2, PI, TAU};
        let cases = [
            (0.0, 0),
            (FRAC_PI_2, 16_384),
            (-FRAC_PI_2, 49_152),
            (PI + TAU * 3.0, 32_768),
            (-1e-9, 0),
            (f32::NAN, 0),
            (f32::INFINITY, 0),
        ];
        for (radians, steps) in cases {
            assert_eq!(turned(radians), steps, "{radians}");
        }
    }

    #[test]
    fn a_length_over_the_ground_leaves_the_height_out() {
        let (a, b) = ([1.0, 2.0, 3.0], [4.0, 6.0, 15.0]);
        assert_eq!((length(a, b), length_over(a, b)), (13.0, 5.0));
        assert_eq!(between(a, b, 0.5), [2.5, 4.0, 9.0]);
    }
}
