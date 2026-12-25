// SPDX-License-Identifier: GPL-3.0-only

//! The round map: the horizon is its edge, the zenith its middle, north is up and east is left, as over the head of
//! somebody who looks up with the feet to the south.

use std::f64::consts::{FRAC_PI_2, TAU};
use std::fmt::{self, Write};

use nvsim_almanac::{Planet, Sky, altitude, azimuth, refracted, stars, turn};

use crate::{Wanted, colours, moon, panel};

/// The middle and the radius of the map.
const MIDDLE: [f64; 2] = [500.0, 500.0];
const RADIUS: f64 = 440.0;

/// Where a direction is on the map. What is below the horizon comes outside of its edge.
fn at(direction: [f64; 3]) -> [f64; 2] {
    let away = RADIUS * (1.0 - altitude(direction) / FRAC_PI_2);
    let (east, north) = azimuth(direction).sin_cos();
    [MIDDLE[0] - away * east, MIDDLE[1] - away * north]
}

fn is_up(direction: [f64; 3]) -> bool {
    altitude(direction) > 0.0
}

/// How a name is written.
enum Look<'a> {
    /// Large and in this colour, for sun, moon and planets.
    Body(&'a str),
    /// Small, for a star.
    Star,
}

/// The names that are on the map already, so that none is written over another.
#[derive(Default)]
struct Names(Vec<[f64; 4]>);

