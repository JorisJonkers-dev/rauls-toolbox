// SPDX-License-Identifier: GPL-3.0-only

//! The sky over a place at a moment.

use crate::date::{Civil, Moment, Place};
use crate::earth;
use crate::maths::{
    Vector, after, angle_between, asin, atan2, dot, length, log10, minus, plus, scaled, times,
    transposed, turned, unit,
};
use crate::moon::Moon;
use crate::planets::{Planet, saturns_pole};
use crate::turning::{Axis, from_centre, from_ecliptic_2000};

/// The astronomical unit in kilometres (IAU 2012).
pub(crate) const ASTRONOMICAL_UNIT: f64 = 149_597_870.7;

/// The radius of the sun in kilometres (IAU 2015).
const SUN_RADIUS: f64 = 695_700.0;

/// Days that light takes for one astronomical unit.
const LIGHT: f64 = 499.004_784 / 86_400.0;

const DAYS_OF_A_CENTURY: f64 = 36_525.0;

/// Something in the sky that is not a fixed star.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// Where it is: x east, y up, z south, with the length 1. The bending of light by the air is not in it; see
    /// [`refracted`].
    pub direction: [f64; 3],
    /// How far its centre is, in kilometres.
    pub distance_km: f64,
    /// Half of the angle that its disc covers, in radians.
    pub angular_radius: f64,
    /// How bright it is, on the scale of the stars: less is brighter. The air is not counted.
    pub magnitude: f64,
}

/// The sky over a place: where everything is, as the place sees it.
///
/// Every direction has x to the east, y up and z to the south.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// The sun.
    pub sun: Body,
    /// The moon.
    pub moon: Moon,
    /// The five planets that an eye can see, from the sun outwards.
    pub planets: [(Planet, Body); 5],
    /// From the frame of the stars (x to the equinox of 2000, z to the north pole of 2000) to that of the directions here.
    /// Three rows: what comes out as x is the first row times the star's direction. [`turn`](crate::turn) does it.
    pub from_stars: [[f64; 3]; 3],
}

impl Sky {
    /// The sky at a date and time of the clocks of the place.
    #[must_use]
    pub fn at(date: Civil, place: Place) -> Self {
        Self::seen(Moment::new(date, place.hours_from_utc), place)
    }

    /// The sky at a moment. The time zone of the place is not used.
    #[must_use]
    pub fn seen(moment: Moment, place: Place) -> Self {
        let t = moment.centuries();
        let axis = Axis::at(moment);
        let to_horizon = axis.to_horizon(place);
        let from_stars = after(&to_horizon, &axis.from_2000);
        let here = from_centre(place);
        let pole = times(&to_horizon, [0.0, 0.0, 1.0]);

        let from_2000 = after(&from_stars, &from_ecliptic_2000());
        // The Earth in the ecliptic of 2000, as the planets are.
        let to_2000 = after(
            &transposed(&after(&axis.from_2000, &from_ecliptic_2000())),
            &axis.out_of_ecliptic(),
        );
        let earth = times(&to_2000, earth::from_sun(t));
        let before = times(&to_2000, earth::from_sun(t - 0.01 / DAYS_OF_A_CENTURY));
        // In astronomical units a day, times the days that light takes for one: a part of the speed of light.
        let speed = scaled(minus(earth, before), 100.0 * LIGHT);
        let look = |from_earth: Vector| {
            // The Earth flies into the light, so everything seems to be a little further ahead (aberration).
            let distance = length(from_earth);
            let seen = scaled(
                unit(plus(unit(from_earth), speed)),
                distance * ASTRONOMICAL_UNIT,
            );
            minus(times(&from_2000, seen), here)
        };

        let to_sun = scaled(earth, -1.0);
        let sun = look(to_sun);
        let sun = Body {
            direction: unit(sun),
            distance_km: length(sun),
            angular_radius: asin(SUN_RADIUS / length(sun)),
            magnitude: -26.74 + 5.0 * log10(length(to_sun)),
        };

        let rings = times(&transposed(&from_ecliptic_2000()), saturns_pole());
        let planets = Planet::ALL.map(|planet| {
            // Where it was when the light left it.
            let mut from_sun = planet.place(t);
            for _ in 0..2 {
                let days = length(minus(from_sun, earth)) * LIGHT;
                from_sun = planet.place(t - days / DAYS_OF_A_CENTURY);
            }
            let from_earth = minus(from_sun, earth);
            let seen = look(from_earth);
            let angle = angle_between(from_sun, from_earth).to_degrees();
            let body = Body {
                direction: unit(seen),
                distance_km: length(seen),
                angular_radius: asin(planet.radius() / length(seen)),
                magnitude: planet.magnitude(
                    length(from_sun),
                    length(from_earth),
                    angle,
                    dot(rings, unit(from_earth)),
                ),
            };
            (planet, body)
        });

        Self {
            sun,
            moon: Moon::seen(moment, &axis, &to_horizon, here, pole),
            planets,
            from_stars,
        }
    }
}

