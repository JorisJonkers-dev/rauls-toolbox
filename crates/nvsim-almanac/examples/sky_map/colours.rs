// SPDX-License-Identifier: GPL-3.0-only

//! The colours of the sky by the height of the sun, and of the stars by their colour index.

use std::fmt;

/// Red, green and blue from 0 to 255.
#[derive(Clone, Copy)]
pub(crate) struct Colour([f64; 3]);

impl fmt::Display for Colour {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [red, green, blue] = self.0;
        write!(f, "rgb({red:.0},{green:.0},{blue:.0})")
    }
}

/// Goes from the value before to the value after `at` in even steps.
fn between<const N: usize>(at: f64, stops: &[(f64, [f64; N])]) -> [f64; N] {
    let after = stops.partition_point(|(stop, _)| *stop < at);
    if after == 0 {
        return stops[0].1;
    }
    let Some((stop, last)) = stops.get(after) else {
        return stops[stops.len() - 1].1;
    };
    let (before, first) = stops[after - 1];
    let part = (at - before) / (stop - before);
    std::array::from_fn(|i| first[i] + (last[i] - first[i]) * part)
}

/// The sky overhead and at the horizon, for a height of the sun in degrees.
pub(crate) fn sky(sun: f64) -> [Colour; 2] {
    let all = between(
        sun,
        &[
            (-18.0, [4.0, 8.0, 26.0, 15.0, 27.0, 62.0]),
            (-12.0, [7.0, 14.0, 42.0, 30.0, 46.0, 96.0]),
            (-6.0, [18.0, 36.0, 88.0, 84.0, 98.0, 148.0]),
            (0.0, [44.0, 86.0, 156.0, 176.0, 180.0, 196.0]),
            (8.0, [40.0, 104.0, 184.0, 166.0, 206.0, 236.0]),
            (50.0, [30.0, 94.0, 182.0, 150.0, 200.0, 238.0]),
        ],
    );
    let at = |first: usize| Colour([all[first], all[first + 1], all[first + 2]]);
    [at(0), at(3)]
}

/// The part of the way from the zenith to the horizon on which the sky has one colour.
pub(crate) const EVEN: f64 = 0.55;

/// The sky at a place, for the sine of its height.
pub(crate) fn sky_at(sun: f64, up: f64) -> Colour {
    let [overhead, horizon] = sky(sun);
    let away = 1.0 - up.asin() / std::f64::consts::FRAC_PI_2;
    Colour(between(away, &[(EVEN, overhead.0), (1.0, horizon.0)]))
}

/// How strong the red of the evening is, from 0 to 1.
pub(crate) fn glow(sun: f64) -> f64 {
    between(
        sun,
        &[
            (-16.0, [0.0]),
            (-6.0, [0.45]),
            (-1.0, [0.85]),
            (4.0, [0.55]),
            (14.0, [0.0]),
        ],
    )[0]
}

/// The faintest star that is seen.
pub(crate) fn faintest(sun: f64) -> f64 {
    between(
        sun,
        &[
            (-18.0, [6.5]),
            (-12.0, [4.8]),
            (-6.0, [1.5]),
            (-2.0, [-3.0]),
            (0.0, [-9.0]),
        ],
    )[0]
}

/// The tint of a star for its colour index B-V.
pub(crate) fn star(index: f64) -> Colour {
    Colour(between(
        index,
        &[
            (-0.3, [158.0, 184.0, 255.0]),
            (0.0, [204.0, 218.0, 255.0]),
            (0.35, [248.0, 248.0, 255.0]),
            (0.7, [255.0, 241.0, 222.0]),
            (1.1, [255.0, 213.0, 164.0]),
            (1.6, [255.0, 178.0, 112.0]),
        ],
    ))
}