impl Names {
    /// Writes a name next to a point, on the side where there is room, or not at all.
    fn write(
        &mut self,
        svg: &mut String,
        name: &str,
        [x, y]: [f64; 2],
        away: f64,
        look: &Look<'_>,
    ) -> fmt::Result {
        // A letter is not measured: this is the width of an average one.
        let (letter, look) = match look {
            Look::Body(fill) => (
                9.6,
                format!(r#"font-size="14" font-weight="bold" fill="{fill}""#),
            ),
            Look::Star => (
                7.6,
                r##"font-size="12" fill="#c3cfee" fill-opacity=".92""##.to_owned(),
            ),
        };
        let wide = letter * f64::from(u32::try_from(name.len()).unwrap_or(0));
        for (left, below) in [
            (x + away, y + 4.5),
            (x - away - wide, y + 4.5),
            (x - wide / 2.0, y + away + 13.0),
            (x - wide / 2.0, y - away - 4.0),
        ] {
            let own = [left, below - 12.0, left + wide, below + 3.0];
            let inside = [
                (own[0], own[1]),
                (own[2], own[1]),
                (own[0], own[3]),
                (own[2], own[3]),
            ]
            .iter()
            .all(|(x, y)| (x - MIDDLE[0]).hypot(y - MIDDLE[1]) < RADIUS - 2.0);
            let free = self.0.iter().all(|other| {
                own[0] > other[2] || own[2] < other[0] || own[1] > other[3] || own[3] < other[1]
            });
            if inside && free {
                self.0.push(own);
                return write!(
                    svg,
                    r#"<text x="{left:.1}" y="{below:.1}" {look}>{name}</text>"#
                );
            }
        }
        Ok(())
    }

    /// Keeps names away from a disc.
    fn keep_free(&mut self, [x, y]: [f64; 2], radius: f64) {
        self.0
            .push([x - radius, y - radius, x + radius, y + radius]);
    }
}

/// A line through the sky, for the parts that are not far below the horizon.
fn line(points: impl Iterator<Item = [f64; 3]>) -> Result<String, fmt::Error> {
    let (mut path, mut goes_on) = (String::new(), false);
    for point in points {
        if altitude(point) > -0.45 {
            let [x, y] = at(point);
            let step = if goes_on { 'L' } else { 'M' };
            write!(path, "{step}{x:.1} {y:.1}")?;
            goes_on = true;
        } else {
            goes_on = false;
        }
    }
    Ok(path)
}

/// A direction in the frame of the stars, from degrees.
fn star_frame(right_ascension: f64, declination: f64) -> [f64; 3] {
    let (up, flat) = declination.to_radians().sin_cos();
    let (s, c) = right_ascension.to_radians().sin_cos();
    [flat * c, flat * s, up]
}

/// The circle through the sky whose pole this is, from `from` degrees to `to` degrees after its beginning.
fn circle(
    beginning: [f64; 3],
    pole: [f64; 3],
    from: i32,
    to: i32,
) -> impl Iterator<Item = [f64; 3]> {
    let side = moon::cross(pole, beginning);
    (from..=to).step_by(3).map(move |degree| {
        let (s, c) = (f64::from(degree) / 360.0 * TAU).sin_cos();
        std::array::from_fn(|i| beginning[i] * c + side[i] * s)
    })
}

/// The whole picture.
pub(crate) fn picture(wanted: &Wanted) -> Result<String, fmt::Error> {
    let sky = Sky::at(wanted.date, wanted.place);
    let sun = altitude(refracted(sky.sun.direction)).to_degrees();
    let mut svg = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1400 1000" font-family="'DejaVu Sans', Verdana, sans-serif">"#,
    );
    frame(&mut svg, &sky, sun)?;
    svg.push_str(r#"<g clip-path="url(#map)">"#);
    let night = ((colours::faintest(sun) - 2.0) / 4.5).clamp(0.0, 1.0);
    if night > 0.0 {
        milky_way(&mut svg, &sky, night)?;
    }
    lines(&mut svg, &sky)?;

    let mut names = Names::default();
    let moon_at = refracted(sky.moon.body.direction);
    if is_up(moon_at) {
        names.keep_free(at(moon_at), 15.0);
    }
    bodies(&mut svg, &sky, sun, &mut names)?;
    star_field(&mut svg, &sky, wanted.date.year(), sun, &mut names)?;
    if is_up(moon_at) {
        let place = at(moon_at);
        // The zenith is up on the moon, and it is the middle of the map.
        let turned = (MIDDLE[0] - place[0])
            .atan2(place[1] - MIDDLE[1])
            .to_degrees();
        // By day the dark side has the colour of the sky, by night a little of the light of the Earth.
        let shade = if sun > -6.0 {
            colours::sky_at(sun, moon_at[1]).to_string()
        } else {
            "rgb(26,34,62)".to_owned()
        };
        moon::draw(
            &mut svg,
            &sky.moon,
            [0.0, 1.0, 0.0],
            place,
            13.0,
            turned,
            &shade,
        )?;
        names.write(&mut svg, "Moon", place, 19.0, &Look::Body("#fff6dc"))?;
    }
    svg.push_str("</g>");
    compass(&mut svg)?;
    panel::write(&mut svg, wanted, &sky)?;
    svg.push_str("</svg>");
    Ok(svg)
}

/// The page, the sky behind everything, and the light around the sun.
fn frame(svg: &mut String, sky: &Sky, sun: f64) -> fmt::Result {
    let [overhead, horizon] = colours::sky(sun);
    let [x, y] = MIDDLE;
    let [sun_x, sun_y] = at(refracted(sky.sun.direction));
    write!(
        svg,
        r##"<defs>
<radialGradient id="sky"><stop offset="0" stop-color="{overhead}"/><stop offset="{}" stop-color="{overhead}"/><stop offset="1" stop-color="{horizon}"/></radialGradient>
<radialGradient id="glow" gradientUnits="userSpaceOnUse" cx="{sun_x:.1}" cy="{sun_y:.1}" r="430"><stop offset="0" stop-color="#ffb066" stop-opacity="{strong:.2}"/><stop offset=".45" stop-color="#ff8a5c" stop-opacity="{weak:.2}"/><stop offset="1" stop-color="#ff7a60" stop-opacity="0"/></radialGradient>
<radialGradient id="sun"><stop offset="0" stop-color="#fffdf0"/><stop offset=".16" stop-color="#fff3b8"/><stop offset=".2" stop-color="#ffeeb0" stop-opacity=".6"/><stop offset="1" stop-color="#fff0c0" stop-opacity="0"/></radialGradient>
<clipPath id="map"><circle cx="{x}" cy="{y}" r="{RADIUS}"/></clipPath>
<filter id="milk" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="17"/></filter>
<filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation=".018"/></filter>
</defs>
<rect width="1400" height="1000" fill="#060a17"/>
<circle cx="{x}" cy="{y}" r="{RADIUS}" fill="url(#sky)"/>
<circle cx="{x}" cy="{y}" r="{RADIUS}" fill="url(#glow)"/>
"##,
        colours::EVEN,
        strong = colours::glow(sun),
        weak = colours::glow(sun) * 0.45,
    )
}

/// The band of the Milky Way, along the plane of the galaxy and brighter towards its middle (the frame of the IAU of 1958:
/// pole at 192.86 and 27.13 degrees, middle at 266.41 and -28.94 degrees in the year 2000).
fn milky_way(svg: &mut String, sky: &Sky, night: f64) -> fmt::Result {
    let (pole, middle) = (star_frame(192.859, 27.128), star_frame(266.405, -28.936));
    let part =
        |from, to| line(circle(middle, pole, from, to).map(|point| turn(&sky.from_stars, point)));
    write!(
        svg,
        r##"<g filter="url(#milk)" fill="none" stroke="#a9b8e6" stroke-linecap="round" stroke-linejoin="round" opacity="{night:.2}">"##
    )?;
    for (from, to, wide, strong) in [
        (-180, 180, 74, 0.13),
        (-180, 180, 34, 0.12),
        (-75, 75, 62, 0.13),
        (-30, 30, 74, 0.15),
    ] {
        let path = part(from, to)?;
        if !path.is_empty() {
            write!(
                svg,
                r#"<path d="{path}" stroke-width="{wide}" stroke-opacity="{strong}"/>"#
            )?;
        }
    }
    svg.push_str("</g>");
    Ok(())
}

/// Rings at 30 and 60 degrees, the lines from north to south and from east to west, and the path of the sun in a year.
fn lines(svg: &mut String, sky: &Sky) -> fmt::Result {
    let [x, y] = MIDDLE;
    write!(
        svg,
        r##"<g fill="none" stroke="#ffffff" stroke-opacity=".11"><circle cx="{x}" cy="{y}" r="{:.1}"/><circle cx="{x}" cy="{y}" r="{:.1}"/><path d="M{x} {}V{}M{} {y}H{}"/></g>"##,
        RADIUS / 3.0,
        RADIUS * 2.0 / 3.0,
        y - RADIUS,
        y + RADIUS,
        x - RADIUS,
        x + RADIUS,
    )?;
    let ecliptic = circle([1.0, 0.0, 0.0], star_frame(270.0, 90.0 - 23.439), 0, 360);
    let path = line(ecliptic.map(|point| turn(&sky.from_stars, point)))?;
    write!(
        svg,
        r##"<path d="{path}" fill="none" stroke="#ffd37a" stroke-opacity=".38" stroke-dasharray="2 6"/>"##
    )
}

/// The sun and the planets.
fn bodies(svg: &mut String, sky: &Sky, sun: f64, names: &mut Names) -> fmt::Result {
    let direction = refracted(sky.sun.direction);
    if is_up(direction) {
        let [x, y] = at(direction);
        write!(
            svg,
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="82" fill="url(#sun)"/>"#
        )?;
        names.keep_free([x, y], 16.0);
        names.write(svg, "Sun", [x, y], 21.0, &Look::Body("#3d3000"))?;
    }
    for (planet, body) in sky.planets {
        let direction = refracted(body.direction);
        if !is_up(direction) || body.magnitude > colours::faintest(sun) {
            continue;
        }
        let [x, y] = at(direction);
        let radius = (3.6 - 0.5 * body.magnitude).clamp(2.6, 6.0);
        let tint = tint(planet);
        write!(
            svg,
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="{:.1}" fill="{tint}" opacity=".22"/><circle cx="{x:.1}" cy="{y:.1}" r="{radius:.1}" fill="{tint}"/>"#,
            radius * 2.1
        )?;
        names.keep_free([x, y], radius + 1.0);
        names.write(
            svg,
            planet.name(),
            [x, y],
            radius * 2.1 + 3.0,
            &Look::Body(tint),
        )?;
    }
    Ok(())
}

pub(crate) const fn tint(planet: Planet) -> &'static str {
    match planet {
        Planet::Mercury => "#d8cfc2",
        Planet::Venus => "#fff7d6",
        Planet::Mars => "#ff9c70",
        Planet::Jupiter => "#ffe0ae",
        Planet::Saturn => "#f0d68e",
    }
}

