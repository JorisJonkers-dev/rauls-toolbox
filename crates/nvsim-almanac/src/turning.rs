// SPDX-License-Identifier: GPL-3.0-only

//! How the Earth turns: from the fixed stars to the horizon of a place.
//!
//! The sky of the year 2000 (J2000) goes to the horizon in three steps: the slow turn of the Earth's axis (precession),
//! its nodding (nutation), and the turn of the day (sidereal time).

use crate::date::{Moment, Place};
use crate::maths::{
    Matrix, Vector, about_x, about_y, about_z, after, arcseconds, cos, polynomial, sin_cos, turned,
};

/// The tilt of the Earth's axis against its path in the year 2000, in seconds of arc (IAU 2006).
const TILT_2000: f64 = 84_381.406;

/// The angles that say how far sun and moon have come, in radians, for the nodding of the axis and for the moon.
///
/// Meeus, Astronomical Algorithms, 2nd edition, chapter 47 (from Chapront, ELP-2000/82).
pub(crate) struct Arguments {
    /// From the sun to the moon, on average.
    pub(crate) elongation: f64,
    /// The sun from its nearest point, on average.
    pub(crate) sun: f64,
    /// The moon from its nearest point, on average.
    pub(crate) moon: f64,
    /// The moon from the point where its path crosses that of the Earth upwards, on average.
    pub(crate) latitude: f64,
    /// The longitude of that point.
    pub(crate) node: f64,
    /// The moon's longitude, on average.
    pub(crate) longitude: f64,
}

impl Arguments {
    pub(crate) fn at(t: f64) -> Self {
        let degrees = |c: &[f64]| turned(polynomial(t, c).to_radians());
        Self {
            elongation: degrees(&[
                297.850_192_1,
                445_267.111_403_4,
                -0.001_881_9,
                1.0 / 545_868.0,
                -1.0 / 113_065_000.0,
            ]),
            sun: degrees(&[
                357.529_109_2,
                35_999.050_290_9,
                -0.000_153_6,
                1.0 / 24_490_000.0,
            ]),
            moon: degrees(&[
                134.963_396_4,
                477_198.867_505_5,
                0.008_741_4,
                1.0 / 69_699.0,
                -1.0 / 14_712_000.0,
            ]),
            latitude: degrees(&[
                93.272_095_0,
                483_202.017_523_3,
                -0.003_653_9,
                -1.0 / 3_526_000.0,
                1.0 / 863_310_000.0,
            ]),
            node: degrees(&[
                125.044_547_9,
                -1_934.136_289_1,
                0.002_075_4,
                1.0 / 467_441.0,
                -1.0 / 60_616_000.0,
            ]),
            longitude: degrees(&[
                218.316_447_7,
                481_267.881_234_21,
                -0.001_578_6,
                1.0 / 538_841.0,
                -1.0 / 65_194_000.0,
            ]),
        }
    }
}

/// The largest terms of the nodding, down to 0.005 seconds of arc: how many times each of D, M, M', F and the node goes
/// into the angle, then the sine for the longitude and the cosine for the tilt, with their change in a century, in
/// 0.0001 seconds of arc.
///
/// IAU 1980 theory of nutation (Wahr; Seidelmann 1982), as in Meeus, chapter 22.
type Nodding = ([i8; 5], [f64; 4]);
const NODDING: [Nodding; 21] = [
    ([0, 0, 0, 0, 1], [-171_996.0, -174.2, 92_025.0, 8.9]),
    ([-2, 0, 0, 2, 2], [-13_187.0, -1.6, 5_736.0, -3.1]),
    ([0, 0, 0, 2, 2], [-2_274.0, -0.2, 977.0, -0.5]),
    ([0, 0, 0, 0, 2], [2_062.0, 0.2, -895.0, 0.5]),
    ([0, 1, 0, 0, 0], [1_426.0, -3.4, 54.0, -0.1]),
    ([0, 0, 1, 0, 0], [712.0, 0.1, -7.0, 0.0]),
    ([-2, 1, 0, 2, 2], [-517.0, 1.2, 224.0, -0.6]),
    ([0, 0, 0, 2, 1], [-386.0, -0.4, 200.0, 0.0]),
    ([0, 0, 1, 2, 2], [-301.0, 0.0, 129.0, -0.1]),
    ([-2, -1, 0, 2, 2], [217.0, -0.5, -95.0, 0.3]),
    ([-2, 0, 1, 0, 0], [-158.0, 0.0, 0.0, 0.0]),
    ([-2, 0, 0, 2, 1], [129.0, 0.1, -70.0, 0.0]),
    ([0, 0, -1, 2, 2], [123.0, 0.0, -53.0, 0.0]),
    ([2, 0, 0, 0, 0], [63.0, 0.0, 0.0, 0.0]),
    ([0, 0, 1, 0, 1], [63.0, 0.1, -33.0, 0.0]),
    ([2, 0, -1, 2, 2], [-59.0, 0.0, 26.0, 0.0]),
    ([0, 0, -1, 0, 1], [-58.0, -0.1, 32.0, 0.0]),
    ([0, 0, 1, 2, 1], [-51.0, 0.0, 27.0, 0.0]),
    ([-2, 0, 2, 0, 0], [48.0, 0.0, 0.0, 0.0]),
    ([0, 0, -2, 2, 1], [46.0, 0.0, -24.0, 0.0]),
    ([2, 0, 0, 2, 2], [-38.0, 0.0, 16.0, 0.0]),
];

