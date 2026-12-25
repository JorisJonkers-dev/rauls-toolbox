// SPDX-License-Identifier: GPL-3.0-only

//! Hills around a dry valley, with sand, rock, gravel and dry grass that fade into each other. A rule makes every height
//! and every colour. Nothing here is a place of any game. Its ids are 10 to 12, 0x100 to 0x11f, 0x1110 to 0x1113, and
//! `0x1_0000` to `0x2_ffff`.
//!
//! Distances are in metres, to the east and to the north of the middle, where the ground is flat and a street can stand.

use std::f32::consts::TAU;
use std::f64::consts::PI;

use bevy::math::{FloatExt, Vec2, Vec3};
use nvdata_land::heights::SIDE;
use nvdata_land::layers::{QUADRANT_SIDE, quadrant_origin};
use nvdata_land::write::{
    Heights, encode_atxt, encode_btxt, encode_vclr, encode_vhgt, encode_vnml, encode_vtxt,
};
use nvdata_nif::model::ModelPart;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_world::axes::to_plugin;
use nvsim_actors::Look;
use nvsim_testkit::{CellSpec, cell, id, land_texture};
use nvsim_world::Space;

use super::{Place, Records, Size, Stand};
use crate::models::{FACES, File, model, named};
use crate::things;

/// The worldspace.
pub(super) const WORLD: u32 = 0x100;
/// The first of the stones that lie on the ground, and how many there can be in a cell.
const FIRST_STONE: u32 = 0x2_0000;
const STONES: u32 = 4;
/// The first of its cells.
const FIRST_CELL: u32 = 0x1_0000;
/// How much higher the id of the land of a cell is.
const LAND: u32 = 0x8000;

/// The ids of the land textures. The first one covers everything, and the others lie on it in this order.
const SAND: u32 = 0x110;
const GRAVEL: u32 = 0x111;
const GRASS: u32 = 0x112;
const ROCK: u32 = 0x113;

/// So far from the middle the ground is flat, in metres.
const FLAT: f32 = 48.0;

/// The way between two points of the ground.
const STEP: f32 = 128.0 / 70.0;
/// The squares along a side of a cell.
const SQUARES: usize = SIDE - 1;

/// The stones on the hills, from the smallest: the object of each, its model, its width in metres and the seed of its
/// dents.
const KINDS: [(u32, &str, f32, u32); 3] = [
    (10, "pebble", 0.5, 91),
    (11, "stone", 1.5, 93),
    (12, "rock", 3.6, 95),
];

/// The place.
#[derive(Debug, Clone, Copy)]
pub struct Hills;

impl Place for Hills {
    fn space(&self) -> Space {
        Space::World(id(0, WORLD))
    }

    /// On a slope above the valley, with the feet on a point of the land.
    fn stands(&self) -> Vec<Stand> {
        let at = Vec2::new(44.0, 38.0) * STEP;
        vec![Stand {
            feet: Vec3::new(at.x, in_plugin(at), -at.y),
            look: Look::level(0),
            sees: Vec::new(),
        }]
    }

    fn records(&self, size: Size) -> Records {
        let names = [
            (SAND, "sand"),
            (GRAVEL, "gravel"),
            (GRASS, "grass"),
            (ROCK, "rock"),
        ];
        let textures = names.map(|(id, name)| land_texture(id, &format!("land\\{name}.dds")));
        let stones = KINDS.map(|(id, name, _, _)| named(id, name));
        Records {
            top: textures.into_iter().flatten().chain(stones).collect(),
            worldspaces: vec![(WORLD, cells(size.cells_around))],
            ..Records::default()
        }
    }

    fn files(&self, size: Size) -> Vec<(String, Vec<u8>)> {
        let stones = KINDS.map(|(_, name, size, seed)| model(name, vec![stone(size, seed)]));
        let files = textures(size.pixels).into_iter();
        files.chain(stones).collect()
    }
}

