// SPDX-License-Identifier: GPL-3.0-only

//! Compares the sky over a place with tables of Horizons, the service of NASA's Jet Propulsion Laboratory.
//!
//! `cargo run -p nvsim-almanac --example compare_horizons -- table.txt …`
//!
//! The README says how to ask for the tables. Horizons holds the difference between Terrestrial and Universal Time at its
//! value of today for every year to come, so the last column of the table is used in place of the forecast.

use nvsim_almanac::{Body, Civil, Moment, Place, Planet, Sky, altitude, azimuth};

const NAMES: [&str; 8] = [
    "place (degrees)",
    "distance (per cent)",
    "size (seconds of arc)",
    "brightness (magnitudes)",
    "lit (per cent)",
    "libration in longitude (degrees)",
    "libration in latitude (degrees)",
    "angle of the axis (degrees)",
];

/// The largest differences, one for each of the names, and when they were.
type Largest = [(f64, String); 8];

fn moment(text: &str) -> Option<Moment> {
    const MONTHS: &str = "JanFebMarAprMayJunJulAugSepOctNovDec";
    let words: Vec<&str> = text.trim().split(['-', ' ', ':']).collect();
    let [year, month, day, hour, minute] = words[..] else {
        return None;
    };
    let month = u8::try_from(MONTHS.find(month)? / 3 + 1).ok()?;
    let seconds = hour.parse::<f64>().ok()? * 3600.0 + minute.parse::<f64>().ok()? * 60.0;
    let date = Civil::new(year.parse().ok()?, month, day.parse().ok()?, seconds).ok()?;
    Some(Moment::new(date, 0.0))
}

fn apart(body: &Body, azimuth: f64, altitude: f64) -> f64 {
    let (up, flat) = altitude.to_radians().sin_cos();
    let (east, north) = azimuth.to_radians().sin_cos();
    let [x, y, z] = body.direction;
    let apart = [x - flat * east, y - up, z + flat * north];
    2.0 * (apart.iter().map(|x| x * x).sum::<f64>().sqrt() / 2.0)
        .asin()
        .to_degrees()
}

fn compare(table: &str) -> Option<(&str, Largest)> {
    let after = |name: &str| Some(table[table.find(name)?..].split_once(':')?.1);
    let target = after("Target body name")?.split_whitespace().next()?;
    let mut place = after("Center geodetic")?.split(['{', ',']);
    let place = Place {
        longitude: place.next()?.trim().parse().ok()?,
        latitude: place.next()?.trim().parse().ok()?,
        hours_from_utc: 0.0,
    };
    let mut largest: Largest = std::array::from_fn(|_| (0.0, String::new()));
    let lines = table.split_once("$$SOE")?.1.split_once("$$EOE")?.0;
    for line in lines.trim().lines() {
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        // A cell without a number stands for something that Horizons does not know in that year.
        let cell = |i: usize| cells.get(i)?.parse::<f64>().ok();
        let moment = moment(cells[0])?.with_delta_t(cell(17)?);
        let sky = Sky::seen(moment, place);
        let body = match target {
            "Sun" => sky.sun,
            "Moon" => sky.moon.body,
            _ => {
                sky.planets
                    .iter()
                    .find(|(planet, _)| planet.name() == target)?
                    .1
            }
        };
        let moon = (target == "Moon").then_some(sky.moon);
        let turn = |angle: f64| (angle + 180.0).rem_euclid(360.0) - 180.0;
        let found = [
            Some(apart(&body, cell(3)?, cell(4)?)),
            cell(15).map(|km| (body.distance_km / km - 1.0) * 100.0),
            cell(8).map(|size| 2.0 * body.angular_radius.to_degrees() * 3600.0 - size),
            cell(5).map(|magnitude| body.magnitude - magnitude),
            moon.and_then(|moon| Some(moon.lit * 100.0 - cell(7)?)),
            moon.and_then(|moon| Some(turn(moon.libration[0] - cell(9)?))),
            moon.and_then(|moon| Some(moon.libration[1] - cell(10)?)),
            moon.and_then(|moon| Some(turn(moon.axis_angle.to_degrees() - cell(13)?))),
        ];
        for (found, largest) in found.iter().zip(&mut largest) {
            if let Some(found) = found
                && found.abs() > largest.0.abs()
            {
                let [height, way] = [altitude(body.direction), azimuth(body.direction)];
                *largest = (
                    *found,
                    format!(
                        "{} (height {:.0}, azimuth {:.0})",
                        cells[0],
                        height.to_degrees(),
                        way.to_degrees()
                    ),
                );
            }
        }
    }
    Some((target, largest))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let known = |target: &str| {
        ["Sun", "Moon"].contains(&target) || Planet::ALL.iter().any(|p| p.name() == target)
    };
    for path in std::env::args().skip(1) {
        let table = std::fs::read_to_string(&path)?;
        let (target, largest) =
            compare(&table).ok_or_else(|| format!("{path} is no such table"))?;
        assert!(known(target), "{target} is not in this sky");
        println!("{target}, {path}");
        for (name, (size, when)) in NAMES.iter().zip(largest) {
            if !when.is_empty() {
                println!("  {name:34} {size:9.4} at {when}");
            }
        }
    }
    Ok(())
}