/// The stars, larger when they are brighter, and the names of the brightest.
fn star_field(svg: &mut String, sky: &Sky, year: i32, sun: f64, names: &mut Names) -> fmt::Result {
    let faintest = colours::faintest(sun);
    let mut to_write = Vec::new();
    for star in stars(year) {
        let magnitude = f64::from(star.magnitude);
        let direction = refracted(turn(&sky.from_stars, star.direction));
        if magnitude > faintest || !is_up(direction) {
            continue;
        }
        let [x, y] = at(direction);
        let radius = 0.45 * 10_f64.powf((6.5 - magnitude) * 0.13);
        let strong = (1.35 - 0.17 * magnitude).clamp(0.25, 1.0);
        write!(
            svg,
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="{radius:.2}" fill="{}" opacity="{strong:.2}"/>"#,
            colours::star(f64::from(star.colour))
        )?;
        if let Some(name) = star.name
            && (magnitude < 2.05 || name == "Polaris")
        {
            to_write.push((name, [x, y], radius));
        }
    }
    for (name, place, radius) in to_write {
        names.write(svg, name, place, radius + 4.0, &Look::Star)?;
    }
    Ok(())
}

/// The points of the compass around the edge.
fn compass(svg: &mut String) -> fmt::Result {
    let [x, y] = MIDDLE;
    write!(
        svg,
        r##"<circle cx="{x}" cy="{y}" r="{RADIUS}" fill="none" stroke="#8fa2cf" stroke-width="1.5"/>"##
    )?;
    for (eighth, name) in (0_u8..).zip(["N", "NE", "E", "SE", "S", "SW", "W", "NW"]) {
        let (east, north) = (f64::from(eighth) / 8.0 * TAU).sin_cos();
        let main = eighth % 2 == 0;
        let (size, colour) = if main {
            (24, "#eef2ff")
        } else {
            (15, "#93a3c8")
        };
        write!(
            svg,
            r#"<text x="{:.1}" y="{:.1}" font-size="{size}" fill="{colour}" text-anchor="middle">{name}</text>"#,
            x - (RADIUS + 27.0) * east,
            y - (RADIUS + 27.0) * north + f64::from(size) * 0.36,
        )?;
    }
    Ok(())
}