/// So many cells around the middle one, each way, with their land and with stones on it.
fn cells(around: u16) -> Vec<CellSpec> {
    let surface = Surface::new(around);
    let side = 2 * around + 1;
    let cells = (0..side * side).map(|number| {
        let id = FIRST_CELL + u32::from(number);
        let at = [number % side, number / side];
        let grid = at.map(|at| i32::from(at) - i32::from(around));
        let mut held = vec![surface.land(id + LAND, at)];
        held.extend((0..STONES).filter_map(|stone| {
            let id = FIRST_STONE + u32::from(number) * STONES + stone;
            let place = surface.stone(at, stone)?;
            let large = chance(grid[0], grid[1], 70 + stone) > 0.6;
            let (object, ..) = KINDS[usize::from(large) + usize::from(stone == 0)];
            Some(things::at(id, object, place))
        }));
        CellSpec::new(cell(id, Some(grid)), held)
    });
    cells.collect()
}

/// The files of the textures. A texture has so many pixels along each side.
fn textures(pixels: u32) -> [File; 4] {
    let sand = |at: Vec2| {
        let ripples = (at.y * 14.0 + tile(at, 4, 1) * 4.0 + tile(at, 11, 15)) * TAU;
        let coarse = tile(at, 90, 2) - 0.5;
        let grain = tile(at, 256, 3) - 0.5;
        // Here and there a pebble.
        let (edge, pebble) = stones(at, 40, 16);
        let pebble = if pebble > 0.93 {
            smooth(edge, 0.25, 0.4)
        } else {
            0.0
        };
        let light = 0.5 + 0.09 * sine(ripples) + 0.25 * coarse + 0.55 * grain;
        colour([0.60, 0.47, 0.33], [0.83, 0.71, 0.54], light) * (1.0 - 0.35 * pebble)
    };
    let gravel = |at: Vec2| {
        let (edge, stone) = stones(at, 30, 4);
        let light = 0.2 + 0.6 * stone + 0.35 * (tile(at, 200, 5) - 0.5);
        let gap = smooth(edge, 0.0, 0.25).lerp(1.0, 0.3);
        colour([0.34, 0.29, 0.24], [0.72, 0.64, 0.54], light) * gap
    };
    let grass = |at: Vec2| {
        let earth = 0.35 + 0.5 * (tile(at, 200, 9) - 0.5) + 0.4 * (tile(at, 40, 6) - 0.5);
        let earth = colour([0.42, 0.34, 0.23], [0.66, 0.54, 0.38], earth);
        // Blades lie in five directions. All of them go on at the other side of the texture.
        let ways = [[1.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, -2.0], [2.0, 1.0]];
        let blades = (0..5).zip(ways).map(|(number, way)| {
            let way = Vec2::from(way);
            let place = Vec2::new(at.dot(way) * 9.0, at.perp_dot(way) * 100.0);
            between(place, 60 + number, [9, 100])
        });
        let blade = blades.fold(0.0, f32::max);
        let tuft = smooth(cloud(at, 13, 8), 0.30, 0.62);
        let straw = colour([0.44, 0.38, 0.22], [0.85, 0.76, 0.50], (blade - 0.62) * 3.2);
        earth.lerp(straw, tuft * smooth(blade, 0.60, 0.74))
    };
    let rock = |at: Vec2| {
        let (edge, block) = stones(at + 0.03 * tile(at, 9, 10), 5, 12);
        let (split, _) = stones(at, 17, 17);
        let crack =
            smooth(edge, 0.0, 0.06).lerp(1.0, 0.45) * smooth(split, 0.0, 0.05).lerp(1.0, 0.8);
        let light = 0.25 * block + 0.5 * cloud(at, 24, 13) + 0.4 * (tile(at, 256, 14) - 0.5);
        colour([0.42, 0.29, 0.22], [0.80, 0.59, 0.45], light + 0.1) * crack
    };
    let file = |name: &str, bytes| (format!("textures/land/{name}.dds"), bytes);
    [
        file("sand", picture(pixels, sand)),
        file("gravel", picture(pixels, gravel)),
        file("grass", picture(pixels, grass)),
        file("rock", picture(pixels, rock)),
    ]
}