/// The Earth's axis at a moment.
pub(crate) struct Axis {
    /// The average tilt against the path of the Earth, in radians.
    tilt: f64,
    /// From the average equator of the date to the true one.
    nodding: Matrix,
    /// From the equator of 2000 to the true one of the date.
    pub(crate) from_2000: Matrix,
    /// How far the Earth has turned against the true equinox, at Greenwich, in radians.
    sidereal: f64,
}

impl Axis {
    pub(crate) fn at(moment: Moment) -> Self {
        let t = moment.centuries();
        let tilt = arcseconds(polynomial(
            t,
            &[
                TILT_2000,
                -46.836_769,
                -0.000_183_1,
                0.002_003_40,
                -0.000_000_576,
            ],
        ));

        let of = Arguments::at(t);
        let (mut in_longitude, mut in_tilt) = (0.0, 0.0);
        for (times, [sine, sine_change, cosine, cosine_change]) in NODDING {
            let [d, m, n, f, node] = times.map(f64::from);
            let (s, c) = sin_cos(
                d * of.elongation + m * of.sun + n * of.moon + f * of.latitude + node * of.node,
            );
            in_longitude += (sine + sine_change * t) * s;
            in_tilt += (cosine + cosine_change * t) * c;
        }
        let in_longitude = arcseconds(in_longitude / 10_000.0);
        let in_tilt = arcseconds(in_tilt / 10_000.0);
        let nodding = after(
            &about_x(-tilt - in_tilt),
            &after(&about_z(-in_longitude), &about_x(tilt)),
        );

        Self {
            tilt,
            from_2000: after(&nodding, &precession(t)),
            nodding,
            sidereal: turned(earth_rotation(moment) + in_right_ascension(t))
                + in_longitude * cos(tilt),
        }
    }

    /// From the average ecliptic of the date to the true equator of the date.
    pub(crate) fn out_of_ecliptic(&self) -> Matrix {
        after(&self.nodding, &about_x(-self.tilt))
    }

    /// From the true equator of the date to the horizon of a place: x east, y up, z south.
    pub(crate) fn to_horizon(&self, place: Place) -> Matrix {
        let (s, c) = sin_cos(self.sidereal + place.longitude.to_radians());
        let (up, flat) = sin_cos(place.latitude.to_radians());
        [
            [-s, c, 0.0],
            [flat * c, flat * s, up],
            [up * c, up * s, -flat],
        ]
    }
}

/// From the average ecliptic of 2000 to the equator of 2000.
pub(crate) fn from_ecliptic_2000() -> Matrix {
    about_x(-arcseconds(TILT_2000))
}

/// From the equator of 2000 to the average one of the date.
///
/// IAU 2006 precession: Capitaine, Wallace and Chapront 2003, Astronomy and Astrophysics 412, 567, equation 40.
fn precession(t: f64) -> Matrix {
    let zeta = polynomial(
        t,
        &[
            2.650_545,
            2_306.083_227,
            0.298_849_9,
            0.018_018_28,
            -0.000_005_971,
            -0.000_000_317_3,
        ],
    );
    let z = polynomial(
        t,
        &[
            -2.650_545,
            2_306.077_181,
            1.092_734_8,
            0.018_268_37,
            -0.000_028_596,
            -0.000_000_290_4,
        ],
    );
    let theta = polynomial(
        t,
        &[
            0.0,
            2_004.191_903,
            -0.429_493_4,
            -0.041_822_64,
            -0.000_007_089,
            -0.000_000_127_4,
        ],
    );
    after(
        &about_z(-arcseconds(z)),
        &after(&about_y(arcseconds(theta)), &about_z(-arcseconds(zeta))),
    )
}

/// The angle by which the Earth has turned (IAU 2000: Capitaine, Guinot and `McCarthy` 2000), in radians.
fn earth_rotation(moment: Moment) -> f64 {
    let days = moment.universal_days();
    // The whole turns are taken out first, so that no digits are lost.
    std::f64::consts::TAU
        * (0.779_057_273_264_0 + 0.002_737_811_911_354_48 * days + days.rem_euclid(1.0))
}

/// How far the average equinox has gone along the equator, in radians: what sidereal time has more than the turn of the
/// Earth (IAU 2006: Capitaine, Wallace and Chapront 2003, equation 42).
fn in_right_ascension(t: f64) -> f64 {
    arcseconds(polynomial(
        t,
        &[
            0.014_506,
            4_612.156_534,
            1.391_581_7,
            -0.000_000_44,
            -0.000_029_956,
        ],
    ))
}

/// Where the place is from the centre of the Earth, in kilometres, in the frame of its horizon. The Earth is a flattened
/// ball (WGS 84), so the centre is not straight below, and the place is at the height of the sea.
pub(crate) fn from_centre(place: Place) -> Vector {
    const EQUATOR: f64 = 6_378.137;
    const FLATTENED: f64 = 1.0 / 298.257_223_563;
    let (up, flat) = sin_cos(place.latitude.to_radians());
    let square = (1.0 - FLATTENED) * (1.0 - FLATTENED);
    let normal = EQUATOR / (flat * flat + square * up * up).sqrt();
    let (from_axis, from_equator) = (normal * flat, normal * square * up);
    [
        0.0,
        from_axis * flat + from_equator * up,
        from_axis * up - from_equator * flat,
    ]
}
