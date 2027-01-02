// SPDX-License-Identifier: GPL-3.0-only
//! The sine and the turn between two directions, made from addition, subtraction, multiplication, division, its rest,
//! rounding to a whole number and the square root only. Those give the same bits on every system; the sine of the
//! standard library comes from the system and may differ in the last bit. The series are those of any textbook of
//! analysis (Taylor), after the argument is made small.

use std::f64::consts::{FRAC_PI_2, TAU};

/// A turn as w, x, y and z.
pub(super) type Turn = [f64; 4];

/// The sine and the cosine of an angle in radians. An angle of very many turns loses digits, and what it gives is a
/// point of the circle still.
pub(super) fn sin_cos(angle: f64) -> (f64, f64) {
    // What is left after whole turns, which is exact, and then the nearest right angle.
    let angle = angle % TAU;
    let quarters = (angle / FRAC_PI_2).round();
    let x = angle - quarters * FRAC_PI_2;
    let square = x * x;
    // From the last term to the first.
    let (mut sine, mut cosine) = (1.0, 1.0);
    let mut n = 18.0;
    while n > 1.0 {
        cosine = 1.0 - square / (n * (n - 1.0)) * cosine;
        sine = 1.0 - square / (n * (n + 1.0)) * sine;
        n -= 2.0;
    }
    sine *= x;
    let turn = quarters.rem_euclid(4.0);
    if turn < 0.5 {
        (sine, cosine)
    } else if turn < 1.5 {
        (cosine, -sine)
    } else if turn < 2.5 {
        (-sine, -cosine)
    } else {
        (-cosine, sine)
    }
}

/// The arc tangent of a number from 0 to 1.
fn arc_tangent(x: f64) -> f64 {
    // tan(a / 2) = tan a / (1 + sqrt(1 + tan² a)), twice, so that the series ends soon.
    let half = x / (1.0 + (1.0 + x * x).sqrt());
    let quarter = half / (1.0 + (1.0 + half * half).sqrt());
    let square = quarter * quarter;
    let mut sum = 0.0;
    let mut n = 25.0;
    while n > 0.0 {
        sum = 1.0 / n - square * sum;
        n -= 2.0;
    }
    4.0 * quarter * sum
}

fn dot(a: &Turn, b: &Turn) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

/// Brings four numbers to length 1. Four that have none are no turn.
pub(super) fn unit(turn: Turn) -> Turn {
    let length = dot(&turn, &turn).sqrt();
    if length < 1e-12 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        turn.map(|n| n / length)
    }
}

/// The same turn with the sign that is nearer to another one.
pub(super) fn near(turn: Turn, other: &Turn) -> Turn {
    if dot(&turn, other) < 0.0 {
        turn.map(|n| -n)
    } else {
        turn
    }
}

/// The turn that is a part of the shorter way from one to the other, at an even speed. Both have length 1.
pub(super) fn between(from: &Turn, to: Turn, part: f64) -> Turn {
    let to = near(to, from);
    let across: Turn = std::array::from_fn(|k| to[k] - from[k]);
    let along: Turn = std::array::from_fn(|k| to[k] + from[k]);
    // Half the angle between them is at most an eighth of a turn, because the sign is the nearer one.
    let angle = 2.0 * arc_tangent((dot(&across, &across) / dot(&along, &along)).sqrt());
    let whole = sin_cos(angle).0;
    if whole < 1e-9 {
        // So near to each other that the straight way is the same.
        return unit(std::array::from_fn(|k| from[k] + across[k] * part));
    }
    let first = sin_cos((1.0 - part) * angle).0 / whole;
    let second = sin_cos(part * angle).0 / whole;
    unit(std::array::from_fn(|k| from[k] * first + to[k] * second))
}

/// The turn about X, then about Y, then about Z, each about an axis that stands still (claim C31).
pub(super) fn from_angles(angles: [f64; 3]) -> Turn {
    let [(sx, cx), (sy, cy), (sz, cz)] = angles.map(|angle| sin_cos(angle / 2.0));
    [
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sine_and_the_cosine_are_those_of_the_system_but_for_the_last_bits() {
        for i in -4000..=4000 {
            let x = f64::from(i) / 100.0;
            let (s, c) = sin_cos(x);
            assert!((s - x.sin()).abs() < 4e-15, "sin {x}: {s} and {}", x.sin());
            assert!((c - x.cos()).abs() < 4e-15, "cos {x}: {c} and {}", x.cos());
        }
        for large in [1e9, -1e36, 1e300] {
            let (s, c) = sin_cos(large);
            assert!((s * s + c * c - 1.0).abs() < 1e-14, "{large}: {s} {c}");
        }
    }

    #[test]
    fn the_arc_tangent_is_that_of_the_system_but_for_the_last_bits() {
        for i in 0..=1000 {
            let x = f64::from(i) / 1000.0;
            assert!((arc_tangent(x) - x.atan()).abs() < 1e-15, "{x}");
        }
    }

    #[test]
    fn the_same_numbers_give_these_bits_on_every_system() {
        let (s, c) = sin_cos(1234.567);
        let turn = between(
            &from_angles([0.1, 0.2, 0.3]),
            from_angles([1.0, -2.0, 0.7]),
            0.3,
        );
        let bits = [s, c, turn[0], turn[1], turn[2], turn[3]].map(f64::to_bits);
        let expected = [
            0x3fb4_2e44_755b_c0eb,
            0xbfef_e681_a761_2961,
            0x3fed_1921_99d5_4226,
            0x3fcb_df66_c0fd_d87b,
            0xbfc2_b989_1e4b_db8f,
            0x3fd4_abe7_6137_8cd5,
        ];
        assert_eq!(bits, expected, "{bits:#x?}");
    }

    #[test]
    fn a_turn_between_two_that_are_almost_the_same_goes_the_straight_way() {
        let from = from_angles([0.1, 0.2, 0.3]);
        // Two that are the same have no way between them, so the straight way is taken.
        assert_eq!(between(&from, from, 0.3), unit(from));
        // Two that are almost the same take the straight way too, not the way round the circle.
        let to = near(from_angles([0.1, 0.2, 0.3 + 1e-12]), &from);
        let across: Turn = std::array::from_fn(|k| to[k] - from[k]);
        let expected = unit(std::array::from_fn(|k| from[k] + across[k] * 0.3));
        assert_eq!(between(&from, to, 0.3), expected);
    }
}
