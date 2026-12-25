// SPDX-License-Identifier: GPL-3.0-only

//! The moon as it is seen: how much is lit, on which side, how old it is, and which part of it looks here.

use std::f64::consts::{FRAC_PI_4, TAU};

use crate::date::Moment;
use crate::maths::{
    Matrix, Vector, about_x, about_y, about_z, after, arcseconds, asin, atan2, cos, cross, dot,
    length, log10, minus, scaled, sin, sin_cos, times, to_angles, transposed, turned, unit,
};
use crate::sky::Body;
use crate::turning::{Arguments, Axis};
use crate::{moon_path, sky};

/// The average radius of the moon in kilometres (Archinal and others 2018, report of the IAU working group on
/// cartographic coordinates and rotational elements: 2015).
const RADIUS: f64 = 1_737.4;

/// The average time from one new moon to the next, in days (Meeus, chapter 49).
const MONTH: f64 = 29.530_588_861;

/// The names of the moon's look. The four that last only a moment (new, full and the two quarters) are given for about
/// a day around it: half of what the moon goes in a day on average, on each side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Between the sun and the Earth: nothing of the lit side is seen.
    New,
    /// Growing, less than half is lit.
    WaxingCrescent,
    /// Growing, half is lit.
    FirstQuarter,
    /// Growing, more than half is lit.
    WaxingGibbous,
    /// Opposite to the sun: all is lit.
    Full,
    /// Shrinking, more than half is lit.
    WaningGibbous,
    /// Shrinking, half is lit.
    LastQuarter,
    /// Shrinking, less than half is lit.
    WaningCrescent,
}

impl Phase {
    /// The phase for the angle in radians by which the moon is ahead of the sun along the ecliptic.
    fn of(ahead: f64) -> Self {
        let half_a_day = TAU / MONTH / 2.0;
        // The nearest of the four moments, and how far it is from there.
        let nearest = (ahead / (2.0 * FRAC_PI_4)).round();
        let past = ahead - nearest * 2.0 * FRAC_PI_4;
        let quarter = nearest.rem_euclid(4.0);
        if past.abs() <= half_a_day {
            if quarter < 0.5 {
                Self::New
            } else if quarter < 1.5 {
                Self::FirstQuarter
            } else if quarter < 2.5 {
                Self::Full
            } else {
                Self::LastQuarter
            }
        } else {
            // The quarter of the month since the new moon. At the ends of the four, the branch above has answered.
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "the number is from 0 to less than 4"
            )]
            match (turned(ahead) / (2.0 * FRAC_PI_4)) as u8 {
                0 => Self::WaxingCrescent,
                1 => Self::WaxingGibbous,
                2 => Self::WaningGibbous,
                _ => Self::WaningCrescent,
            }
        }
    }

    /// The English name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::New => "new moon",
            Self::WaxingCrescent => "waxing crescent",
            Self::FirstQuarter => "first quarter",
            Self::WaxingGibbous => "waxing gibbous",
            Self::Full => "full moon",
            Self::WaningGibbous => "waning gibbous",
            Self::LastQuarter => "last quarter",
            Self::WaningCrescent => "waning crescent",
        }
    }
}

/// The moon as somebody sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    /// Where it is, how far, how large and how bright.
    pub body: Body,
    /// The part of its disc that is lit, from 0 to 1.
    pub lit: f64,
    /// Days since the last new moon, as seen from the centre of the Earth.
    pub age_days: f64,
    /// The name of its look, for the centre of the Earth like its age, so that it is the same everywhere.
    pub phase: Phase,
    /// The point of its map in the middle of the disc: degrees east and degrees north. It sways by some degrees.
    pub libration: [f64; 2],
    /// The angle of its north pole on the disc, in radians: 0 is towards the north pole of the sky, and it grows towards
    /// the east, which is to the left for somebody who looks at it in the south.
    pub axis_angle: f64,
    /// The angle of the middle of its lit edge on the disc, counted in the same way.
    pub bright_side_angle: f64,
    /// From the map of the moon to the frame of its direction: x of the map goes to longitude 0, y to 90 degrees east, z to
    /// the north pole. Three rows.
    pub from_map: [[f64; 3]; 3],
    /// The direction from the moon to the sun, in the frame of its direction.
    pub to_sun: [f64; 3],
}

