// SPDX-License-Identifier: GPL-3.0-only

//! The folds that years of wear have put into cloth: slanting ones that go around an elbow or a knee from where it bends,
//! drawn ones beside the fork of trousers, and the breaks above a shoe. A garment is cut with them, so they stay.

use std::f32::consts::{PI, TAU};

use super::math::{hills, mix, real, smooth};

/// A fold across: 1 on its ridge, below 0 in the hollow on each side, and nothing from two on.
fn ridge(across: f32) -> f32 {
    let square = across * across;
    if square >= 4.0 {
        return 0.0;
    }
    let edge = 1.0 - square / 4.0;
    (1.0 - square) * edge * edge
}

/// How far it is from one angle to another, from half a turn back to half a turn on.
fn turn(from: f32, to: f32) -> f32 {
    let way = (to - from).rem_euclid(TAU);
    if way > PI { way - TAU } else { way }
}

/// A fold that begins where a joint bends: how far below the joint, how much it goes down on its way around at each side, its
/// half width and its height, in metres and metres for each radian.
type Fold = (f32, [f32; 2], f32, f32);

/// Those at the inside of an elbow.
const ELBOW: [Fold; 4] = [
    (-0.012, [-0.045, -0.018], 0.013, 0.0085),
    (0.012, [0.014, 0.044], 0.013, 0.0095),
    (0.040, [0.052, 0.024], 0.015, 0.0065),
    (-0.058, [-0.030, -0.052], 0.017, 0.0045),
];
/// Those at the back of a knee.
const KNEE: [Fold; 4] = [
    (-0.014, [-0.040, -0.016], 0.015, 0.008),
    (0.018, [0.012, 0.036], 0.015, 0.009),
    (0.055, [0.040, 0.018], 0.018, 0.006),
    (-0.065, [-0.020, -0.046], 0.020, 0.005),
];

fn around(folds: &[Fold], below: f32, aside: f32) -> f32 {
    // Strongest beside the place where it bends, and gone on the other side.
    let far = aside.abs();
    let much = smooth(-0.15, 0.55, far) * (1.0 - smooth(1.5, 2.7, far))
        + 0.25 * (1.0 - smooth(0.0, 0.6, far));
    let one = |(at, slope, wide, high): &Fold| {
        let line = at + slope[usize::from(aside > 0.0)] * far;
        high * ridge((below - line) / wide)
    };
    folds.iter().map(one).sum::<f32>() * much
}

/// How far a sleeve stands out at an angle around the arm, so far below the elbow and so far above its end. The front is 0.
/// `gathers` is 1 above a cuff and 0 at an open end.
pub(super) fn sleeve(angle: f32, below: f32, above_end: f32, side: f32, gathers: f32) -> f32 {
    let aside = turn(0.15 * side, angle) * side;
    // The cloth of an elbow is pushed out by it.
    let back = turn(PI, angle).abs();
    let bag = 0.006 * (1.0 - smooth(0.2, 1.3, back)) * (1.0 - smooth(0.0, 0.07, below.abs()));
    // Above a cuff there is more cloth than way, in two or three slack folds.
    let slack = [(0.034, 0.012, 0.9, 0.0055), (0.070, -0.016, -1.4, 0.0045)];
    let slack: f32 = slack
        .iter()
        .map(|(at, slope, middle, high)| {
            let aside = turn(*middle, angle);
            high * ridge((above_end - at - slope * aside) / 0.016)
                * (1.0 - smooth(0.9, 2.4, aside.abs()))
        })
        .sum();
    around(&ELBOW, below, aside) + bag + slack * gathers
}