/// How high the ground of the [`Hills`] is, in metres. In the plugin it is up to 6 centimetres lower or higher, because a
/// step of its heights is 8 units.
#[must_use]
pub fn height(at: Vec2) -> f32 {
    // A valley that winds from the south to the north through the middle.
    let bed = river(at.y);
    let from_bed = (at.x - bed).abs();
    let out = smooth(from_bed, 16.0, 150.0);
    let hills = 34.0 * noise(at / 150.0, 21) + 13.0 * noise(at / 62.0, 22);
    let small = 3.6 * noise(at / 23.0, 23) + 0.9 * noise(at / 8.0, 24);
    // Far away it goes up to a ridge with steep steps, where the rock comes out.
    let ridge = smooth(at.length(), 170.0, 420.0);
    let sharp = 1.0 - (2.0 * noise(at / 210.0, 25) - 1.0).abs();
    let high = 95.0 * ridge * sharp * sharp;
    let step = 15.0;
    let steps = (high / step).floor() + smooth((high / step).fract(), 0.55, 0.95);
    let land = out * (hills + 0.75 * steps * step + 0.25 * high) + (0.3 + 0.7 * out) * small;
    // The bed of the river that was there.
    let land = land - 1.6 * (1.0 - smooth(from_bed, 3.0, 13.0));
    // A street stands on a flat place.
    land.lerp(0.0, 1.0 - smooth(at.length(), FLAT, 2.0 * FLAT))
}

/// The same as exact as the plugin has it.
fn in_plugin(at: Vec2) -> f32 {
    (height(at) * 70.0 / 8.0).round() * 8.0 / 70.0
}

/// The whole ground, with one row more on each side, so that the points on its border have neighbours too.
struct Surface {
    /// The points along a side.
    side: usize,
    /// How far the south-west corner of the ground is from the middle, to the east and to the north.
    corner: f32,
    heights: Vec<f32>,
}

impl Surface {
    fn new(around: u16) -> Self {
        let around = usize::from(around);
        let side = (2 * around + 1) * SQUARES + 3;
        let corner = -metres(around * SQUARES);
        let points = (0..side * side).map(|number| {
            let at = Vec2::new(metres(number % side), metres(number / side));
            in_plugin(at + corner - STEP)
        });
        let heights: Vec<f32> = points.collect();
        // A plugin has one byte for the way up from a point to the next.
        let near = |(one, next): (&f32, &f32)| (next - one).abs() * 70.0 <= 127.0 * 8.0;
        let mut rows = heights.chunks(side);
        assert!(rows.all(|row| row.iter().zip(&row[1..]).all(near)));
        assert!(heights.iter().zip(&heights[side..]).all(near));
        Self {
            side,
            corner,
            heights,
        }
    }

    fn height(&self, [x, y]: [usize; 2]) -> f32 {
        self.heights[(y + 1) * self.side + x + 1]
    }

    /// Where the ground faces: to the east, to the north and up.
    fn normal(&self, [x, y]: [usize; 2]) -> Vec3 {
        let at = |x: usize, y: usize| self.heights[y * self.side + x];
        let to_east = at(x, y + 1) - at(x + 2, y + 1);
        let to_north = at(x + 1, y) - at(x + 1, y + 2);
        Vec3::new(to_east, to_north, 2.0 * STEP).normalize()
    }