impl Moon {
    /// The moon from the centre of the Earth, as most tables give it, with its directions in the equator of the year 2000
    /// (x to the equinox, z to the pole) and its angles from the pole of that frame.
    #[must_use]
    pub fn from_earths_centre(moment: Moment) -> Self {
        let axis = Axis::at(moment);
        let frame = transposed(&axis.from_2000);
        Self::seen(moment, &axis, &frame, [0.0; 3], [0.0, 0.0, 1.0])
    }

    /// The moon for somebody at `place`, in kilometres from the centre of the Earth. `frame` leads from the true equator of
    /// the date to the frame of `place`, and `pole` is the north pole of the sky in it.
    pub(crate) fn seen(
        moment: Moment,
        axis: &Axis,
        frame: &Matrix,
        place: Vector,
        pole: Vector,
    ) -> Self {
        let t = moment.centuries();
        let from_ecliptic = after(frame, &axis.out_of_ecliptic());
        let centre = times(&from_ecliptic, moon_path::from_earth(t));
        let sun = times(&from_ecliptic, sky::sun_from_earth(t));

        let to_moon = minus(centre, place);
        let distance = length(to_moon);
        let direction = unit(to_moon);
        let back = scaled(direction, -1.0);
        let moon_to_sun = minus(sun, centre);
        let to_sun = unit(moon_to_sun);
        // The angle between sun and Earth as the moon sees them.
        let between = dot(back, to_sun);

        let from_map = after(&from_ecliptic, &transposed(&to_map(t)));
        let (east, north) = to_angles(times(&transposed(&from_map), back));
        let east = east.to_degrees();

        let ahead = ahead_of_sun(t);
        Self {
            body: Body {
                direction,
                distance_km: distance,
                angular_radius: asin(RADIUS / distance),
                magnitude: magnitude(
                    between,
                    length(moon_to_sun) / sky::ASTRONOMICAL_UNIT,
                    distance,
                ),
            },
            lit: f64::midpoint(1.0, between),
            age_days: age(t, ahead),
            phase: Phase::of(ahead),
            libration: [
                if east > 180.0 { east - 360.0 } else { east },
                north.to_degrees(),
            ],
            axis_angle: angle_on_disc(direction, pole, from_map.map(|row| row[2])),
            bright_side_angle: angle_on_disc(direction, pole, to_sun),
            from_map,
            to_sun,
        }
    }
}

/// The angle of a direction on the disc of a body: from the pole of the sky towards the east, in radians from -π to π.
fn angle_on_disc(body: Vector, pole: Vector, direction: Vector) -> f64 {
    let east = cross(pole, body);
    let north = cross(body, east);
    atan2(dot(direction, east), dot(direction, north))
}

/// How bright the moon is, from the cosine of the angle between sun and Earth as it sees them, its distance to the sun in
/// astronomical units and to the place in kilometres.
///
/// C. W. Allen, Astrophysical Quantities, 3rd edition, section 66: 0.026 magnitudes a degree and a term of the fourth
/// power. The sudden brightness of the full moon itself is not in it.
fn magnitude(between: f64, sun: f64, distance: f64) -> f64 {
    let angle = atan2((1.0 - between * between).max(0.0).sqrt(), between).to_degrees();
    -12.73
        + 0.026 * angle
        + 4e-9 * angle * angle * angle * angle
        + 5.0 * log10(sun * distance / 384_400.0)
}

/// How far the moon is ahead of the sun along the ecliptic, in radians from 0 to a full turn.
fn ahead_of_sun(t: f64) -> f64 {
    let (moon, _) = to_angles(moon_path::from_earth(t));
    let (sun, _) = to_angles(sky::sun_from_earth(t));
    turned(moon - sun)
}

/// Days since the last new moon.
fn age(t: f64, ahead: f64) -> f64 {
    // The guess goes back at the average speed. Each step then goes back or forth by what is left of the angle, which is
    // small after the first one, so half a turn is the border between back and forth.
    let mut days = ahead / TAU * MONTH;
    for _ in 0..5 {
        let left = ahead_of_sun(t - days / 36_525.0);
        let left = if left > TAU / 2.0 { left - TAU } else { left };
        days += left / TAU * MONTH;
    }
    days
}