/// How far the leg of trousers stands out: so far below the knee, and so far above its end.
pub(super) fn leg(angle: f32, below: f32, above_end: f32, side: f32) -> f32 {
    let aside = turn(PI, angle) * side;
    let front = turn(0.0, angle).abs();
    let bag =
        0.012 * (1.0 - smooth(0.3, 1.5, front)) * (1.0 - smooth(0.0, 0.11, (below + 0.015).abs()));
    // The break: the front lies on the shoe and folds, and the fold runs down to the heel.
    let breaks = [
        (0.062, 0.022, 0.024, 0.013),
        (0.118, 0.030, 0.026, 0.008),
        (0.022, 0.010, 0.02, 0.005),
    ];
    let breaks: f32 = breaks
        .iter()
        .map(|(at, slope, wide, high)| {
            let line = at - slope * front + 0.012 * turn(0.0, angle) * side;
            high * ridge((above_end - line) / wide) * (1.0 - smooth(1.3, 2.6, front))
        })
        .sum();
    around(&KNEE, below, aside) + bag + breaks
}

/// Folds that run away from a point: how steep each is, from -1 to 1, and how high. `ends` is where they are gone.
fn away(aside: f32, above: f32, lines: &[(f32, f32)], ends: f32) -> f32 {
    let far = (aside * aside + above * above).sqrt();
    if far < 1e-4 {
        return 0.0;
    }
    let much = smooth(0.01, 0.05, far) * (1.0 - smooth(ends * 0.5, ends, far));
    let one = |(at, high): &(f32, f32)| high * ridge((above / far - at) * far / 0.0135);
    lines.iter().map(one).sum::<f32>() * much
}

/// How far cloth is drawn out in front of the fork at a place beside it and above it: folds that run to the hip.
pub(super) fn fork(aside: f32, above: f32) -> f32 {
    away(
        aside,
        above,
        &[(-0.22, 0.005), (0.12, 0.008), (0.46, 0.0075), (0.76, 0.004)],
        0.2,
    )
}

/// How far a front is drawn out between the arm and the chest: folds that run from below the arm to the middle.
pub(super) fn armpit(aside: f32, above: f32) -> f32 {
    away(
        aside,
        above,
        &[(-0.75, 0.007), (-0.35, 0.009), (0.1, 0.008), (0.5, 0.005)],
        0.2,
    )
}

/// How far a shirt stands out so far around the trunk and so far above the belt that holds it: long folds that lean to the
/// sides, and close above the belt the cloth that was gathered into it.
pub(super) fn trunk(seed: u32, around: f32, above: f32, all: f32) -> f32 {
    let lean = around + above * 0.45 * if around > 0.0 { 1.0 } else { -1.0 };
    let long =
        hills(seed, [lean * 13.0, above * 3.2]) + 0.5 * hills(seed + 3, [lean * 24.0, above * 5.0]);
    let gathers = hills(seed + 7, [around * 21.0, above * 1.5]);
    let low = 1.0 - smooth(0.0, all, above);
    0.0075 * long * (0.25 + 0.75 * low) + 0.007 * gathers * (1.0 - smooth(0.0, 0.13, above))
}

/// So many heights from the first to the last, closer to each other where there are folds: each place in `folds` with how far
/// they go.
pub(super) fn rows(from: f32, to: f32, count: usize, folds: &[(f32, f32)]) -> Vec<f32> {
    const FINE: usize = 200;
    let at = |n: usize| mix(from, to, real(n) / real(FINE));
    let dense = |place: f32| {
        let near = folds
            .iter()
            .map(|(middle, wide)| 1.0 - smooth(wide * 0.6, wide * 1.4, (place - middle).abs()));
        1.0 + 1.7 * near.fold(0.0, f32::max)
    };
    let mut sums = vec![0.0];
    for n in 0..FINE {
        sums.push(sums[n] + dense(at(n)));
    }
    (0..=count)
        .map(|row| {
            let there = sums[FINE] * real(row) / real(count);
            let after = sums.partition_point(|sum| *sum < there).clamp(1, FINE);
            let part = (there - sums[after - 1]) / (sums[after] - sums[after - 1]);
            mix(at(after - 1), at(after), part.clamp(0.0, 1.0))
        })
        .collect()
}
