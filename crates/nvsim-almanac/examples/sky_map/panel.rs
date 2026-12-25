// SPDX-License-Identifier: GPL-3.0-only

//! What stands next to the map in words.

use std::fmt::{self, Write};

use nvsim_almanac::{Body, Civil, Place, Sky, altitude, azimuth, refracted, turn};

use crate::{Wanted, chart, moon};

const LEFT: f64 = 1010.0;

/// Every hour of the day at which the upper edge of a body goes through the horizon, and whether it rises there.
fn rise_and_set(date: Civil, place: Place, body: impl Fn(&Sky) -> Body) -> Vec<(bool, f64)> {
    let is_up = |hour: f64| {
        let date = Civil::new(date.year(), date.month(), date.day(), hour * 3600.0).ok()?;
        let body = body(&Sky::at(date, place));
        Some(altitude(refracted(body.direction)) + body.angular_radius > 0.0)
    };
    let mut found = Vec::new();
    // Every ten minutes, and the last instant of the day.
    let hours: Vec<f64> = (0..144)
        .map(|i| f64::from(i) / 6.0)
        .chain([23.9999])
        .collect();
    for pair in hours.windows(2) {
        let (Some(before), Some(after)) = (is_up(pair[0]), is_up(pair[1])) else {
            continue;
        };
        if before != after {
            let (mut first, mut last) = (pair[0], pair[1]);
            for _ in 0..12 {
                let middle = f64::midpoint(first, last);
                if is_up(middle) == Some(before) {
                    first = middle;
                } else {
                    last = middle;
                }
            }
            found.push((after, last));
        }
    }
    found
}

/// An hour with its fraction as hours and minutes.
fn clock(hour: f64) -> String {
    let minutes = (hour * 60.0).round().min(1439.0);
    format!("{:02.0}:{:02.0}", (minutes / 60.0).floor(), minutes % 60.0)
}

fn times(found: &[(bool, f64)]) -> String {
    if found.is_empty() {
        return "neither rises nor sets on this day".to_owned();
    }
    let words: Vec<String> = found
        .iter()
        .map(|(rises, hour)| {
            let what = if *rises { "rises" } else { "sets" };
            format!("{what} {}", clock(*hour))
        })
        .collect();
    words.join(", ")
}

/// Where something is, in words.
fn position(body: &Body) -> String {
    const POINTS: [&str; 8] = [
        "north",
        "northeast",
        "east",
        "southeast",
        "south",
        "southwest",
        "west",
        "northwest",
    ];
    let direction = refracted(body.direction);
    let height = altitude(direction).to_degrees();
    if height <= 0.0 {
        return "below the horizon".to_owned();
    }
    let eighth = azimuth(direction).to_degrees() / 45.0;
    let point = POINTS
        .iter()
        .zip(0_u8..)
        .find(|(_, i)| (eighth - f64::from(*i)).abs() <= 0.5)
        .map_or("north", |(point, _)| point);
    format!("{height:.0}° high in the {point}")
}

fn degrees(value: f64, [positive, negative]: [&str; 2]) -> String {
    let side = if value < 0.0 { negative } else { positive };
    format!("{:.2}° {side}", value.abs())
}

/// Writes a line and gives the next one its height.
fn text(svg: &mut String, y: &mut f64, size: f64, colour: &str, words: &str) -> fmt::Result {
    *y += size * 1.55;
    write!(
        svg,
        r#"<text x="{LEFT}" y="{y:.1}" font-size="{size}" fill="{colour}">{words}</text>"#
    )
}

pub(crate) fn write(svg: &mut String, wanted: &Wanted, sky: &Sky) -> fmt::Result {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const STRONG: &str = "#f1f4ff";
    const PLAIN: &str = "#b8c4e2";
    const HEAD: &str = "#ffd37a";

    let Wanted { name, place, date } = wanted;
    let mut y = 40.0;
    let month = MONTHS[usize::from(date.month()) - 1];
    text(svg, &mut y, 34.0, STRONG, name)?;
    let when = format!(
        "{} {month} {}, {}",
        date.day(),
        date.year(),
        clock(date.seconds() / 3600.0)
    );
    text(svg, &mut y, 21.0, STRONG, &when)?;
    let where_ = format!(
        "{}, {}, UTC{:+}",
        degrees(place.latitude, ["N", "S"]),
        degrees(place.longitude, ["E", "W"]),
        place.hours_from_utc
    );
    text(svg, &mut y, 14.0, PLAIN, &where_)?;

    let seen = &sky.moon;
    // As the eye sees it when it is up, and with the north up when it is not.
    let above = if altitude(refracted(seen.body.direction)) > 0.0 {
        [0.0, 1.0, 0.0]
    } else {
        turn(&sky.from_stars, [0.0, 0.0, 1.0])
    };
    moon::draw(
        svg,
        seen,
        above,
        [LEFT + 105.0, y + 135.0],
        100.0,
        0.0,
        "rgba(10,15,34,.93)",
    )?;
    y += 250.0;
    let phase = seen.phase.name();
    let phase = format!("{}{}", phase[..1].to_uppercase(), &phase[1..]);
    text(svg, &mut y, 21.0, STRONG, &phase)?;
    let lit = format!(
        "{:.0} per cent lit, {:.1} days old",
        seen.lit * 100.0,
        seen.age_days
    );
    text(svg, &mut y, 14.0, PLAIN, &lit)?;
    let thousands = (seen.body.distance_km / 1000.0).floor();
    let far = format!(
        "{thousands:.0},{:03.0} km away, {}",
        (seen.body.distance_km - thousands * 1000.0).floor(),
        position(&seen.body)
    );
    text(svg, &mut y, 14.0, PLAIN, &far)?;
    let moon_times = times(&rise_and_set(*date, *place, |sky| sky.moon.body));
    text(svg, &mut y, 14.0, PLAIN, &moon_times)?;

    y += 16.0;
    text(svg, &mut y, 16.0, HEAD, "Sun")?;
    text(svg, &mut y, 14.0, PLAIN, &position(&sky.sun))?;
    text(
        svg,
        &mut y,
        14.0,
        PLAIN,
        &times(&rise_and_set(*date, *place, |sky| sky.sun)),
    )?;

    y += 16.0;
    text(svg, &mut y, 16.0, HEAD, "Planets")?;
    for (planet, body) in sky.planets {
        let words = format!(
            r#"<tspan fill="{}">{}</tspan><tspan x="{}">{}</tspan>"#,
            chart::tint(planet),
            planet.name(),
            LEFT + 78.0,
            position(&body)
        );
        text(svg, &mut y, 14.0, PLAIN, &words)?;
    }

    y = 928.0;
    for words in [
        "North is up and east is left, as when one looks up.",
        "Sun and moon are drawn larger than they are.",
        "The dotted line is the path of the sun in a year.",
    ] {
        text(svg, &mut y, 11.0, "#7485ae", words)?;
    }
    Ok(())
}
