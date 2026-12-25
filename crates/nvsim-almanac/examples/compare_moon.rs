// SPDX-License-Identifier: GPL-3.0-only

//! Compares the moon of every hour of a year with a table of NASA's Scientific Visualization Studio.
//!
//! `cargo run -p nvsim-almanac --example compare_moon -- mooninfo_2021.json`
//!
//! The README says where the table is. It has one line for each hour, and this reads the numbers after the names.

use nvsim_almanac::{Civil, Moment, Moon};

/// The number after `"name":` in a line, or after the first one that follows `within`.
fn number(line: &str, within: &str, name: &str) -> Option<f64> {
    let rest = &line[line.find(within)?..];
    let rest = &rest[rest.find(&format!("\"{name}\":"))? + name.len() + 3..];
    let end = rest.find([',', '}'])?;
    rest[..end].trim().parse().ok()
}

fn moment(line: &str) -> Option<Moment> {
    const MONTHS: &str = "JanFebMarAprMayJunJulAugSepOctNovDec";
    let text = line.split('"').nth(3)?;
    let mut words = text.split([' ', ':']);
    let day = words.next()?.parse().ok()?;
    let month = MONTHS.find(words.next()?)? / 3 + 1;
    let year = words.next()?.parse().ok()?;
    let hour: f64 = words.next()?.parse().ok()?;
    let date = Civil::new(year, u8::try_from(month).ok()?, day, hour * 3600.0).ok()?;
    Some(Moment::new(date, 0.0))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("name the table")?;
    let names = [
        "lit (per cent)",
        "age (days)",
        "size (seconds of arc)",
        "distance (km)",
        "place in the sky (degrees)",
        "sun over: longitude (degrees)",
        "sun over: latitude (degrees)",
        "libration in longitude (degrees)",
        "libration in latitude (degrees)",
        "angle of the axis (degrees)",
    ];
    let mut largest: [(f64, String); 10] = std::array::from_fn(|_| (0.0, String::new()));
    let mut squares = [0.0; 10];
    let mut lines = 0.0;
    for line in std::fs::read_to_string(path)?.lines() {
        let Some(moment) = moment(line) else { continue };
        let of = |within, name| number(line, within, name).ok_or_else(|| line.to_owned());
        let moon = Moon::from_earths_centre(moment);
        let [x, y, z] = moon.body.direction;
        let (up, flat) = of("j2000", "dec")?.to_radians().sin_cos();
        let (across, along) = (of("j2000", "ra")? * 15.0).to_radians().sin_cos();
        let apart = [x - flat * along, y - flat * across, z - up];
        // The point of the moon over which the sun stands: the sun in the frame of the map.
        let map = |column: usize| -> f64 {
            (0..3)
                .map(|row| moon.from_map[row][column] * moon.to_sun[row])
                .sum()
        };
        let turn = |angle: f64| (angle + 180.0).rem_euclid(360.0) - 180.0;
        let apart = [
            moon.lit * 100.0 - of("", "phase")?,
            moon.age_days - of("", "age")?,
            2.0 * moon.body.angular_radius.to_degrees() * 3600.0 - of("", "diameter")?,
            moon.body.distance_km - of("", "distance")?,
            apart.iter().map(|x| x * x).sum::<f64>().sqrt().to_degrees(),
            turn(map(1).atan2(map(0)).to_degrees() - of("subsolar", "lon")?),
            map(2).asin().to_degrees() - of("subsolar", "lat")?,
            moon.libration[0] - of("subearth", "lon")?,
            moon.libration[1] - of("subearth", "lat")?,
            turn(moon.axis_angle.to_degrees() - of("", "posangle")?),
        ];
        lines += 1.0;
        for ((apart, largest), sum) in apart.iter().zip(&mut largest).zip(&mut squares) {
            *sum += apart * apart;
            if apart.abs() > largest.0.abs() {
                *largest = (*apart, line[9..29].to_owned());
            }
        }
    }
    if lines == 0.0 {
        return Err("this file has no hour of NASA's table in it".into());
    }
    println!("{lines} hours");
    for ((name, (size, when)), sum) in names.iter().zip(largest).zip(squares) {
        let usual: f64 = (sum / lines).sqrt();
        println!("{name:34} largest {size:10.4} at {when}, usual {usual:.4}");
    }
    Ok(())
}
