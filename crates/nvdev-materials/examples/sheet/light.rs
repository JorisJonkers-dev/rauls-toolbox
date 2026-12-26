// SPDX-License-Identifier: GPL-3.0-only

//! A wall and a ball in the afternoon sun.

use nvdev_materials::Pictures;
use nvdev_materials::nvdata_dds::Image;

type Vector = [f32; 3];

/// Where the sun is: from the upper left, in front of the wall. Down is the second number.
const SUN: Vector = [-0.62, -0.52, 0.59];

/// Pixels beside each other.
pub struct Canvas {
    pub wide: usize,
    pub pixels: Vec<[u8; 3]>,
}

impl Canvas {
    pub fn new(wide: usize, high: usize) -> Self {
        let pixels = vec![[46, 48, 52]; wide * high];
        Self { wide, pixels }
    }

    pub fn put(&mut self, [x, y]: [usize; 2], other: &Self) {
        for (number, row) in other.pixels.chunks(other.wide).enumerate() {
            let from = (y + number) * self.wide + x;
            self.pixels[from..from + other.wide].copy_from_slice(row);
        }
    }
}

/// The mean of the pixels that a square of so many pixels covers.
fn look(image: &Image, at: [f32; 2], reach: [f32; 2]) -> [f32; 4] {
    let size = [image.width() as i32, image.height() as i32];
    let count = reach.map(|reach| (reach.ceil() as i32).clamp(1, 16));
    let mut sum = [0.0; 4];
    for number in 0..count[0] * count[1] {
        let part = [number % count[0], number / count[0]];
        let at = [0, 1].map(|axis| {
            let inside = (part[axis] as f32 + 0.5) / count[axis] as f32 - 0.5;
            ((at[axis] * size[axis] as f32 + inside * reach[axis]).floor() as i32)
                .rem_euclid(size[axis]) as u32
        });
        let pixel = image.pixel(at[0], at[1]).expect("it is in the picture");
        for (sum, part) in sum.iter_mut().zip(pixel) {
            *sum += f32::from(part) / 255.0 / (count[0] * count[1]) as f32;
        }
    }
    sum
}

fn dot(a: Vector, b: Vector) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: Vector) -> Vector {
    let length = dot(a, a).sqrt().max(1e-9);
    a.map(|part| part / length)
}

/// The light of a place of the material on a surface with these three directions: right, down and out.
fn shine(
    pictures: &Pictures,
    uv: [f32; 2],
    reach: [f32; 2],
    [right, down, out]: [Vector; 3],
) -> [u8; 3] {
    let colour = look(&pictures.colour, uv, reach);
    let bumps = look(&pictures.bumps, uv, reach);
    let [x, y, z] = [0, 1, 2].map(|n| 2.0 * bumps[n] - 1.0);
    let normal = unit([0, 1, 2].map(|n| x * right[n] + y * down[n] + z * out[n]));
    let sun = dot(normal, SUN).max(0.0) * f32::from(dot(out, SUN) > -0.1);
    let half = unit([SUN[0], SUN[1], SUN[2] + 1.0]);
    let gloss = bumps[3];
    let spot = dot(normal, half).max(0.0).powf(4.0 + 90.0 * gloss) * gloss * gloss;
    let sky = 0.30 - 0.12 * normal[1];
    [0, 1, 2].map(|n| {
        // What is behind it is a grey wall.
        let own = colour[n].powf(2.2) * colour[3] + 0.16 * (1.0 - colour[3]);
        let warm = [1.0, 0.95, 0.86][n] * 1.25;
        let cool = [0.86, 0.95, 1.1][n];
        let light = own * (sun * warm + sky * cool) + 0.7 * spot * f32::from(sun > 0.0);
        ((light.max(0.0)).powf(1.0 / 2.2) * 255.0).min(255.0) as u8
    })
}

/// A wall so many metres wide and high, from this corner of the tile on.
pub fn wall(pictures: &Pictures, side: usize, metres: f32, from: [f32; 2]) -> Canvas {
    let tile = pictures.kind.facts().metres;
    let image = [pictures.colour.width(), pictures.colour.height()];
    let reach = [0, 1].map(|n| metres / side as f32 / tile[n] * image[n] as f32);
    let mut canvas = Canvas::new(side, side);
    for (number, pixel) in canvas.pixels.iter_mut().enumerate() {
        let at = [number % side, number / side];
        let uv = [0, 1].map(|n| (from[n] + (at[n] as f32 + 0.5) / side as f32 * metres) / tile[n]);
        *pixel = shine(
            pictures,
            uv,
            reach,
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        );
    }
    canvas
}

/// A ball so many metres wide.
pub fn ball(pictures: &Pictures, side: usize, metres: f32) -> Canvas {
    let tile = pictures.kind.facts().metres;
    let image = [pictures.colour.width(), pictures.colour.height()];
    let mut canvas = Canvas::new(side, side);
    for (number, pixel) in canvas.pixels.iter_mut().enumerate() {
        let at = [number % side, number / side]
            .map(|at| ((at as f32 + 0.5) / side as f32 * 2.0 - 1.0) * 1.05);
        let far = at[0] * at[0] + at[1] * at[1];
        if far >= 1.0 {
            continue;
        }
        let out = [at[0], at[1], (1.0 - far).sqrt()];
        let right = unit([out[2], 0.0, -out[0]]);
        let down = [
            out[1] * right[2] - out[2] * right[1],
            out[2] * right[0] - out[0] * right[2],
            out[0] * right[1] - out[1] * right[0],
        ];
        let turn = [out[0].atan2(out[2]), out[1].asin()];
        let uv = [0, 1].map(|n| turn[n] * metres / 2.0 / tile[n]);
        let steep = 1.0 / out[2].max(0.08);
        let reach =
            [0, 1].map(|n| metres / side as f32 / tile[n] * image[n] as f32 * steep.min(6.0));
        *pixel = shine(pictures, uv, reach, [right, down, out]);
    }
    canvas
}
