// SPDX-License-Identifier: GPL-3.0-only

//! The moon as a ball: its dark plains where the map has them, turned by its libration, and lit by the sun.

use std::f64::consts::{PI, TAU};
use std::fmt::{self, Write};

use nvsim_almanac::{Moon, turn};

type Vector = [f64; 3];

/// Longitude and latitude in degrees and the radius in degrees of the dark plains. The large ones that are not round are
/// made of several circles. Places and sizes from the Gazetteer of Planetary Nomenclature (IAU and USGS), rounded.
const DARK: [[f64; 3]; 30] = [
    [-15.0, 35.0, 18.0], // Mare Imbrium
    [18.0, 27.0, 11.0],  // Mare Serenitatis
    [31.0, 8.0, 12.5],   // Mare Tranquillitatis
    [59.0, 17.0, 8.0],   // Mare Crisium
    [52.0, -6.0, 9.5],   // Mare Fecunditatis
    [55.0, -15.0, 5.0],
    [35.0, -15.0, 5.5],   // Mare Nectaris
    [-16.0, -20.0, 10.0], // Mare Nubium
    [-39.0, -24.0, 6.5],  // Mare Humorum
    [-23.0, -10.0, 6.0],  // Mare Cognitum
    [-31.0, 7.0, 8.5],    // Mare Insularum
    [-57.0, 18.0, 12.0],  // Oceanus Procellarum
    [-49.0, 4.0, 12.0],
    [-60.0, 35.0, 8.0],
    [-46.0, -8.0, 8.0],
    [-52.0, 46.0, 5.0],
    [4.0, 13.0, 4.0],   // Mare Vaporum
    [1.0, 2.0, 3.5],    // Sinus Medii
    [-8.0, 12.0, 4.5],  // Sinus Aestuum
    [-32.0, 45.0, 4.0], // Sinus Iridum
    [-34.0, 55.0, 3.6], // Mare Frigoris
    [-20.0, 58.0, 3.8],
    [-5.0, 58.0, 4.0],
    [10.0, 57.0, 4.0],
    [24.0, 55.0, 3.8],
    [36.0, 53.0, 3.2],
    [86.0, 13.0, 4.5],  // Mare Marginis
    [87.0, -2.0, 5.0],  // Mare Smythii
    [-68.4, -5.4, 2.6], // Grimaldi
    [-9.4, 51.6, 1.6],  // Plato
];

/// Young craters with bright dust around them, in the same way.
const BRIGHT: [[f64; 3]; 5] = [
    [-11.4, -43.3, 3.4], // Tycho
    [-20.1, 9.6, 2.6],   // Copernicus
    [-38.0, 8.1, 1.6],   // Kepler
    [-47.5, 23.7, 1.7],  // Aristarchus
    [46.9, 16.1, 1.3],   // Proclus
];

fn dot(a: Vector, b: Vector) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

pub(crate) fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `a * by + b * times`.
fn sum(a: Vector, by: f64, b: Vector, times: f64) -> Vector {
    std::array::from_fn(|i| a[i] * by + b[i] * times)
}

fn unit(a: Vector) -> Vector {
    // A length of 0 would only come from two directions that are the same to the last bit.
    let length = dot(a, a).sqrt().max(1e-12);
    a.map(|x| x / length)
}

/// The view of the moon with one direction up.
struct View {
    to_eye: Vector,
    right: Vector,
    up: Vector,
}

impl View {
    /// A point of the ball in the picture, with the radius 1 and y down. A point behind the edge comes to the edge.
    fn see(&self, point: Vector) -> [f64; 2] {
        let near = dot(point, self.to_eye);
        let point = if near < 0.0 {
            unit(sum(point, 1.0, self.to_eye, -near))
        } else {
            point
        };
        [dot(point, self.right), -dot(point, self.up)]
    }

    fn path(&self, points: impl Iterator<Item = Vector>) -> Result<String, fmt::Error> {
        let mut path = String::new();
        for (i, point) in points.enumerate() {
            let [x, y] = self.see(point);
            write!(path, "{}{x:.3} {y:.3}", if i == 0 { 'M' } else { 'L' })?;
        }
        path.push('Z');
        Ok(path)
    }
}

/// A circle on the ball, in the frame of the map.
fn circle([longitude, latitude, radius]: [f64; 3]) -> impl Iterator<Item = Vector> {
    let (up, flat) = latitude.to_radians().sin_cos();
    let (s, c) = longitude.to_radians().sin_cos();
    let middle = [flat * c, flat * s, up];
    let east = [-s, c, 0.0];
    let north = cross(middle, east);
    let (wide, along) = radius.to_radians().sin_cos();
    (0..40).map(move |i| {
        let (a, b) = (f64::from(i) / 40.0 * TAU).sin_cos();
        sum(middle, along, sum(east, a, north, b), wide)
    })
}

/// Draws the moon with this radius at a place of the picture. The direction `above` is up on it, and then it is turned to
/// the right by an angle in degrees. `shade` is the colour of its dark side.
pub(crate) fn draw(
    svg: &mut String,
    moon: &Moon,
    above: Vector,
    [x, y]: [f64; 2],
    radius: f64,
    turned: f64,
    shade: &str,
) -> fmt::Result {
    let towards = moon.body.direction;
    let to_eye = towards.map(|x| -x);
    let right = unit(cross(towards, above));
    let view = View {
        to_eye,
        right,
        up: cross(right, towards),
    };
    write!(
        svg,
        r##"<g transform="translate({x:.2} {y:.2}) rotate({turned:.2}) scale({radius})"><circle r="1" fill="#ece6d6"/>"##
    )?;
    let near =
        |spot: &[f64; 3]| circle(*spot).any(|point| dot(turn(&moon.from_map, point), to_eye) > 0.0);
    for (spots, look) in [
        (&DARK[..], r##"fill="#8f8b84" opacity=".62""##),
        (&BRIGHT[..], r##"fill="#fffdf4" opacity=".8""##),
    ] {
        write!(svg, r#"<g {look} filter="url(#soft)">"#)?;
        for spot in spots.iter().filter(|spot| near(spot)) {
            let points = circle(*spot).map(|point| turn(&moon.from_map, point));
            write!(svg, r#"<path d="{}"/>"#, view.path(points)?)?;
        }
        svg.push_str("</g>");
    }

    // The dark side: along the edge away from the sun, and back along the border between light and dark.
    let corner = unit(cross(to_eye, moon.to_sun));
    let away = unit(sum(to_eye, dot(moon.to_sun, to_eye), moon.to_sun, -1.0));
    let border = cross(moon.to_sun, corner);
    let border = if dot(border, to_eye) < 0.0 {
        border.map(|x| -x)
    } else {
        border
    };
    let half = |over: Vector, back: bool| {
        (0..=40).map(move |i| {
            let angle = f64::from(i) / 40.0 * PI;
            let (s, c) = if back { PI - angle } else { angle }.sin_cos();
            sum(corner, c, over, s)
        })
    };
    let dark = view.path(half(away, false).chain(half(border, true)))?;
    write!(svg, r#"<path d="{dark}" fill="{shade}"/></g>"#)
}
