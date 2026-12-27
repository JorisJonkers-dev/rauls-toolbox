// SPDX-License-Identifier: GPL-3.0-only

//! Points and directions. Nothing here differs between systems: sums, products, quotients and square roots only.

use crate::kit::sine_and_cosine;

/// A point or a direction in metres.
pub(super) type V = [f32; 3];

/// The first and so many times the second.
pub(super) fn plus(a: V, b: V, times: f32) -> V {
    [0, 1, 2].map(|n| a[n] + b[n] * times)
}

/// The way from the second to the first.
pub(super) fn less(a: V, b: V) -> V {
    [0, 1, 2].map(|n| a[n] - b[n])
}

pub(super) fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn long(a: V) -> f32 {
    dot(a, a).sqrt()
}

pub(super) fn apart(a: V, b: V) -> f32 {
    long(less(a, b))
}

/// The same direction, one long. A direction without a length points up.
pub(super) fn unit(a: V) -> V {
    let size = long(a);
    if size < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        a.map(|n| n / size)
    }
}

/// What is between the two: the first at 0 and the second at 1.
pub(super) fn between(a: V, b: V, part: f32) -> V {
    [0, 1, 2].map(|n| mix(a[n], b[n], part))
}

pub(super) fn mix(a: f32, b: f32, part: f32) -> f32 {
    a + (b - a) * part
}

/// From 0 below the first number to 1 above the second, without a corner.
pub(super) fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let part = ((at - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// The value at a place in a list of places and values, which goes up. Beyond its ends the ends go on.
pub(super) fn curve(points: &[(f32, f32)], at: f32) -> f32 {
    let first = points[0];
    let mut before = first;
    for one in points {
        if at <= one.0 {
            let run = one.0 - before.0;
            let part = if run > 0.0 {
                (at - before.0) / run
            } else {
                1.0
            };
            let part = part.clamp(0.0, 1.0);
            return mix(before.1, one.1, part * part * (3.0 - 2.0 * part));
        }
        before = *one;
    }
    before.1
}

/// Around the axis that points up: at 0 to the front, which is -Z, and at a quarter to +X.
pub(super) fn around(angle: f32) -> V {
    let [sine, cosine] = sine_and_cosine(angle);
    [sine, 0.0, -cosine]
}

/// A whole number as a length or a part of one.
#[allow(
    clippy::cast_precision_loss,
    reason = "what is counted here stays below a million"
)]
pub(super) const fn real(number: usize) -> f32 {
    number as f32
}

/// A number that follows from others and looks like chance, from 0 to 1.
pub(super) fn chance(seed: u32, a: usize, b: usize) -> f32 {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "any bits of it will do for a chance"
    )]
    let mut state =
        seed ^ (a as u32).wrapping_mul(0x9e37_79b1) ^ (b as u32).wrapping_mul(0x85eb_ca77);
    for _ in 0..3 {
        state ^= state << 13;
        state = state.wrapping_mul(0xc2b2_ae35);
        state ^= state >> 16;
    }
    #[allow(clippy::cast_precision_loss, reason = "24 bits fit")]
    let part = (state >> 8) as f32;
    part / 16_777_216.0
}

/// Soft hills from -1 to 1, about one unit wide.
pub(super) fn hills(seed: u32, [x, y]: [f32; 2]) -> f32 {
    let [left, low] = [x.floor(), y.floor()];
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a place on a garment is a few hundred hills away at most"
    )]
    let at = |a: f32, b: f32| {
        let cell = [left + a, low + b].map(|n| (n + 4096.0).max(0.0) as usize);
        chance(seed, cell[0], cell[1])
    };
    let [px, py] = [x - left, y - low].map(|part| part * part * (3.0 - 2.0 * part));
    let lower = mix(at(0.0, 0.0), at(1.0, 0.0), px);
    let upper = mix(at(0.0, 1.0), at(1.0, 1.0), px);
    mix(lower, upper, py) * 2.0 - 1.0
}