/// From the average ecliptic of the date to the map of the moon.
///
/// The moon turns as G. D. Cassini found: once in a month, about an axis that is tilted by a fixed angle and turns with
/// the path of the moon. The small swaying around that is by D. H. Eckhardt 1981, Theory of the libration of the Moon,
/// The Moon and the Planets 25, 3, as Meeus prints it in chapter 53.
fn to_map(t: f64) -> Matrix {
    /// The tilt of its equator against the ecliptic, in degrees.
    const TILT: f64 = 1.542_42;

    /// Eckhardt's axes are those of the moon's shape. Maps are made for the axis about which it turns on average, which
    /// is this much away, in seconds of arc (J. G. Williams, D. H. Boggs and W. M. Folkner 2008, DE421 Lunar Orbit,
    /// Physical Librations, and Surface Coordinates, JPL memorandum 335-JW,DB,WF-20080314-001).
    const TO_TURNING: f64 = 78.56;

    let of = Arguments::at(t);
    let (d, m, n, f) = (of.elongation, of.sun, of.moon, of.latitude);
    let venus = (119.75 + 131.849 * t).to_radians();
    let second = (72.56 + 20.186 * t).to_radians();
    let fading = 1.0 - 0.002_516 * t - 0.000_007_4 * t * t;

    let rho = -0.027_52 * cos(n) - 0.022_45 * sin(f) + 0.006_84 * cos(n - 2.0 * f)
        - 0.002_93 * cos(2.0 * f)
        - 0.000_85 * cos(2.0 * f - 2.0 * d)
        - 0.000_54 * cos(n - 2.0 * d)
        - 0.000_20 * sin(n + f)
        - 0.000_20 * cos(n + 2.0 * f)
        - 0.000_20 * cos(n - f)
        + 0.000_14 * cos(n + 2.0 * f - 2.0 * d);
    let sigma = -0.028_16 * sin(n) + 0.022_44 * cos(f)
        - 0.006_82 * sin(n - 2.0 * f)
        - 0.002_79 * sin(2.0 * f)
        - 0.000_83 * sin(2.0 * f - 2.0 * d)
        + 0.000_69 * sin(n - 2.0 * d)
        + 0.000_40 * cos(n + f)
        - 0.000_25 * sin(2.0 * n)
        - 0.000_23 * sin(n + 2.0 * f)
        + 0.000_20 * cos(n - f)
        + 0.000_19 * sin(n - f)
        + 0.000_13 * sin(n + 2.0 * f - 2.0 * d)
        - 0.000_10 * cos(n - 3.0 * f);
    let tau = 0.025_20 * fading * sin(m) + 0.004_73 * sin(2.0 * n - 2.0 * f) - 0.004_67 * sin(n)
        + 0.003_96 * sin(venus)
        + 0.002_76 * sin(2.0 * n - 2.0 * d)
        + 0.001_96 * sin(of.node)
        - 0.001_83 * cos(n - f)
        + 0.001_15 * sin(n - 2.0 * d)
        - 0.000_96 * sin(n - d)
        + 0.000_46 * sin(2.0 * f - 2.0 * d)
        - 0.000_39 * sin(n - f)
        - 0.000_32 * sin(n - m - d)
        + 0.000_27 * sin(2.0 * n - m - 2.0 * d)
        + 0.000_23 * sin(second)
        - 0.000_14 * sin(2.0 * d)
        + 0.000_14 * cos(2.0 * n - 2.0 * f)
        - 0.000_12 * sin(n - 2.0 * f)
        - 0.000_12 * sin(2.0 * n)
        + 0.000_11 * sin(2.0 * n - 2.0 * m - 2.0 * d);

    // The three as turns: sigma moves the crossing of its equator with the ecliptic, and what that turns the map is
    // taken back.
    let tilt = TILT.to_radians();
    let (steep, flat) = sin_cos(tilt);
    let node = sigma.to_radians() / steep;
    let of_the_shape = after(
        &about_z(f + tau.to_radians() - node * flat),
        &after(
            &about_x(tilt + rho.to_radians()),
            &about_z(of.node + TAU / 2.0 + node),
        ),
    );
    after(&about_y(arcseconds(-TO_TURNING)), &of_the_shape)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Civil;

    /// Day, month and hour of 2021 in Universal Time, then per cent lit, age in days, size in seconds of arc, distance in
    /// kilometres, right ascension in hours, declination in degrees, longitude and latitude of the points under the sun and
    /// under the Earth, and the angle of the axis from the north of 2000, in degrees.
    ///
    /// From NASA's Scientific Visualization Studio, Moon Phase and Libration, 2021 (Ernie Wright),
    /// <https://svs.gsfc.nasa.gov/4874>, file `mooninfo_2021.json`. The example `compare_moon` reads all 8,760 hours.
    const NASA: [([u8; 3], [f64; 11]); 9] = [
        (
            [1, 1, 0],
            [
                96.30, 17.322, 1854.6, 386_460.0, 8.3732, 23.0895, -27.058, -0.567, -5.232, -4.624,
                14.540,
            ],
        ),
        (
            [28, 1, 19],
            [
                99.88, 15.583, 1878.4, 381_565.0, 8.8120, 21.8793, -5.020, -1.207, -5.226, -5.116,
                16.502,
            ],
        ),
        (
            [14, 3, 7],
            [
                0.91, 0.860, 1797.6, 398_705.0, 0.3362, -2.9595, 173.453, -1.536, 3.351, 6.201,
                337.094,
            ],
        ),
        (
            [11, 4, 13],
            [
                0.43, 29.110, 1780.4, 402_562.0, 1.0509, 2.1175, -170.791, -1.213, 3.026, 5.571,
                338.273,
            ],
        ),
        (
            [26, 5, 11],
            [
                100.00, 14.667, 2005.1, 357_453.0, 16.2096, -20.6313, 0.909, -0.145, 0.786, -0.651,
                8.838,
            ],
        ),
        (
            [12, 7, 1],
            [
                4.18, 1.988, 1832.3, 391_157.0, 9.1053, 21.3944, 151.556, 0.997, -5.344, -5.988,
                17.537,
            ],
        ),
        (
            [2, 10, 12],
            [
                18.64, 25.464, 1853.9, 386_599.0, 9.4935, 20.0307, -135.140, 1.267, -6.173, -6.442,
                18.880,
            ],
        ),
        (
            [19, 11, 9],
            [
                100.00, 14.490, 1768.4, 405_302.0, 3.6513, 19.0767, 1.648, 0.114, 1.678, 0.523,
                348.293,
            ],
        ),
        (
            [31, 12, 23],
            [
                4.95, 27.637, 1996.7, 358_951.0, 16.8721, -23.7592, -156.176, -0.993, -1.897,
                1.624, 5.181,
            ],
        ),
    ];

    fn hour_of_2021(day: u8, month: u8, hour: u8) -> Moment {
        let date = Civil::new(2021, month, day, f64::from(hour) * 3600.0);
        Moment::new(date.expect("the date exists"), 0.0)
    }

    /// The difference between two angles in degrees, the short way round.
    fn apart(a: f64, b: f64) -> f64 {
        ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
    }

    #[test]
    fn the_moon_of_2021_is_that_of_nasas_table() {
        for ([day, month, hour], row) in NASA {
            let [
                lit,
                age,
                size,
                distance,
                ra,
                dec,
                sun_east,
                sun_north,
                east,
                north,
                axis,
            ] = row;
            let moon = Moon::from_earths_centre(hour_of_2021(day, month, hour));
            let (right_ascension, declination) = to_angles(moon.body.direction);
            let (sun_over, sun_up) = to_angles(times(&transposed(&moon.from_map), moon.to_sun));
            let near = |what: &str, found: f64, table: f64, by: f64| {
                assert!(
                    (found - table).abs() < by,
                    "{day}.{month}. {hour} h, {what}: {found}, {table}"
                );
            };
            near("lit", moon.lit * 100.0, lit, 0.012);
            near("age", moon.age_days, age, 0.0015);
            near(
                "size",
                moon.body.angular_radius.to_degrees() * 7200.0,
                size,
                0.35,
            );
            near("distance", moon.body.distance_km, distance, 50.0);
            near(
                "right ascension",
                right_ascension.to_degrees() / 15.0,
                ra,
                0.0004,
            );
            near("declination", declination.to_degrees(), dec, 0.004);
            near("sun north", sun_up.to_degrees(), sun_north, 0.007);
            near("libration north", moon.libration[1], north, 0.007);
            near("libration east", moon.libration[0], east, 0.004);
            assert!(
                apart(sun_over.to_degrees(), sun_east) < 0.004,
                "{day}.{month}. sun over"
            );
            assert!(
                apart(moon.axis_angle.to_degrees(), axis) < 0.006,
                "{day}.{month}. axis"
            );
        }
    }

    #[test]
    fn the_lit_side_looks_to_the_sun() {
        for hour in 0..200 {
            let moon = Moon::from_earths_centre(hour_of_2021(1, 1, 0).later(f64::from(hour) * 1.7));
            // Growing: the sun is behind it in the west, so the lit edge is on the right, which is west in the south.
            let growing = moon.age_days < MONTH / 2.0;
            let on_the_left = moon.bright_side_angle > 0.0;
            if (0.02..0.98).contains(&moon.lit) {
                assert_eq!(growing, !on_the_left, "{hour}: {moon:?}");
            }
        }
    }

    #[test]
    fn the_map_is_a_rotation_and_its_middle_looks_here() {
        let moon = Moon::from_earths_centre(hour_of_2021(9, 9, 9));
        let [x, y, z] = transposed(&moon.from_map);
        assert!(length(minus(cross(x, y), z)) < 1e-14);
        assert!((length(x) - 1.0).abs() < 1e-14 && dot(x, y).abs() < 1e-14);
        // Longitude 0 is on the side of the Earth, at most some degrees from the middle.
        assert!(dot(x, moon.body.direction) < -0.98);
    }

    #[test]
    fn the_phase_has_its_name_for_a_day_around_the_moment() {
        let names = |hours: [u8; 3], day, month| {
            hours.map(|hour| Moon::from_earths_centre(hour_of_2021(day, month, hour)).phase)
        };
        // New moon on 13 March 2021 at 10:21, full moon on 26 May at 11:14, quarters on 21 March 14:40 and 2 June 07:24
        // (all in Universal Time, from NASA's table).
        assert_eq!(names([0, 10, 21], 13, 3), [Phase::New; 3]);
        assert_eq!(names([0, 6, 23], 14, 3), [Phase::WaxingCrescent; 3]);
        assert_eq!(names([5, 14, 23], 21, 3), [Phase::FirstQuarter; 3]);
        assert_eq!(names([5, 14, 23], 23, 3), [Phase::WaxingGibbous; 3]);
        assert_eq!(names([5, 11, 18], 26, 5), [Phase::Full; 3]);
        assert_eq!(names([5, 14, 23], 28, 5), [Phase::WaningGibbous; 3]);
        assert_eq!(names([0, 7, 16], 2, 6), [Phase::LastQuarter; 3]);
        assert_eq!(names([5, 14, 23], 5, 6), [Phase::WaningCrescent; 3]);
    }

    #[test]
    fn the_age_goes_on_until_the_new_moon_and_starts_again() {
        let ages: Vec<f64> = (0..24 * 400)
            .step_by(7)
            .map(|hour| {
                Moon::from_earths_centre(hour_of_2021(1, 1, 0).later(f64::from(hour) / 24.0))
                    .age_days
            })
            .collect();
        let mut new_moons = 0;
        for pair in ages.windows(2) {
            let step = pair[1] - pair[0];
            if step < 0.0 {
                new_moons += 1;
                assert!(pair[0] > 29.0 && pair[1] < 0.3, "{pair:?}");
            } else {
                assert!((step - 7.0 / 24.0).abs() < 1e-3, "{pair:?}");
            }
        }
        // From 13 January 2021 to 1 February 2022.
        assert_eq!(new_moons, 14);
    }
}
