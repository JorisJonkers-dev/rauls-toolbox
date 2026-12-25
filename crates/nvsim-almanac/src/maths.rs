// SPDX-License-Identifier: GPL-3.0-only

//! The sine, the arc tangent, the logarithm and the power of e, made from addition, subtraction, multiplication, division and the
//! square root only. Those five give the same bits on every system; the functions of the standard library come from the
//! system and may differ in the last bit. Every other file of this crate takes them from here.
//!
//! The series are those of any textbook of analysis (Taylor for the sine and the arc tangent, the series of the area
//! tangent for the logarithm), each after the argument is made small.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, LN_2, LOG10_E, PI, TAU};

/// Three numbers: a point, or a direction when it has the length 1.
pub(crate) type Vector = [f64; 3];

/// Three rows. A row says what one of the new axes is in the old frame.
pub(crate) type Matrix = [[f64; 3]; 3];

/// The first 33 bits of a right angle. Some hundred thousand times this number is exact, so an angle of many turns
/// keeps its last digits.
const QUARTER: f64 = 1.570_796_326_734_125_6;

/// What a right angle is more than [`QUARTER`]; the second number is what it is more than [`FRAC_PI_2`].
const QUARTER_REST: f64 = (FRAC_PI_2 - QUARTER) + 6.123_233_995_736_766e-17;

