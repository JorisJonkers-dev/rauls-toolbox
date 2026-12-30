// SPDX-License-Identifier: GPL-3.0-only

//! The mathematics of the particles, made from addition, subtraction, multiplication, division, rounding to a whole number and
//! the square root only. Those give the same bits on every system. The sine, the exponential function and the logarithm of the
//! standard library come from the system and may differ in the last bit. The series are those of any textbook of analysis.

use std::f64::consts::{FRAC_PI_2, LN_2, SQRT_2, TAU};

/// Three numbers: a place or a direction.
pub type Vector = [f32; 3];

/// The three rows of a turn.
pub type Turn = [Vector; 3];

/// Nothing turns.
pub const STILL: Turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn add(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|axis| a[axis] + b[axis])
}

pub fn less(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

pub fn times(a: Vector, by: f32) -> Vector {
    a.map(|one| one * by)
}

pub fn dot(a: Vector, b: Vector) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn length(a: Vector) -> f32 {
    dot(a, a).sqrt()
}

/// The direction of a vector, and nothing for one without a length.
pub fn direction(a: Vector) -> Option<Vector> {
    let length = length(a);
    (length > 1e-12 && length.is_finite()).then(|| times(a, 1.0 / length))
}

/// The part of the way from one to the other.
pub fn between(from: Vector, to: Vector, part: f32) -> Vector {
    std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * part)
}

/// Turns a direction by a turn whose rows are these.
pub fn turned(turn: &Turn, v: Vector) -> Vector {
    turn.map(|row| dot(row, v))
}

/// A 64-bit number as one of 32 bits.
#[allow(
    clippy::cast_possible_truncation,
    reason = "the last bits are rounded, and that is meant"
)]
pub const fn narrow(wide: f64) -> f32 {
    wide as f32
}

/// What each term of the two series has more than the one before it, from the last one on: 1 / n (n + 1) for the sine and
/// 1 / n (n - 1) for the cosine, with n from 18 down to 2.
const TERMS: [[f64; 2]; 9] = {
    let (mut terms, mut at, mut n) = ([[0.0; 2]; 9], 0, 18.0);
    while at < terms.len() {
        terms[at] = [1.0 / (n * (n + 1.0)), 1.0 / (n * (n - 1.0))];
        (at, n) = (at + 1, n - 2.0);
    }
    terms
};

/// The sine and the cosine of an angle in radians.
pub fn sine_and_cosine(angle: f32) -> [f32; 2] {
    // What is left after whole turns, and then the nearest right angle.
    let angle = f64::from(angle) % TAU;
    let quarters = (angle / FRAC_PI_2).round();
    let x = angle - quarters * FRAC_PI_2;
    let square = x * x;
    // From the last term to the first.
    let (mut sine, mut cosine) = (1.0, 1.0);
    for [of_sine, of_cosine] in TERMS {
        cosine = 1.0 - square * of_cosine * cosine;
        sine = 1.0 - square * of_sine * sine;
    }
    sine *= x;
    let quarter = quarters.rem_euclid(4.0);
    let both = if quarter < 0.5 {
        [sine, cosine]
    } else if quarter < 1.5 {
        [cosine, -sine]
    } else if quarter < 2.5 {
        [-sine, -cosine]
    } else {
        [-cosine, sine]
    };
    both.map(narrow)
}

/// The largest power of e that is worked out. The next ones have no meaning for a particle.
const LARGEST: f64 = 80.0;

/// The number e to a power.
pub fn exponential(power: f64) -> f64 {
    let power = power.clamp(-LARGEST, LARGEST);
    // A power of 2 and a small rest.
    let twos = (power / LN_2).round();
    let rest = power - twos * LN_2;
    let mut sum = 1.0;
    let mut n = 14.0;
    while n > 0.0 {
        sum = 1.0 + rest / n * sum;
        n -= 1.0;
    }
    let (by, mut left) = (if twos < 0.0 { 0.5 } else { 2.0 }, twos.abs());
    while left > 0.5 {
        sum *= by;
        left -= 1.0;
    }
    sum
}

/// The natural logarithm of a number above 0.
fn logarithm(number: f64) -> f64 {
    let (mut number, mut twos) = (number, 0.0);
    while number > SQRT_2 {
        number /= 2.0;
        twos += 1.0;
    }
    while number < SQRT_2 / 2.0 {
        number *= 2.0;
        twos -= 1.0;
    }
    // ln x = 2 artanh((x - 1) / (x + 1)).
    let x = (number - 1.0) / (number + 1.0);
    let mut sum = 0.0;
    let mut n = 25.0;
    while n > 0.0 {
        sum = 1.0 / n + x * x * sum;
        n -= 2.0;
    }
    2.0 * x * sum + twos * LN_2
}

/// A number from 0 up to a power. Nothing to any power is nothing, but for the power 0.
pub fn power(number: f32, power: f32) -> f32 {
    if power == 0.0 {
        1.0
    } else if number > 0.0 && number.is_finite() {
        narrow(exponential(f64::from(power) * logarithm(f64::from(number))))
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of the standard library, up to the last bits.
    fn close(own: f32, theirs: f64) {
        let theirs = narrow(theirs);
        let off = (own - theirs).abs();
        assert!(off <= theirs.abs() * 2e-7 + 1e-7, "{own} for {theirs}");
    }

    #[test]
    fn the_functions_give_what_those_of_the_system_give() {
        for step in -500_i16..=500 {
            let x = f32::from(step) * 0.037;
            let [sine, cosine] = sine_and_cosine(x);
            close(sine, f64::from(x).sin());
            close(cosine, f64::from(x).cos());
            close(narrow(exponential(f64::from(x))), f64::from(x).exp());
            let above = f32::from(step.unsigned_abs() + 1) * 0.21;
            close(power(above, 0.7), f64::from(above).powf(f64::from(0.7_f32)));
            close(power(above, -2.0), f64::from(above).powi(-2));
        }
    }

    #[test]
    fn what_has_no_answer_has_a_plain_one() {
        assert_eq!(power(0.0, 0.0), 1.0);
        assert_eq!(power(0.0, 0.5), 0.0);
        assert_eq!(power(f32::NAN, 0.5), 0.0);
        assert!(exponential(1e30).is_finite() && exponential(-1e30) > 0.0);
        assert_eq!(direction([0.0; 3]), None);
        assert_eq!(direction([f32::NAN; 3]), None);
    }
}