    /// Where a stone lies in a cell, if it does. They lie on gentle slopes, and not on the flat place.
    fn stone(&self, cell: [u16; 2], stone: u32) -> Option<Vec3> {
        let along = |axis: usize, seed: u32| {
            let part = chance(cell[0].into(), cell[1].into(), seed + stone * 2);
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is from 0 to 31"
            )]
            let point = (part * 32.0) as usize;
            usize::from(cell[axis]) * SQUARES + point
        };
        let point = [along(0, 80), along(1, 81)];
        let at = Vec2::new(metres(point[0]), metres(point[1])) + self.corner;
        let slope = 1.0 - self.normal(point).z;
        let lies = at.length() > FLAT && (0.01..0.12).contains(&slope);
        lies.then(|| Vec3::new(at.x, self.height(point), -at.y))
    }

    /// The record of the land of a cell, whose place is counted from the south-west.
    fn land(&self, id: u32, cell: [u16; 2]) -> RecordSpec {
        let corner = cell.map(|at| usize::from(at) * SQUARES);
        let at = |x: usize, y: usize| [corner[0] + x, corner[1] + y];
        let points = || (0..SIDE * SIDE).map(|number| at(number % SIDE, number / SIDE));
        let place = |[x, y]: [usize; 2]| Vec2::new(metres(x), metres(y)) + self.corner;

        let heights = Heights::from_fn(|x, y| self.height(at(x, y)) * 70.0);
        #[allow(clippy::cast_possible_truncation, reason = "each part is from -1 to 1")]
        let signed = |part: f32| ((part * 127.0).round() as i8).cast_unsigned();
        let normals = points().map(|point| self.normal(point).to_array().map(signed));
        // Lighter and darker over a long way, so that nobody sees how often a texture is there.
        let tints = points().map(|point| {
            let place = place(point);
            let light = 0.76 + 0.24 * noise(place / 37.0, 31) + 0.10 * noise(place / 11.0, 32);
            let warm = noise(place / 90.0, 33);
            [1.0, 0.95 + 0.05 * warm, 0.88 + 0.10 * warm].map(|part| byte(part * light))
        });
        let mut record = RecordSpec::new(b"LAND", id)
            .sub(b"VNML", &encode_vnml(&normals.collect::<Vec<_>>()))
            .sub(b"VHGT", &encode_vhgt(&heights))
            .sub(b"VCLR", &encode_vclr(&tints.collect::<Vec<_>>()));
        for quarter in 0..4 {
            record = record.sub(b"BTXT", &encode_btxt(SAND, quarter, 0));
            let (west, south) = quadrant_origin(quarter);
            for (number, texture) in (0..).zip([GRAVEL, GRASS, ROCK]) {
                let grid = 0..QUADRANT_SIDE * QUADRANT_SIDE;
                let covered = grid.filter_map(|number| {
                    let (x, y) = (number % QUADRANT_SIDE, number / QUADRANT_SIDE);
                    let point = at(west + x, south + y);
                    let covers = cover(texture, place(point), self.normal(point).z);
                    let number = u16::try_from(number).expect("a quarter has 289 points");
                    (covers > 0.0).then_some((number, covers))
                });
                let covered: Vec<_> = covered.collect();
                if !covered.is_empty() {
                    record = record
                        .sub(b"ATXT", &encode_atxt(texture, quarter, number))
                        .sub(b"VTXT", &encode_vtxt(&covered));
                }
            }
        }
        record
    }
}

/// How much a texture covers at a place whose ground faces upwards by so much.
fn cover(texture: u32, at: Vec2, up: f32) -> f32 {
    let bed = river(at.y);
    let from_bed = (at.x - bed).abs() + 6.0 * (noise(at / 7.0, 41) - 0.5);
    let steep = 1.0 - up;
    match texture {
        GRAVEL => 1.0 - smooth(from_bed, 4.0, 11.0),
        GRASS => {
            let here = smooth(
                noise(at / 28.0, 42) + 0.35 * noise(at / 6.0, 43),
                0.62,
                0.85,
            );
            here * smooth(from_bed, 9.0, 20.0) * (1.0 - smooth(steep, 0.05, 0.13))
        }
        _ => smooth(steep + 0.05 * (noise(at / 5.0, 44) - 0.5), 0.07, 0.17),
    }
}

/// How far to the east the river was, so far to the north.
fn river(north: f32) -> f32 {
    26.0 * sine(north / 85.0) + 9.0 * sine(north / 31.0)
}

