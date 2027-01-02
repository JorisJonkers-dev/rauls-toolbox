// SPDX-License-Identifier: GPL-3.0-only

//! The five planets that an eye can see.
//!
//! E. M. Standish and J. G. Williams 1992, Approximate Positions of the Planets, as NASA's Jet Propulsion Laboratory
//! publishes it (<https://ssd.jpl.nasa.gov/planets/approx_pos.html>), tables 2a and 2b, good for the years -3000 to 3000.

use crate::maths::{Vector, atan2, exp, log10, polynomial, sin_cos, turned};

/// A planet that an eye can see.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Planet {
    /// The innermost one, always close to the sun.
    Mercury,
    /// The brightest, as the evening or the morning star.
    Venus,
    /// The red one.
    Mars,
    /// The largest.
    Jupiter,
    /// The one with the rings.
    Saturn,
}

impl Planet {
    /// All five, from the sun outwards.
    pub const ALL: [Self; 5] = [
        Self::Mercury,
        Self::Venus,
        Self::Mars,
        Self::Jupiter,
        Self::Saturn,
    ];

    /// The English name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mercury => "Mercury",
            Self::Venus => "Venus",
            Self::Mars => "Mars",
            Self::Jupiter => "Jupiter",
            Self::Saturn => "Saturn",
        }
    }

    /// The radius at its equator, in kilometres (B. A. Archinal and others 2018, report of the IAU working group on
    /// cartographic coordinates and rotational elements: 2015).
    pub(crate) const fn radius(self) -> f64 {
        match self {
            Self::Mercury => 2_440.5,
            Self::Venus => 6_051.8,
            Self::Mars => 3_396.2,
            Self::Jupiter => 71_492.0,
            Self::Saturn => 60_268.0,
        }
    }

    const fn path(self) -> Path {
        match self {
            Self::Mercury => Path {
                size: [0.387_098_43, 0.0],
                stretch: [0.205_636_61, 0.000_021_23],
                tilt: [7.005_594_32, -0.005_901_58],
                longitude: [252.251_667_24, 149_472.674_866_23],
                nearest: [77.457_718_95, 0.159_400_13],
                node: [48.339_618_19, -0.122_141_82],
                more: [0.0; 4],
            },
            Self::Venus => Path {
                size: [0.723_321_02, -0.000_000_26],
                stretch: [0.006_763_99, -0.000_051_07],
                tilt: [3.397_775_45, 0.000_434_94],
                longitude: [181.979_708_50, 58_517.815_602_60],
                nearest: [131.767_557_13, 0.056_796_48],
                node: [76.672_614_96, -0.272_741_74],
                more: [0.0; 4],
            },
            Self::Mars => Path {
                size: [1.523_712_43, 0.000_000_97],
                stretch: [0.093_365_11, 0.000_091_49],
                tilt: [1.851_818_69, -0.007_247_57],
                longitude: [-4.568_131_64, 19_140.299_342_43],
                nearest: [-23.917_447_84, 0.452_236_25],
                node: [49.713_209_84, -0.268_524_31],
                more: [0.0; 4],
            },
            Self::Jupiter => Path {
                size: [5.202_480_19, -0.000_028_64],
                stretch: [0.048_535_90, 0.000_180_26],
                tilt: [1.298_614_16, -0.003_226_99],
                longitude: [34.334_791_52, 3_034.903_717_57],
                nearest: [14.274_952_44, 0.181_991_96],
                node: [100.292_826_54, 0.130_246_19],
                more: [-0.000_124_52, 0.060_640_60, -0.356_354_38, 38.351_25],
            },
            Self::Saturn => Path {
                size: [9.541_498_83, -0.000_030_65],
                stretch: [0.055_508_25, -0.000_320_44],
                tilt: [2.494_241_02, 0.004_519_69],
                longitude: [50.075_713_29, 1_222.114_947_24],
                nearest: [92.861_360_63, 0.541_794_78],
                node: [113.639_987_02, -0.250_150_02],
                more: [0.000_258_99, -0.134_344_69, 0.873_201_47, 38.351_25],
            },
        }
    }

    /// Where the planet is from the sun, in astronomical units, in the average ecliptic of 2000.
    pub(crate) fn place(self, t: f64) -> Vector {
        let path = self.path();
        let at = |[now, change]: [f64; 2]| now + change * t;
        let angle = |values: [f64; 2]| at(values).to_radians();
        let [square, cosine, sine, speed] = path.more;
        let (s, c) = sin_cos((speed * t).to_radians());
        let from_nearest = turned(
            (polynomial(
                t,
                &[
                    path.longitude[0] - path.nearest[0],
                    path.longitude[1] - path.nearest[1],
                    square,
                ],
            ) + cosine * c
                + sine * s)
                .to_radians(),
        );
        let stretch = at(path.stretch);
        let eccentric = kepler(from_nearest, stretch);
        let (s, c) = sin_cos(eccentric);
        let half = at(path.size);
        let x = half * (c - stretch);
        let y = half * (1.0 - stretch * stretch).sqrt() * s;

        // From the plane of the path to the ecliptic.
        let along = atan2(y, x) + angle(path.nearest) - angle(path.node);
        let distance = (x * x + y * y).sqrt();
        let (up, forward) = sin_cos(along);
        let (sin_node, cos_node) = sin_cos(angle(path.node));
        let (sin_tilt, cos_tilt) = sin_cos(angle(path.tilt));
        [
            distance * (forward * cos_node - up * sin_node * cos_tilt),
            distance * (forward * sin_node + up * cos_node * cos_tilt),
            distance * up * sin_tilt,
        ]
    }

    /// How bright the planet is, from its distance to the sun and to the Earth (astronomical units), the angle in
    /// degrees between both as the planet sees them, and for Saturn the sine of the height of the Earth over its rings.
    ///
    /// A. Mallama and J. L. Hilton 2018, Computing apparent planetary magnitudes for The Astronomical Almanac, Astronomy and
    /// Computing 25, 10. The small changes with the side that Mars shows are left out.
    pub(crate) fn magnitude(self, sun: f64, earth: f64, angle: f64, over_rings: f64) -> f64 {
        let own = match self {
            Self::Mercury => polynomial(
                angle,
                &[
                    -0.613,
                    6.328e-2,
                    -1.633_6e-3,
                    3.364_4e-5,
                    -3.426_5e-7,
                    1.689_3e-9,
                    -3.033_4e-12,
                ],
            ),
            Self::Venus if angle < 163.7 => {
                polynomial(angle, &[-4.384, -1.044e-3, 3.687e-4, -2.814e-6, 8.938e-9])
            }
            Self::Venus => polynomial(angle, &[236.058_28, -2.819_14, 8.390_34e-3]),
            Self::Mars if angle < 50.0 => polynomial(angle, &[-1.601, 2.267e-2, -1.302e-4]),
            Self::Mars => polynomial(angle, &[-0.367, -2.573e-2, 3.445e-4]),
            Self::Jupiter => polynomial(angle, &[-9.395, -3.7e-4, 6.16e-4]),
            Self::Saturn => {
                let up = over_rings.abs();
                -8.914 - 1.825 * up + 0.026 * angle - 0.378 * up * exp(-2.25 * angle)
            }
        };
        own + 5.0 * log10(sun * earth)
    }
}

