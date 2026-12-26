// SPDX-License-Identifier: GPL-3.0-only
//! Sums with points, and the few ways from one kind of number to another.
//!
//! Only plus, minus, times, divided by and the square root are used in this crate. Those give the same bits on every machine,
//! which a sine or a power does not.

/// A point or a way in the picture: to the right and down, in cells of the mask.
pub type Flat = [f64; 2];
/// A point or a way in the shape: to the right, up, and towards the one who looks at the picture.
pub type Solid = [f64; 3];

pub fn plus<const N: usize>(one: [f64; N], other: [f64; N]) -> [f64; N] {
    std::array::from_fn(|at| one[at] + other[at])
}

pub fn minus<const N: usize>(one: [f64; N], other: [f64; N]) -> [f64; N] {
    std::array::from_fn(|at| one[at] - other[at])
}

pub fn times<const N: usize>(one: [f64; N], by: f64) -> [f64; N] {
    one.map(|side| side * by)
}

pub fn mix<const N: usize>(one: [f64; N], other: [f64; N], share: f64) -> [f64; N] {
    std::array::from_fn(|at| one[at] + (other[at] - one[at]) * share)
}

pub fn dot<const N: usize>(one: [f64; N], other: [f64; N]) -> f64 {
    let mut sum = 0.0;
    for at in 0..N {
        sum += one[at] * other[at];
    }
    sum
}

pub fn length<const N: usize>(of: [f64; N]) -> f64 {
    dot(of, of).sqrt()
}

/// The way of `of` with the length 1, or `otherwise` when it has none.
pub fn unit<const N: usize>(of: [f64; N], otherwise: [f64; N]) -> [f64; N] {
    let long = length(of);
    if long > 1e-9 && long.is_finite() {
        times(of, 1.0 / long)
    } else {
        otherwise
    }
}

pub fn cross(one: Solid, other: Solid) -> Solid {
    [
        one[1] * other[2] - one[2] * other[1],
        one[2] * other[0] - one[0] * other[2],
        one[0] * other[1] - one[1] * other[0],
    ]
}

/// The way that is a right angle to the right of `way`, seen by the one who looks at the picture.
pub fn right_of([x, y]: Flat) -> Flat {
    [-y, x]
}

/// The whole number below. A number that is none, or is far too large, becomes one that is not.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a cast from a float stops at the ends"
)]
pub fn whole(number: f64) -> i32 {
    number.floor() as i32
}

/// The number as the graphics card wants it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a corner needs no more digits"
)]
pub fn short(number: f64) -> f32 {
    number as f32
}

/// A count as a number to work with. No count here is above the pixels of a mask.
pub fn number(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}