/// The sine, with the same bits on every system. That of the standard library has other last bits on some, and the
/// machines of a test compare what they made of the same hills. It is the series of Taylor, for a few turns at most.
fn sine(angle: f32) -> f32 {
    let angle = f64::from(angle);
    let halves = (angle / PI).round();
    let angle = angle - halves * PI;
    let mut sine = 1.0;
    let mut n = 18.0;
    while n > 1.0 {
        sine = 1.0 - angle * angle / (n * (n + 1.0)) * sine;
        n -= 2.0;
    }
    let sign = if halves.rem_euclid(2.0) < 0.5 {
        1.0
    } else {
        -1.0
    };
    #[allow(clippy::cast_possible_truncation, reason = "it is from -1 to 1")]
    let sine = (sign * angle * sine) as f32;
    sine
}

#[allow(clippy::cast_precision_loss, reason = "there are some hundred steps")]
fn metres(steps: usize) -> f32 {
    steps as f32 * STEP
}

/// From 0 to 1 between the two, without a corner.
fn smooth(at: f32, from: f32, to: f32) -> f32 {
    let part = ((at - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// A number from 0 to 1 for a place on a grid. It looks like chance and is always the same.
fn chance(x: i32, y: i32, seed: u32) -> f32 {
    let mut bits = x.cast_unsigned().wrapping_mul(0x9e37_79b1)
        ^ y.cast_unsigned().wrapping_mul(0x85eb_ca77)
        ^ seed.wrapping_mul(0xc2b2_ae3d);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x2c1b_3c6d);
    bits = (bits ^ (bits >> 12)).wrapping_mul(0x297a_2d39);
    #[allow(clippy::cast_precision_loss, reason = "24 bits fit")]
    let part = ((bits ^ (bits >> 15)) >> 8) as f32;
    part / 16_777_216.0
}

/// Chance at each whole number, and a smooth way between them. After so many numbers it begins anew, each way.
fn between(at: Vec2, seed: u32, [wide, high]: [i32; 2]) -> f32 {
    #[allow(clippy::cast_possible_truncation, reason = "the world is small")]
    let [x, y] = at.floor().to_array().map(|along| along as i32);
    let part = at - at.floor();
    let [across, up] = part.to_array().map(|part| smooth(part, 0.0, 1.0));
    let at = |x: i32, y: i32| chance(x.rem_euclid(wide), y.rem_euclid(high), seed);
    let south = at(x, y).lerp(at(x + 1, y), across);
    let north = at(x, y + 1).lerp(at(x + 1, y + 1), across);
    south.lerp(north, up)
}

fn noise(at: Vec2, seed: u32) -> f32 {
    between(at, seed, [i32::MAX; 2])
}

/// Noise for a texture, whose places go from 0 to 1 and which goes on on the other side.
pub(super) fn tile(at: Vec2, times: i16, seed: u32) -> f32 {
    between(at * f32::from(times), seed, [times.into(); 2])
}

/// Coarse and fine noise together.
pub(super) fn cloud(at: Vec2, times: i16, seed: u32) -> f32 {
    let parts = [0_u8, 1, 2].map(|fine| {
        let strength = [0.57, 0.29, 0.14][usize::from(fine)];
        strength * tile(at, times << fine, seed + 100 * u32::from(fine))
    });
    parts.iter().sum()
}

/// Stones beside each other: how far the edge of the one at this place is, and a number for the stone.
fn stones(at: Vec2, times: i16, seed: u32) -> (f32, f32) {
    let at = at * f32::from(times);
    let corner = at.floor();
    let (mut first, mut second, mut stone) = (9.0_f32, 9.0_f32, 0.0);
    for number in 0..9_i16 {
        let near = corner + Vec2::new(f32::from(number % 3 - 1), f32::from(number / 3 - 1));
        #[allow(clippy::cast_possible_truncation, reason = "a texture is small")]
        let [x, y] = near
            .to_array()
            .map(|along| (along as i32).rem_euclid(times.into()));
        let middle =
            near + 0.5 + 0.8 * (Vec2::new(chance(x, y, seed), chance(x, y, seed + 1)) - 0.5);
        let far = middle.distance(at);
        if far < first {
            (second, first, stone) = (first, far, chance(x, y, seed + 2));
        } else {
            second = second.min(far);
        }
    }
    (second - first, stone)
}

fn colour(dark: [f32; 3], light: [f32; 3], part: f32) -> Vec3 {
    Vec3::from(dark).lerp(light.into(), part.clamp(0.0, 1.0))
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is a number from 0 to 255"
)]
fn byte(part: f32) -> u8 {
    (part.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The file of a texture, whose colour at each place from 0 to 1 a rule says. It has smaller pictures too, each half as
/// large as the one before.
pub(super) fn picture(pixels: u32, colour: impl Fn(Vec2) -> Vec3) -> Vec<u8> {
    let (side, count) = (pixels as usize, pixels.ilog2() + 1);
    #[allow(clippy::cast_precision_loss, reason = "a texture is small")]
    let at = |number: usize| Vec2::new((number % side) as f32, (number / side) as f32);
    #[allow(clippy::cast_precision_loss, reason = "a texture is small")]
    let first = (0..side * side).map(|number| colour((at(number) + 0.5) / side as f32));
    let mut levels = vec![first.collect::<Vec<Vec3>>()];
    for level in 1..count {
        let (before, side) = (levels.last().expect("there is one"), side >> level);
        let smaller = (0..side * side).map(|number| {
            let (x, y) = (number % side * 2, number / side * 2);
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)];
            let four = four.map(|(right, down)| before[(y + down) * side * 2 + x + right]);
            four.into_iter().sum::<Vec3>() / 4.0
        });
        levels.push(smaller.collect());
    }
    masked_file(pixels, pixels, count, &Layout::XRGB8888, |level, x, y| {
        let pixel = levels[level as usize][(y * (pixels >> level) + x) as usize];
        let [red, green, blue] = pixel.to_array().map(|part| u32::from(byte(part)));
        red << 16 | green << 8 | blue
    })
}

/// The model of a stone, so many metres wide. It is a ball with dents, flatter than it is wide.
fn stone(size: f32, seed: u32) -> ModelPart {
    const SIDE: u16 = 9;
    let part = |number: u16| f32::from(number) / f32::from(SIDE - 1) * 2.0 - 1.0;
    let mut stone = ModelPart::default();
    let (mut places, mut uv) = (Vec::new(), Vec::new());
    // The six sides of a cube, blown up to a ball.
    for (front, right) in FACES {
        let first = u16::try_from(places.len()).expect("a stone is small");
        for number in 0..SIDE * SIDE {
            let (x, y) = (part(number % SIDE), part(number / SIDE));
            let to = (front + right * x + front.cross(right) * y).normalize();
            let dents = Vec2::new(to.x + to.z, to.y - to.z) * 1.4 + 9.0;
            let far = 0.36 + 0.22 * noise(dents, seed) + 0.05 * noise(dents * 3.0, seed + 1);
            places.push(to * far * Vec3::new(1.0, 0.72, 0.85) * size);
            uv.push([x, y].map(|along| along * size * 0.2));
            if number % SIDE < SIDE - 1 && number / SIDE < SIDE - 1 {
                let corner = first + number;
                let [right, up] = [corner + 1, corner + SIDE];
                stone
                    .triangles
                    .extend([[corner, right, up + 1], [corner, up + 1, up]]);
            }
        }
    }
    let mut normals = vec![Vec3::ZERO; places.len()];
    for triangle in &stone.triangles {
        let [a, b, c] = triangle.map(|point| places[usize::from(point)]);
        for point in triangle {
            normals[usize::from(*point)] += (b - a).cross(c - a);
        }
    }
    let normals = normals.into_iter().map(Vec3::normalize_or_zero);
    // A direction has no unit, but it has the axes of the file.
    let normals = normals.map(|to| to_plugin(to).map(|part| part / 70.0));
    ModelPart {
        normals: Some(normals.collect()),
        positions: places.into_iter().map(to_plugin).collect(),
        uv: Some(uv),
        textures: vec!["textures\\land\\rock.dds".to_owned()],
        ..stone
    }
}