/// The sine and the cosine of an angle in radians. Meant for angles below a hundred thousand turns.
pub(crate) fn sin_cos(angle: f64) -> (f64, f64) {
    let quarters = (angle / FRAC_PI_2).round();
    let x = angle - quarters * QUARTER - quarters * QUARTER_REST;
    let square = x * x;
    // From the last term to the first: each is the one before it times -x² / (n (n - 1)).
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

pub(crate) fn sin(angle: f64) -> f64 {
    sin_cos(angle).0
}

pub(crate) fn cos(angle: f64) -> f64 {
    sin_cos(angle).1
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

/// The angle of the point (x, y) from the x axis, from -π to π.
pub(crate) fn atan2(y: f64, x: f64) -> f64 {
    let (up, right) = (y.abs(), x.abs());
    let first = if up == 0.0 && right == 0.0 {
        0.0
    } else if up <= right {
        arc_tangent(up / right)
    } else {
        FRAC_PI_2 - arc_tangent(right / up)
    };
    let upper = if x < 0.0 { PI - first } else { first };
    if y < 0.0 { -upper } else { upper }
}

/// The angle whose sine this is. What rounding brought outside of -1 to 1 counts as the end.
pub(crate) fn asin(sine: f64) -> f64 {
    let sine = sine.clamp(-1.0, 1.0);
    atan2(sine, (1.0 - sine * sine).sqrt())
}

/// The logarithm to the base 10 of a number above 0 (and not one of the very smallest, which have fewer digits).
pub(crate) fn log10(x: f64) -> f64 {
    // x = 2^exponent · rest, with the rest from 1 to 2.
    let bits = x.to_bits();
    let stored = u32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    let mut exponent = f64::from(stored) - 1023.0;
    let mut rest = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if rest > std::f64::consts::SQRT_2 {
        rest /= 2.0;
        exponent += 1.0;
    }
    let s = (rest - 1.0) / (rest + 1.0);
    let square = s * s;
    let mut sum = 0.0;
    let mut n = 23.0;
    while n > 0.0 {
        sum = 1.0 / n + square * sum;
        n -= 2.0;
    }
    (2.0 * s * sum + exponent * LN_2) * LOG10_E
}

/// The number e to a power that is 0 or less.
pub(crate) fn exp(power: f64) -> f64 {
    // The power is halved until it is small, and the result squared as often. Below -40 the result is lost anyway.
    let small = power.max(-40.0) / 64.0;
    let mut sum = 1.0;
    let mut n = 16.0;
    while n > 0.0 {
        sum = 1.0 + small / n * sum;
        n -= 1.0;
    }
    for _ in 0..6 {
        sum *= sum;
    }
    sum
}

/// The angle in radians, from 0 to a full turn.
pub(crate) fn turned(angle: f64) -> f64 {
    let angle = angle.rem_euclid(TAU);
    if angle < TAU { angle } else { 0.0 }
}

/// An angle that is given in seconds of arc, in radians.
pub(crate) const fn arcseconds(angle: f64) -> f64 {
    angle * (FRAC_PI_4 / 162_000.0)
}

/// `c[0] + c[1] t + c[2] t² + …`
pub(crate) fn polynomial(t: f64, c: &[f64]) -> f64 {
    c.iter().rev().fold(0.0, |sum, c| sum * t + c)
}

pub(crate) fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn length(a: Vector) -> f64 {
    dot(a, a).sqrt()
}

pub(crate) fn scaled(a: Vector, by: f64) -> Vector {
    [a[0] * by, a[1] * by, a[2] * by]
}

pub(crate) fn minus(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn plus(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// The same direction with the length 1.
pub(crate) fn unit(a: Vector) -> Vector {
    scaled(a, 1.0 / length(a))
}

/// The point at this longitude and latitude (radians) and this distance.
pub(crate) fn from_angles(longitude: f64, latitude: f64, distance: f64) -> Vector {
    let (s, c) = sin_cos(longitude);
    let (up, flat) = sin_cos(latitude);
    [distance * flat * c, distance * flat * s, distance * up]
}

/// The longitude (0 to a full turn) and the latitude of a direction, in radians.
pub(crate) fn to_angles(a: Vector) -> (f64, f64) {
    let flat = (a[0] * a[0] + a[1] * a[1]).sqrt();
    (turned(atan2(a[1], a[0])), atan2(a[2], flat))
}

/// The angle between two directions, in radians, exact for small ones too.
pub(crate) fn angle_between(a: Vector, b: Vector) -> f64 {
    atan2(length(cross(a, b)), dot(a, b))
}

pub(crate) fn times(m: &Matrix, a: Vector) -> Vector {
    [dot(m[0], a), dot(m[1], a), dot(m[2], a)]
}

/// The rotation that does `first` and then `then`.
pub(crate) fn after(then: &Matrix, first: &Matrix) -> Matrix {
    let columns = transposed(first);
    [
        times(&columns, then[0]),
        times(&columns, then[1]),
        times(&columns, then[2]),
    ]
}

/// The rotation back.
pub(crate) fn transposed(m: &Matrix) -> Matrix {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

/// The frame turned about its x axis by an angle in radians: a fixed point moves the other way.
pub(crate) fn about_x(angle: f64) -> Matrix {
    let (s, c) = sin_cos(angle);
    [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]
}

/// The frame turned about its y axis.
pub(crate) fn about_y(angle: f64) -> Matrix {
    let (s, c) = sin_cos(angle);
    [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]
}

/// The frame turned about its z axis.
pub(crate) fn about_z(angle: f64) -> Matrix {
    let (s, c) = sin_cos(angle);
    [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers from -`end` to `end`, also close to 0.
    fn spread(end: f64) -> impl Iterator<Item = f64> {
        (-2000..=2000).map(move |i| {
            let x = f64::from(i) / 2000.0;
            x * x.abs() * end
        })
    }

    #[test]
    fn the_sine_and_the_cosine_are_those_of_the_system_but_for_the_last_bits() {
        for x in spread(20.0).chain(spread(60_000.0)) {
            let (s, c) = sin_cos(x);
            assert!((s - x.sin()).abs() < 2e-15, "sin {x}: {s} and {}", x.sin());
            assert!((c - x.cos()).abs() < 2e-15, "cos {x}: {c} and {}", x.cos());
        }
    }

    #[test]
    fn the_arc_tangent_is_right_in_all_four_quarters_and_on_the_axes() {
        for x in spread(3.0) {
            for y in [-2.0, -1.0, -1e-9, 0.0, 1e-9, 0.5, 1.0, 7.0] {
                // 0 and -0 mean the same here, as both sides of the axis are the same point.
                let (x, y) = (x + 0.0, y + 0.0);
                assert!((atan2(y, x) - y.atan2(x)).abs() < 2e-15, "{y} {x}");
            }
        }
        assert!(atan2(0.0, 0.0).abs() < 1e-300);
    }

    #[test]
    fn the_logarithm_is_right_from_small_to_large() {
        for power in -300..300 {
            let x = 1.234_567 * 10_f64.powi(power);
            assert!((log10(x) - x.log10()).abs() < 1e-13, "{x}");
        }
        assert!(log10(1.0).abs() < 1e-300);
        assert!((log10(1000.0) - 3.0).abs() < 1e-15);
    }

    #[test]
    fn the_power_of_e_is_right_for_what_is_below_0() {
        for i in 0..400 {
            let power = -f64::from(i) / 20.0;
            assert!((exp(power) - power.exp()).abs() < 1e-14, "{power}");
        }
        assert!(exp(-1e9) < 1e-17);
    }

    #[test]
    fn the_same_angle_gives_these_bits_on_every_system() {
        let (s, c) = sin_cos(1234.567);
        let all = [s, c, atan2(-0.3, 0.7), asin(0.6), log10(3.7)].map(f64::to_bits);
        let expected = [
            0x3fb4_2e44_755b_ce6c,
            0xbfef_e681_a761_293f,
            0xbfd9_e9bf_3d20_dc73,
            0x3fe4_978f_a326_9ee0,
            0x3fe2_2eb5_61cc_c100,
        ];
        assert_eq!(all, expected, "{all:#x?}");
    }

    #[test]
    fn an_angle_goes_round_after_a_full_turn() {
        assert!((turned(-0.25) - (TAU - 0.25)).abs() < 1e-15);
        assert!(turned(TAU).abs() < 1e-300);
        // So small that the turn minus it is the turn itself.
        assert!(turned(-1e-20).abs() < 1e-300);
        assert!((asin(1.000_001) - FRAC_PI_2).abs() < 1e-15);
        assert!((arcseconds(3600.0) - 1.0_f64.to_radians()).abs() < 1e-18);
    }

    #[test]
    fn turning_the_frame_moves_a_point_the_other_way_and_the_transposed_brings_it_back() {
        let quarter = FRAC_PI_2;
        let near = |a: Vector, b: Vector| length(minus(a, b)) < 1e-15;
        assert!(near(
            times(&about_z(quarter), [1.0, 0.0, 0.0]),
            [0.0, -1.0, 0.0]
        ));
        assert!(near(
            times(&about_x(quarter), [0.0, 1.0, 0.0]),
            [0.0, 0.0, -1.0]
        ));
        assert!(near(
            times(&about_y(quarter), [0.0, 0.0, 1.0]),
            [-1.0, 0.0, 0.0]
        ));
        let both = after(&about_x(0.4), &about_z(1.1));
        let point = [0.2, -0.5, 0.8];
        assert!(near(
            times(&both, point),
            times(&about_x(0.4), times(&about_z(1.1), point))
        ));
        assert!(near(times(&transposed(&both), times(&both, point)), point));
    }

    #[test]
    fn a_direction_and_its_two_angles_say_the_same() {
        let (longitude, latitude) = to_angles(from_angles(4.0, -0.7, 12.0));
        assert!((longitude - 4.0).abs() < 1e-14);
        assert!((latitude + 0.7).abs() < 1e-14);
        assert!((angle_between([1.0, 0.0, 0.0], [1.0, 1e-9, 0.0]) - 1e-9).abs() < 1e-20);
    }
}