/// The path of a planet: each value now (in 2000) and its change in a century, the angles in degrees.
struct Path {
    /// Half of its longest diameter, in astronomical units.
    size: [f64; 2],
    /// How far it is from a circle.
    stretch: [f64; 2],
    /// Its angle against the path of the Earth.
    tilt: [f64; 2],
    /// Where the planet is on average.
    longitude: [f64; 2],
    /// Where it is nearest to the sun.
    nearest: [f64; 2],
    /// Where it crosses the ecliptic upwards.
    node: [f64; 2],
    /// The numbers b, c, s and f of table 2b, for the pull between Jupiter and Saturn.
    more: [f64; 4],
}

/// The solution E of Kepler's equation M = E - e sin E.
fn kepler(mean: f64, stretch: f64) -> f64 {
    let mut angle = mean + stretch * sin_cos(mean).0;
    // Five steps of Newton: the error is squared in each, and the stretch of Mercury needs three.
    for _ in 0..5 {
        let (s, c) = sin_cos(angle);
        angle += (mean - angle + stretch * s) / (1.0 - stretch * c);
    }
    angle
}

/// The direction of Saturn's north pole in the equator of 2000 (the same IAU report; it moves less than a tenth of a
/// degree in 300 years).
pub(crate) fn saturns_pole() -> Vector {
    let (up, flat) = sin_cos(83.537_f64.to_radians());
    let (s, c) = sin_cos(40.589_f64.to_radians());
    [flat * c, flat * s, up]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mars_changes_its_polynomial_at_fifty_degrees() {
        // Mallama and Hilton give Mars one polynomial below 50 degrees between the sun and the Earth as Mars sees
        // them, and another from 50 degrees on.
        let (sun, earth) = (1.5, 1.2);
        let over_distance = 5.0 * log10(sun * earth);
        for angle in [0.0, 25.0, 49.5] {
            assert_eq!(
                Planet::Mars.magnitude(sun, earth, angle, 0.0),
                polynomial(angle, &[-1.601, 2.267e-2, -1.302e-4]) + over_distance,
                "{angle}"
            );
        }
        for angle in [50.0, 80.0, 120.0] {
            assert_eq!(
                Planet::Mars.magnitude(sun, earth, angle, 0.0),
                polynomial(angle, &[-0.367, -2.573e-2, 3.445e-4]) + over_distance,
                "{angle}"
            );
        }
    }
}
