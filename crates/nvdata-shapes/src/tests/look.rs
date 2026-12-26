// SPDX-License-Identifier: GPL-3.0-only
//! Draws shapes without a graphics card, for the tests and for the example.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    dead_code,
    reason = "it draws small pictures, and the tests, the example and the benchmark each use a part of it"
)]

use nvdata_shapes::Shape;

use super::made::Sheet;

/// From where a shape is looked at.
#[derive(Debug, Clone, Copy)]
pub enum View {
    Front,
    Side,
    Above,
    /// From the front, from a place to the right that is higher.
    Corner,
}

impl View {
    /// What is right in the picture, what is up, and what is towards the one who looks.
    fn ways(self) -> [[f64; 3]; 3] {
        match self {
            Self::Front => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            Self::Side => [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
            Self::Above => [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]],
            Self::Corner => [
                [0.8, 0.0, -0.6],
                [-0.18, 0.954, -0.24],
                [0.5724, 0.3, 0.7632],
            ],
        }
    }
}

/// A drawn picture: the colour of each pixel, and whether something is there.
pub struct Drawn {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<[f64; 3]>,
    pub is_seen: Vec<bool>,
}

const LIGHT: [f64; 3] = [-0.4767, 0.7628, 0.4370];

fn dot(one: [f64; 3], other: [f64; 3]) -> f64 {
    one[0] * other[0] + one[1] * other[1] + one[2] * other[2]
}

/// Draws the shapes, each with its picture. `middle` of the shape is in the middle, and a length of 1 is `scale` pixels.
pub fn draw(
    shapes: &[(&Shape, &Sheet)],
    view: View,
    size: [usize; 2],
    middle: [f64; 3],
    scale: f64,
) -> Drawn {
    let [width, height] = size;
    let [right, up, near] = view.ways();
    let mut depth = vec![f64::NEG_INFINITY; width * height];
    let mut drawn = Drawn {
        width,
        height,
        rgb: vec![[0.80, 0.84, 0.88]; width * height],
        is_seen: vec![false; width * height],
    };
    let half = [width as f64 / 2.0, height as f64 / 2.0];
    for (shape, sheet) in shapes {
        for triangle in &shape.triangles {
            let corners = triangle.map(|corner| shape.corners[corner as usize]);
            let points = corners.map(|corner| {
                let place: [f64; 3] =
                    std::array::from_fn(|at| f64::from(corner.place[at]) - middle[at]);
                [
                    half[0] + dot(place, right) * scale,
                    half[1] - dot(place, up) * scale,
                    dot(place, near),
                ]
            });
            let turn = |one: [f64; 3], other: [f64; 3], x: f64, y: f64| {
                (other[0] - one[0]) * (y - one[1]) - (other[1] - one[1]) * (x - one[0])
            };
            let whole = turn(points[0], points[1], points[2][0], points[2][1]);
            if whole.abs() < 1e-9 {
                continue;
            }
            let range = |axis: usize, end: usize| {
                let sides = points.map(|point| point[axis]);
                let low = sides.iter().copied().fold(f64::INFINITY, f64::min).max(0.0);
                let high = sides.iter().copied().fold(0.0, f64::max);
                low as usize..(high.ceil() as usize).min(end)
            };
            for y in range(1, height) {
                for x in range(0, width) {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let parts = [
                        turn(points[1], points[2], px, py) / whole,
                        turn(points[2], points[0], px, py) / whole,
                        turn(points[0], points[1], px, py) / whole,
                    ];
                    if parts.iter().any(|part| *part < -1e-9) {
                        continue;
                    }
                    let of = |value: [f64; 3]| dot(value, parts);
                    let pixel = y * width + x;
                    let front = of(points.map(|point| point[2]));
                    if front <= depth[pixel] {
                        continue;
                    }
                    let look = |axis: usize, end: u32| {
                        let at = of(corners.map(|corner| f64::from(corner.picture[axis])));
                        ((at * f64::from(end)).max(0.0) as u32).min(end - 1)
                    };
                    let (u, v) = (look(0, sheet.width), look(1, sheet.height));
                    if !sheet.is_seen(u, v) {
                        continue;
                    }
                    depth[pixel] = front;
                    drawn.is_seen[pixel] = true;
                    let normal: [f64; 3] = std::array::from_fn(|at| {
                        of(corners.map(|corner| f64::from(corner.normal[at])))
                    });
                    let long = dot(normal, normal).sqrt().max(1e-9);
                    let turn = if dot(normal, near) < 0.0 { -1.0 } else { 1.0 };
                    let light = 0.45 + 0.75 * (dot(normal, LIGHT) * turn / long).max(0.0);
                    let from = ((v * sheet.width + u) * 4) as usize;
                    drawn.rgb[pixel] = std::array::from_fn(|at| {
                        let tint = of(corners.map(|corner| f64::from(corner.tint[at])));
                        // A tint is for light, and a colour of a picture is about the root of it.
                        f64::from(sheet.rgba[from + at]) / 255.0 * tint.sqrt() * light
                    });
                }
            }
        }
    }
    drawn
}

/// Draws shapes from the front, as large as the flat picture on a card of this size, and compares: which share of the picture
/// has something of the shape within so many pixels, and how much of the shape has nothing of the picture there.
pub fn compare(
    shapes: &[(&Shape, &Sheet)],
    flat: &Sheet,
    size: [f32; 2],
    within: usize,
) -> [f64; 2] {
    let high = f64::from(size[1]);
    let pixels = [flat.width as usize, flat.height as usize];
    let scale = f64::from(flat.height) / high;
    let seen = |shapes: &[(&Shape, &Sheet)]| {
        draw(shapes, View::Front, pixels, [0.0, high / 2.0, 0.0], scale).is_seen
    };
    let front = seen(shapes);
    let card = seen(&[(&super::made::card(size), flat)]);
    let is_near = |other: &[bool], pixel: usize| {
        let (x, y) = (pixel % pixels[0], pixel / pixels[0]);
        let around = |at: usize, end: usize| at.saturating_sub(within)..(at + within + 1).min(end);
        around(y, pixels[1]).any(|y| around(x, pixels[0]).any(|x| other[y * pixels[0] + x]))
    };
    let count = |of: &[bool], with: &[bool], is_wanted: bool| {
        let all = (0..of.len()).filter(|pixel| of[*pixel]);
        all.filter(|pixel| is_near(with, *pixel) == is_wanted)
            .count() as f64
    };
    let all = card.iter().filter(|is_seen| **is_seen).count() as f64;
    [
        count(&card, &front, true) / all,
        count(&front, &card, false) / all,
    ]
}

/// How wide something is that is drawn, in the unit of the shape.
pub fn width(shapes: &[(&Shape, &Sheet)], view: View, size: [f32; 2]) -> f64 {
    let long = f64::from(size[0].max(size[1]));
    let drawn = draw(
        shapes,
        view,
        [200, 200],
        [0.0, f64::from(size[1]) / 2.0, 0.0],
        100.0 / long,
    );
    let is_seen = |column: &usize| (0..200).any(|row| drawn.is_seen[row * 200 + column]);
    let columns: Vec<usize> = (0..200).filter(is_seen).collect();
    columns
        .last()
        .map_or(0.0, |last| (last - columns[0] + 1) as f64)
        / 100.0
        * long
}
