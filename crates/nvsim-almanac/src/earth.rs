// SPDX-License-Identifier: GPL-3.0-only

//! The way of the Earth around the sun, and so the place of the sun in the sky.
//!
//! The largest terms of the theory VSOP87, version D: P. Bretagnon and G. Francou 1988, Planetary theories in
//! rectangular and spherical variables, Astronomy and Astrophysics 202, 309. The numbers are those of the published
//! series, cut where a term stays below 0.2 seconds of arc until the year 2400.

use std::f64::consts::PI;

use crate::maths::{Vector, cos, from_angles};

/// The size in millionths of a radian (or of the distance to the sun), the phase in radians, and the radians in 1,000
/// years. The value is the size times the cosine of the angle.
type Term = (f64, f64, f64);

const LONGITUDE: [&[Term]; 3] = [
    &[
        (1_753_470.46, 0.0, 0.0),
        (33_416.56, 4.669_257, 6_283.075_85),
        (348.94, 4.626_102, 12_566.151_7),
        (34.97, 2.744_118, 5_753.384_9),
        (34.18, 2.828_866, 3.523_1),
        (31.36, 3.627_67, 77_713.771_5),
        (26.76, 4.418_084, 7_860.419_4),
        (23.43, 6.135_162, 3_930.209_7),
        (13.24, 0.742_464, 11_506.769_8),
        (12.73, 2.037_097, 529.691),
        (11.99, 1.109_629, 1_577.343_5),
        (9.9, 5.232_681, 5_884.926_8),
        (9.02, 2.045_054, 26.298_3),
        (8.57, 3.508_492, 398.149),
        (7.8, 1.178_827, 5_223.693_9),
        (7.53, 2.533_391, 5_507.553_2),
        (5.05, 4.582_926, 18_849.227_5),
        (4.92, 4.205_066, 775.522_6),
        (3.57, 2.919_541, 0.067_3),
        (3.17, 5.849_02, 11_790.629_1),
        (2.84, 1.898_69, 796.298),
        (2.71, 0.314_886, 10_977.078_8),
        (2.43, 0.344_811, 5_486.777_8),
        (2.06, 4.806_466, 2_544.314_4),
        (2.05, 1.869_478, 5_573.142_8),
        (2.02, 2.457_678, 6_069.776_8),
        (1.56, 0.833_061, 213.299_1),
        (1.32, 3.411_183, 2_942.463_4),
        (1.26, 1.083_026, 20.775_4),
        (1.15, 0.645_449, 0.980_3),
        (1.03, 0.635_998, 4_694.003),
        (1.02, 0.975_692, 15_720.838_8),
        (1.02, 4.266_798, 7.113_5),
    ],
    &[
        (6_283_319_667.47, 0.0, 0.0),
        (2_060.59, 2.678_235, 6_283.075_85),
        (43.03, 2.635_127, 12_566.151_7),
        (4.25, 1.590_47, 3.523_1),
    ],
    &[(529.19, 0.0, 0.0), (87.2, 1.072_097, 6_283.075_85)],
];
const LATITUDE: [&[Term]; 1] = [&[
    (2.8, 3.198_702, 84_334.661_6),
    (1.02, 5.422_486, 5_507.553_2),
]];
const DISTANCE: [&[Term]; 3] = [
    &[
        (1_000_139.89, 0.0, 0.0),
        (16_707.0, 3.098_464, 6_283.075_85),
        (139.56, 3.055_246, 12_566.151_7),
        (30.84, 5.198_467, 77_713.771_5),
        (16.28, 1.173_877, 5_753.384_9),
        (15.76, 2.846_852, 7_860.419_4),
        (9.25, 5.452_922, 11_506.769_8),
        (5.42, 4.564_091, 3_930.209_7),
        (4.72, 3.661, 5_884.926_8),
        (3.46, 0.963_686, 5_507.553_2),
        (3.29, 5.899_836, 5_223.693_9),
        (3.07, 0.298_671, 5_573.142_8),
        (2.43, 4.273_495, 11_790.629_1),
        (2.12, 5.847_145, 1_577.343_5),
        (1.86, 5.021_944, 10_977.078_8),
        (1.75, 3.011_936, 18_849.227_5),
        (1.1, 5.055_106, 5_486.777_8),
    ],
    &[
        (1_030.19, 1.107_49, 6_283.075_85),
        (17.21, 1.064_423, 12_566.151_7),
        (7.02, PI, 0.0),
    ],
    &[(43.59, 5.784_551, 6_283.075_85)],
];

/// The sum of the series: one list of terms for each power of the time.
fn sum(series: &[&[Term]], t: f64) -> f64 {
    series.iter().rev().fold(0.0, |higher, terms| {
        let these: f64 = terms
            .iter()
            .map(|(size, phase, speed)| size * cos(phase + speed * t))
            .sum();
        higher * t + these
    }) / 1_000_000.0
}

/// Where the Earth is from the sun, in astronomical units, in the average ecliptic of the date.
pub(crate) fn from_sun(centuries: f64) -> Vector {
    let t = centuries / 10.0;
    from_angles(sum(&LONGITUDE, t), sum(&LATITUDE, t), sum(&DISTANCE, t))
}