/// Where the sun seems to be from the centre of the Earth, in kilometres, in the average ecliptic of the date.
pub(crate) fn sun_from_earth(t: f64) -> Vector {
    let sun = scaled(earth::from_sun(t), -1.0);
    let distance = length(sun);
    // The light of the sun that arrives now left it where the Earth saw it eight minutes ago: 20.49552 seconds of arc back
    // for the average distance (IAU 1976).
    let back = crate::maths::arcseconds(-20.495_52) / distance;
    times(
        &crate::maths::about_z(-back),
        scaled(sun, ASTRONOMICAL_UNIT),
    )
}

/// The height of a direction over the horizon, in radians.
#[must_use]
pub fn altitude(direction: [f64; 3]) -> f64 {
    let [east, up, south] = direction;
    atan2(up, (east * east + south * south).sqrt())
}

/// The way along the horizon to the point below a direction, in radians: 0 in the north, a quarter turn in the east.
#[must_use]
pub fn azimuth(direction: [f64; 3]) -> f64 {
    turned(atan2(direction[0], -direction[2]))
}

/// The direction in which something seems to be through the air, which lifts it: by half a degree at the horizon, and by
/// less the higher it is. Below the horizon the lift goes back to nothing, so that nothing jumps when it rises.
///
/// Þ. Sæmundsson 1986, Sky and Telescope 72, 70, as in Meeus, chapter 16, for 10 degrees Celsius at the height of the sea.
#[must_use]
pub fn refracted(direction: [f64; 3]) -> [f64; 3] {
    /// Below this height the formula is not used; its value there fades until the second one.
    const LOWEST: f64 = -1.0;
    const NOTHING: f64 = -6.0;

    let height = altitude(direction).to_degrees();
    if height <= NOTHING {
        return direction;
    }
    let used = height.max(LOWEST);
    let angle = (used + 10.3 / (used + 5.11)).to_radians();
    let (s, c) = crate::maths::sin_cos(angle);
    let fading = ((height - NOTHING) / (LOWEST - NOTHING)).min(1.0);
    // The formula is a hair below 0 at the zenith.
    let lift = (1.02 / 60.0 * c / s).max(0.0) * fading;

    let (up, flat) = crate::maths::sin_cos((height + lift).to_radians());
    let [east, _, south] = direction;
    let before = (east * east + south * south).sqrt();
    if before == 0.0 {
        return direction;
    }
    [east * flat / before, up, south * flat / before]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::turn;

    fn sky(place: Place, [year, month, day]: [i32; 3], hour: f64) -> Sky {
        let [month, day] = [month, day].map(|x| u8::try_from(x).expect("it is small"));
        let date = Civil::new(year, month, day, hour * 3600.0).expect("the date exists");
        Sky::at(date, place)
    }

    /// The hour at which the upper edge of the sun goes through the horizon, through the air. It is up at one of the two
    /// hours only.
    fn edge(place: Place, date: [i32; 3], mut down: f64, mut up: f64) -> f64 {
        for _ in 0..20 {
            let middle = f64::midpoint(down, up);
            let sun = sky(place, date, middle).sun;
            if altitude(refracted(sun.direction)) + sun.angular_radius > 0.0 {
                up = middle;
            } else {
                down = middle;
            }
        }
        up
    }

    /// Date, then rise, highest point and set as hours and minutes of the clocks, and the azimuth of the rise.
    ///
    /// Asked of Horizons (<https://ssd.jpl.nasa.gov/horizons>, NASA's Jet Propulsion Laboratory, DE441) on 25 December 2026
    /// for the "true visual horizon" with refraction, to the minute.
    type Day = ([i32; 3], [[f64; 2]; 3], f64);

    fn follows_the_table(place: Place, days: &[Day; 4]) {
        for (date, [rise, noon, set], azimuth_of_rise) in *days {
            let near = |what: &str, found: f64, [hours, minutes]: [f64; 2]| {
                let late = found * 60.0 - (hours * 60.0 + minutes);
                assert!(late.abs() < 1.5, "{date:?}: {what} {late} minutes late");
            };
            let found = edge(place, date, 0.0, 12.0);
            near("rise", found, rise);
            near("set", edge(place, date, 23.9, 12.0), set);
            let sun =
                |[hours, minutes]: [f64; 2]| sky(place, date, hours + minutes / 60.0).sun.direction;
            assert!(
                (azimuth(sun(rise)).to_degrees() - azimuth_of_rise).abs() < 0.3,
                "{date:?}"
            );
            // At the highest point it goes from the east to the west.
            assert!(
                (azimuth(sun(noon)).to_degrees() - 180.0).abs() < 1.0,
                "{date:?}"
            );
        }
    }

    #[test]
    fn the_sun_rises_and_sets_on_time_in_washington() {
        follows_the_table(
            Place::WASHINGTON,
            &[
                (
                    [2277, 3, 20],
                    [[6.0, 12.0], [12.0, 16.0], [18.0, 21.0]],
                    89.47,
                ),
                (
                    [2277, 6, 21],
                    [[4.0, 44.0], [12.0, 11.0], [19.0, 38.0]],
                    58.56,
                ),
                (
                    [2277, 10, 19],
                    [[6.0, 22.0], [11.0, 53.0], [17.0, 24.0]],
                    102.40,
                ),
                (
                    [2277, 12, 21],
                    [[7.0, 23.0], [12.0, 6.0], [16.0, 50.0]],
                    119.98,
                ),
            ],
        );
    }

    #[test]
    fn the_sun_rises_and_sets_on_time_in_las_vegas() {
        follows_the_table(
            Place::LAS_VEGAS,
            &[
                (
                    [2281, 3, 20],
                    [[5.0, 44.0], [11.0, 48.0], [17.0, 53.0]],
                    89.40,
                ),
                (
                    [2281, 6, 21],
                    [[4.0, 25.0], [11.0, 44.0], [19.0, 2.0]],
                    59.90,
                ),
                (
                    [2281, 10, 19],
                    [[5.0, 52.0], [11.0, 26.0], [16.0, 59.0]],
                    102.12,
                ),
                (
                    [2281, 12, 21],
                    [[6.0, 48.0], [11.0, 39.0], [16.0, 30.0]],
                    118.89,
                ),
            ],
        );
    }

    #[test]
    fn the_longest_day_is_in_june_and_the_shortest_in_december() {
        for (place, year) in [(Place::WASHINGTON, 2277), (Place::LAS_VEGAS, 2281)] {
            let start = Moment::new(
                Civil::new(year, 1, 1, 0.0).expect("it exists"),
                place.hours_from_utc,
            );
            // The height of the sun over the equator of its date says how long the day is.
            let height = |day: i32| {
                let sky = Sky::seen(start.later(f64::from(day) + 0.5), place);
                let pole = turn(
                    &Axis::at(start.later(f64::from(day))).to_horizon(place),
                    [0.0, 0.0, 1.0],
                );
                dot(sky.sun.direction, pole)
            };
            let longest = (0..365).max_by(|a, b| height(*a).total_cmp(&height(*b)));
            let shortest = (0..365).min_by(|a, b| height(*a).total_cmp(&height(*b)));
            // Day 0 is 1 January, so 171 is 21 June and 354 is 21 December.
            assert!(
                [170, 171].contains(&longest.expect("a year has days")),
                "{longest:?}"
            );
            assert!(
                [354, 355].contains(&shortest.expect("a year has days")),
                "{shortest:?}"
            );
        }
    }

    #[test]
    fn polaris_stands_in_the_north_as_high_as_the_place_is_north_of_the_equator() {
        // Right ascension 2 h 31 min 49 s and declination 89 degrees 15 minutes 51 seconds in 2000 (Hipparcos).
        let polaris =
            crate::maths::from_angles(37.954_f64.to_radians(), 89.264_f64.to_radians(), 1.0);
        for (place, date) in [
            (Place::WASHINGTON, [2277, 8, 17]),
            (Place::LAS_VEGAS, [2281, 10, 19]),
        ] {
            for hour in 0..24 {
                let seen = turn(&sky(place, date, f64::from(hour)).from_stars, polaris);
                let north = azimuth(seen).to_degrees();
                // The pole of the sky wanders: it is nearest to Polaris around 2100, and 1.1 degrees away by then.
                assert!((altitude(seen).to_degrees() - place.latitude).abs() < 1.15);
                assert!(north < 1.5 || north > 358.5, "{hour}: {north}");
            }
        }
    }

    /// Azimuth and height in degrees and the distance in kilometres, from Horizons on 25 December 2026: apparent places
    /// without air for 38.90 N 77.04 W and 36.17 N 115.14 W. The example `compare_horizons` reads whole years.
    const LAS_VEGAS_2281_10_21_AT_1: [(&str, [f64; 3], f64); 7] = [
        ("sun", [257.676_213, -1.302_109, 1.491_283_64e8], 0.002),
        ("moon", [175.375_998, 28.031_261, 385_512.173], 0.006),
        ("Mercury", [242.274_409, 6.759_456, 1.961_151_25e8], 0.004),
        ("Venus", [258.072_236, -0.241_858, 2.570_564_88e8], 0.025),
        ("Mars", [213.797_810, 21.715_690, 2.809_341_53e8], 0.04),
        ("Jupiter", [173.220_571, 31.758_915, 7.621_734_47e8], 0.25),
        ("Saturn", [215.096_315, 23.950_403, 1.598_110_04e9], 0.25),
    ];
    const WASHINGTON_2277_08_17_AT_7: [(&str, [f64; 3], f64); 7] = [
        ("sun", [31.257_183, -32.135_414, 1.515_595_79e8], 0.002),
        ("moon", [170.904_670, 47.729_974, 392_772.198], 0.006),
        ("Mercury", [25.089_277, -34.507_729, 2.029_201_94e8], 0.004),
        ("Venus", [333.643_518, -53.926_619, 1.000_265_3e8], 0.025),
        ("Mars", [342.892_203, -51.224_186, 3.370_906_62e8], 0.04),
        ("Jupiter", [351.542_239, -49.294_437, 9.358_108_61e8], 0.25),
        ("Saturn", [306.972_626, -47.619_807, 1.521_369_12e9], 0.25),
    ];

    #[test]
    fn sun_moon_and_planets_stand_where_horizons_has_them() {
        for (place, [year, month, day], hour, table) in [
            (
                Place::LAS_VEGAS,
                [2281, 10, 21],
                1.0,
                LAS_VEGAS_2281_10_21_AT_1,
            ),
            (
                Place::WASHINGTON,
                [2277, 8, 17],
                7.0,
                WASHINGTON_2277_08_17_AT_7,
            ),
        ] {
            let [month, day] = [month, day].map(|x| u8::try_from(x).expect("it is small"));
            let date = Civil::new(year, month, day, hour * 3600.0).expect("the date exists");
            // Horizons goes on with the difference between the two times that it was in 2026.
            let sky = Sky::seen(Moment::new(date, 0.0).with_delta_t(69.18), place);
            for (name, [azimuth, altitude, distance], by) in table {
                let body = match name {
                    "sun" => sky.sun,
                    "moon" => sky.moon.body,
                    _ => {
                        sky.planets
                            .iter()
                            .find(|(planet, _)| planet.name() == name)
                            .expect("it is one of the five")
                            .1
                    }
                };
                let [north, east, up] =
                    crate::maths::from_angles(azimuth.to_radians(), altitude.to_radians(), 1.0);
                let apart = angle_between(body.direction, [east, up, -north]).to_degrees();
                assert!(apart < by, "{name} is {apart} degrees away");
                assert!(
                    (body.distance_km / distance - 1.0).abs() < 0.002,
                    "{name}: {}",
                    body.distance_km
                );
            }
        }
    }

    #[test]
    fn the_brightness_and_the_size_are_those_of_horizons() {
        // Las Vegas on 21 October 2281 at 1:00 Universal Time, and Washington on 17 August 2277 at 7:00.
        let vegas = sky(Place::LAS_VEGAS, [2281, 10, 20], 17.0);
        let washington = sky(Place::WASHINGTON, [2277, 8, 17], 2.0);
        let size = |body: Body| body.angular_radius.to_degrees() * 7200.0;
        for (body, magnitude, arcseconds) in [
            (vegas.sun, -26.749, 1924.502),
            (vegas.moon.body, -9.885, 1859.167),
            (vegas.planets[0].1, -0.337, 5.134),
            (vegas.planets[1].1, -3.917, 9.712),
            (washington.moon.body, -11.750, 1824.801),
            (washington.planets[0].1, -1.443, 4.962),
            (washington.planets[1].1, -4.453, 24.959),
        ] {
            assert!(
                (body.magnitude - magnitude).abs() < 0.03,
                "{body:?} {magnitude}"
            );
            assert!(
                (size(body) / arcseconds - 1.0).abs() < 0.001,
                "{body:?} {arcseconds}"
            );
        }
    }

    #[test]
    fn the_same_date_and_place_give_these_bits_on_every_system() {
        let sky = sky(Place::LAS_VEGAS, [2281, 10, 19], 21.5);
        let some = [
            sky.sun.direction[1],
            sky.moon.body.direction[0],
            sky.moon.from_map[1][2],
            sky.moon.age_days,
            sky.planets[4].1.magnitude,
            sky.from_stars[2][0],
            refracted(sky.moon.body.direction)[1],
        ]
        .map(f64::to_bits);
        let expected = [
            0xbfe9_ac00_187b_501d,
            0xbfeb_b4e7_9f08_2eb8,
            0x3fe1_5b63_354d_1200,
            0x401b_1d1a_96ef_b1a7,
            0x3fe1_03de_a862_2170,
            0x3fe2_0505_2084_f79c,
            0xbfac_b2ae_9805_0d7d,
        ];
        assert_eq!(some, expected, "{some:#x?}");
    }

    #[test]
    fn the_air_lifts_most_at_the_horizon_and_never_lets_anything_jump() {
        let at = |degrees: f64| {
            let (up, flat) = crate::maths::sin_cos(degrees.to_radians());
            [flat * 0.6, up, flat * 0.8]
        };
        let lift = |degrees: f64| altitude(refracted(at(degrees))).to_degrees() - degrees;
        // Meeus, example 16.a: the sun's lower edge at a true height of 0.5541 degrees is seen 24.618 minutes of arc higher.
        assert!(
            (lift(0.5541) * 60.0 - 24.618).abs() < 0.02,
            "{}",
            lift(0.5541) * 60.0
        );
        assert!(lift(45.0) * 60.0 < 1.1 && lift(-6.0).abs() < 1e-9 && lift(89.99).abs() < 1e-3);
        let mut before = -90.0;
        for tenth in -899..900 {
            let height = f64::from(tenth) / 10.0;
            let seen = height + lift(height);
            assert!(seen > before && seen - before < 0.2, "{height}");
            before = seen;
        }
        // The way along the horizon stays, and straight up stays straight up.
        assert!((azimuth(refracted(at(3.0))) - azimuth(at(3.0))).abs() < 1e-14);
        assert!((refracted([0.0, 1.0, 0.0])[1] - 1.0).abs() < 1e-15);
    }

    #[test]
    fn the_points_of_the_compass_are_a_quarter_turn_apart() {
        let quarter = std::f64::consts::FRAC_PI_2;
        for (direction, turns) in [
            ([0.0, 0.0, -1.0], 0.0),
            ([1.0, 0.0, 0.0], 1.0),
            ([0.0, 0.0, 1.0], 2.0),
            ([-1.0, 0.0, 0.0], 3.0),
        ] {
            assert!((azimuth(direction) - turns * quarter).abs() < 1e-15);
        }
    }
}
