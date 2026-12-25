// SPDX-License-Identifier: GPL-3.0-only

//! The fixed stars that an eye can see.
//!
//! `data/stars.txt` holds them as numbers. `notices/bright-stars/` says where they come from, under which terms, and how the
//! file was made.

use crate::maths::{Vector, arcseconds, cross, from_angles, plus, scaled, unit};

/// One star in a line: right ascension and declination in degrees for the year 2000, its own motion in a year to the east
/// and to the north in thousandths of a second of arc, its magnitude, its colour, and for some a name.
const TABLE: &str = include_str!("../data/stars.txt");

/// A fixed star.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    /// Where it is in the equator of the year 2000: x to the equinox, z to the north pole. The length is 1.
    /// [`Sky::from_stars`](crate::Sky::from_stars) turns it to the horizon.
    pub direction: [f64; 3],
    /// How bright it is; less is brighter. The brightest has -1.5, and an eye sees 6.5 in a very dark night.
    pub magnitude: f32,
    /// Its colour as the difference B-V: about -0.3 is blue, 0 white, 0.6 yellow like the sun, and 1.6 red.
    pub colour: f32,
    /// The name of a very bright or well known star.
    pub name: Option<&'static str>,
}

/// Every star that an eye can see, the brightest first, where it is in that year. Stars move on their own, and the fastest
/// of these go the width of the moon in some centuries.
pub fn stars(year: i32) -> impl Iterator<Item = Star> {
    let years = f64::from(year) - 2000.0;
    TABLE.lines().filter_map(move |line| star(line, years))
}

/// The star of a line, or nothing for a comment.
fn star(line: &'static str, years: f64) -> Option<Star> {
    let mut words = line.splitn(7, ' ');
    let mut number = || words.next()?.parse::<f64>().ok();
    let (right_ascension, declination) = (number()?.to_radians(), number()?.to_radians());
    let own_motion = [number()?, number()?].map(|motion| arcseconds(motion / 1000.0));
    let magnitude = words.next()?.parse().ok()?;
    let colour = words.next()?.parse().ok()?;
    Some(Star {
        direction: moved(
            from_angles(right_ascension, declination, 1.0),
            own_motion,
            years,
        ),
        magnitude,
        colour,
        name: words.next(),
    })
}

/// A direction after some years of a motion to the east and to the north, in radians a year, along a straight line in space.
fn moved(from: Vector, [to_east, to_north]: [f64; 2], years: f64) -> Vector {
    let east = unit(cross([0.0, 0.0, 1.0], from));
    let north = cross(from, east);
    let way = plus(scaled(east, to_east), scaled(north, to_north));
    unit(plus(from, scaled(way, years)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maths::{angle_between, to_angles};

    fn named(name: &str, year: i32) -> Star {
        stars(year)
            .find(|star| star.name == Some(name))
            .expect("it has a name")
    }

    #[test]
    fn every_line_is_a_star_or_a_comment() {
        let lines = TABLE.lines().filter(|line| !line.starts_with('#')).count();
        assert_eq!(stars(2000).count(), lines);
        assert_eq!(lines, 8266);
        for line in TABLE.lines().filter(|line| !line.starts_with('#')) {
            let place: Vec<f64> = line.split(' ').take(2).flat_map(str::parse).collect();
            assert!((0.0..360.0).contains(&place[0]), "{line}");
            assert!((-90.0..90.0).contains(&place[1]), "{line}");
        }
    }

    #[test]
    fn the_brightest_comes_first_and_none_is_too_faint() {
        let all: Vec<Star> = stars(2281).collect();
        assert!(all.is_sorted_by(|a, b| a.magnitude <= b.magnitude));
        assert_eq!(all[0].name, Some("Sirius"));
        for star in &all {
            assert!((-1.5..=6.5).contains(&star.magnitude), "{star:?}");
            assert!((-0.4..=4.0).contains(&star.colour), "{star:?}");
            let [x, y, z] = star.direction;
            assert!((x * x + y * y + z * z - 1.0).abs() < 1e-14, "{star:?}");
        }
    }

    #[test]
    fn a_name_is_there_once() {
        let mut names: Vec<&str> = stars(2281).filter_map(|star| star.name).collect();
        assert_eq!(names.len(), 89);
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 89);
        assert!(names.contains(&"Alpha Centauri") && names.contains(&"Kaus Australis"));
    }

    #[test]
    fn well_known_stars_stand_where_every_atlas_has_them() {
        // Right ascension in hours and declination in degrees for the year 2000, and the magnitude.
        for (name, hours, degrees, magnitude) in [
            ("Vega", 18.6156, 38.784, 0.03),
            ("Polaris", 2.5303, 89.264, 2.0),
            ("Antares", 16.4901, -26.432, 1.0),
            ("Betelgeuse", 5.9195, 7.407, 0.5),
        ] {
            let star = named(name, 2000);
            let (ascension, declination) = to_angles(star.direction);
            assert!(
                (ascension.to_degrees() / 15.0 - hours).abs() < 1e-3,
                "{name}"
            );
            assert!((declination.to_degrees() - degrees).abs() < 1e-3, "{name}");
            assert!((star.magnitude - magnitude).abs() < 0.15, "{name}");
        }
        // Red, white and blue.
        assert!(named("Antares", 2000).colour > 1.5);
        assert!(named("Vega", 2000).colour.abs() < 0.1);
        assert!(named("Spica", 2000).colour < -0.2);
    }

    #[test]
    fn a_star_moves_on_its_own_over_the_centuries() {
        // Arcturus goes 2.279 seconds of arc a year, most of it to the south, and Deneb hardly moves.
        let gone = |name| {
            let way = angle_between(named(name, 2000).direction, named(name, 2281).direction);
            way.to_degrees() * 3600.0 / 281.0
        };
        assert!(
            (gone("Arcturus") - 2.279).abs() < 0.002,
            "{}",
            gone("Arcturus")
        );
        assert!(gone("Deneb") < 0.01);
        let north = |year| named("Arcturus", year).direction[2];
        assert!(north(2281) < north(2000));
    }

    #[test]
    fn a_line_that_is_cut_off_is_no_star() {
        assert_eq!(star("101.28716 -16.71612 -546 -1223 -1.46", 0.0), None);
        assert_eq!(star("", 0.0), None);
        let without_name = star("101.28716 -16.71612 -546 -1223 -1.46 0.00", 0.0);
        assert_eq!(without_name.expect("it is whole").name, None);
    }
}
