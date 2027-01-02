// SPDX-License-Identifier: GPL-3.0-only

//! The picture of a garment in the list of things: the garment itself, seen from the front, a little from the side and from
//! above, on nothing. It is drawn from the triangles of its model, so it is right when the garment changes.

use nvdev_materials::nvdata_dds::Image;

use super::math::{V, cross, dot, less, real, unit};
use crate::kit::{Part, Piece};

/// How many pixels a side has, and how many times finer it is drawn first.
const SIZE: usize = 64;
const FINE: usize = 3;
const WIDE: usize = SIZE * FINE;

/// To the right of who looks at it, which is to the left of who wears it. The eye is a fifth of a right angle to the side.
const RIGHT: V = [-0.951, 0.0, -0.309];
const UP: V = [-0.076, 0.970, 0.233];
/// Towards the eye.
const OUT: V = [0.3, 0.245, -0.922];
/// Where the light comes from.
const SUN: V = [-0.42, 0.70, -0.577];

/// A pixel before the picture is made small: how near it is, its colour, and whether one sees the inside of the cloth there.
#[derive(Clone, Copy)]
struct Pixel {
    near: f32,
    colour: [f32; 3],
    inside: bool,
}

impl Pixel {
    /// Cloth has two sides. The inside is dark, as a neck without a head is.
    const fn light(&self) -> f32 {
        if self.inside { 0.4 } else { 1.0 }
    }
}

/// Of all that is seen of a garment in its picture, how much is the inside of its cloth.
#[cfg(test)]
pub(super) fn inside(piece: &Piece) -> f32 {
    let all = drawn(piece);
    let seen = || all.iter().filter(|pixel| pixel.near > f32::MIN);
    real(seen().filter(|pixel| pixel.inside).count()) / real(seen().count().max(1))
}

/// Draws a garment.
pub fn picture(piece: &Piece) -> Image {
    let canvas = drawn(piece);
    let mut bytes = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let own = (0..FINE * FINE)
                .map(|n| canvas[(y * FINE + n / FINE) * WIDE + x * FINE + n % FINE]);
            let there = own.filter(|pixel| pixel.near > f32::MIN);
            let (sum, count) = there.fold(([0.0; 3], 0.0), |(sum, count), pixel| {
                (
                    [0, 1, 2].map(|n| sum[n] + pixel.colour[n] * pixel.light()),
                    count + 1.0,
                )
            });
            bytes.extend(sum.map(|n: f32| byte(n / f32::max(count, 1.0))));
            bytes.push(byte(count / real(FINE * FINE)));
        }
    }
    let side = u32::try_from(SIZE).unwrap_or(0);
    Image::new(side, side, bytes).expect("a square has as many pixels as were drawn")
}

fn drawn(piece: &Piece) -> Vec<Pixel> {
    let flat = |at: V| [dot(at, RIGHT), dot(at, UP), dot(at, OUT)];
    let all = piece
        .near
        .iter()
        .flat_map(|part| part.at.iter().map(|at| flat(*at)));
    let (low, high) = all.fold(([f32::MAX; 2], [f32::MIN; 2]), |(low, high), at| {
        (
            [low[0].min(at[0]), low[1].min(at[1])],
            [high[0].max(at[0]), high[1].max(at[1])],
        )
    });
    let most = (high[0] - low[0]).max(high[1] - low[1]).max(0.01);
    let scale = real(WIDE) * 0.92 / most;
    let middle = [0, 1].map(|n| f32::midpoint(low[n], high[n]));
    let half = real(WIDE) * 0.5;
    let mut canvas = vec![
        Pixel {
            near: f32::MIN,
            colour: [0.0; 3],
            inside: false
        };
        WIDE * WIDE
    ];
    for part in &piece.near {
        let seen: Vec<V> = part
            .at
            .iter()
            .map(|at| flat(*at))
            .map(|[x, y, near]| {
                [
                    (x - middle[0]) * scale + half,
                    half - (y - middle[1]) * scale,
                    near,
                ]
            })
            .collect();
        for three in &part.triangles {
            triangle(&mut canvas, part, &seen, *three);
        }
    }
    canvas
}

fn byte(n: f32) -> u8 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "held between 0 and 255"
    )]
    let byte = (n * 255.0).round().clamp(0.0, 255.0) as u8;
    byte
}

/// One triangle in the light, with the colour of its surface and the dirt of its points.
fn triangle(canvas: &mut [Pixel], part: &Part, seen: &[V], three: [u32; 3]) {
    let [a, b, c] = three.map(|point| seen[point as usize]);
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if area.abs() < 1e-6 {
        return;
    }
    let colour = part
        .surface
        .colour
        .unwrap_or([128; 3])
        .map(|n| f32::from(n) / 255.0);
    let [first, second, third] = three.map(|point| part.at[point as usize]);
    let face = unit(cross(less(second, first), less(third, first)));
    let inside = dot(face, OUT) < 0.0;
    let bright = |point: u32| {
        let normal = part.normals[point as usize];
        let light = 0.34 + 0.12 * normal[1] + 0.86 * dot(normal, SUN).max(0.0);
        let tint = part.tint.get(point as usize).copied().unwrap_or([255; 4]);
        [0, 1, 2].map(|n| colour[n] * f32::from(tint[n]) / 255.0 * light)
    };
    let shades = three.map(bright);
    let end = |n: f32| {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "held within the picture"
        )]
        let end = n.clamp(0.0, real(WIDE - 1)) as usize;
        end
    };
    let [left, right] = [
        end(a[0].min(b[0]).min(c[0])),
        end(a[0].max(b[0]).max(c[0]) + 1.0),
    ];
    let [top, bottom] = [
        end(a[1].min(b[1]).min(c[1])),
        end(a[1].max(b[1]).max(c[1]) + 1.0),
    ];
    let edges = [(b, c), (c, a), (a, b)];
    for y in top..=bottom {
        // What each edge contributes stays the same along the row, so it is worked out once.
        let rows = edges.map(|(from, to)| {
            let across = to[0] - from[0];
            let along = to[1] - from[1];
            let down = real(y) + 0.5 - from[1];
            (across, along, down, from[0])
        });
        for x in left..=right {
            let at = real(x) + 0.5;
            let raw =
                rows.map(|(across, along, down, from_x)| across * down - along * (at - from_x));
            // A point is outside when an edge says so: with the sign of the area, before the division that the
            // points inside need.
            let outside = raw
                .iter()
                .any(|one| if area > 0.0 { *one < 0.0 } else { *one > 0.0 });
            if outside {
                continue;
            }
            let parts = raw.map(|one| one / area);
            let near = parts[0] * a[2] + parts[1] * b[2] + parts[2] * c[2];
            let pixel = &mut canvas[y * WIDE + x];
            if near > pixel.near {
                let colour = [0, 1, 2].map(|n| (0..3).map(|one| parts[one] * shades[one][n]).sum());
                *pixel = Pixel {
                    near,
                    colour,
                    inside,
                };
            }
        }
    }
}
