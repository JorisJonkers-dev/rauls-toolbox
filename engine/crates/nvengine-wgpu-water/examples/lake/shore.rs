// SPDX-License-Identifier: GPL-3.0-only

//! The hills of the made-up world with a lake in them. The hollow, the wet sand around it and the water are made by code.

use bevy::math::{Rect, Vec2, Vec3};
use nvdata_land::heights::{SIDE, decode_vhgt};
use nvdata_land::write::{Heights, encode_vclr, encode_vhgt, encode_vnml};
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_render::place::{Shared, WaterFog, WaterLook, WaterState, WaterSurface, WaveState};
use nvengine_testkit::places::{Hills, Place, Records, Size, Stand};
use nvsim_world::Space;

/// The units of a plugin in one metre.
const UNITS: f32 = 70.0;
/// The way between two points of the ground.
const STEP: f32 = 128.0 / UNITS;
/// The squares along a side of a cell.
const SQUARES: usize = SIDE - 1;

/// How high the water is, in metres. The village beside it stands at 0.
pub const LEVEL: f32 = -0.45;
/// The deepest place of the lake, so far below the water.
const DEEP: f32 = 7.0;

/// The bays of the lake: the middle of each, to the east and to the north, and how far it goes to both sides.
const BAYS: [(Vec2, Vec2); 3] = [
    (Vec2::new(-6.0, -78.0), Vec2::new(46.0, 24.0)),
    (Vec2::new(40.0, -62.0), Vec2::new(34.0, 26.0)),
    (Vec2::new(72.0, -28.0), Vec2::new(24.0, 34.0)),
];

/// The hills, with the lake south and east of the place where the village stands.
#[derive(Debug, Clone, Copy)]
pub struct Shore;

impl Place for Shore {
    fn space(&self) -> Space {
        Hills.space()
    }

    fn stands(&self) -> Vec<Stand> {
        Hills.stands()
    }

    fn records(&self, size: Size) -> Records {
        let mut records = Hills.records(size);
        let cells = records.worldspaces.iter_mut();
        for cell in cells.flat_map(|(_, cells)| cells) {
            let grid = sub(&cell.record, *b"XCLC").expect("it is in the grid of its world");
            let grid = [0, 4].map(|at| i32::from_le_bytes(grid[at..at + 4].try_into().unwrap()));
            for land in &mut cell.temporary {
                if land.sig == *b"LAND" {
                    hollow(land, grid);
                }
            }
            cell.temporary.retain(|thing| !is_in_the_water(thing));
        }
        records
    }

    fn files(&self, size: Size) -> Vec<(String, Vec<u8>)> {
        Hills.files(size)
    }
}

fn sub(record: &RecordSpec, sig: [u8; 4]) -> Option<&[u8]> {
    let sub = record.subs.iter().find(|sub| sub.sig == sig)?;
    Some(&sub.data)
}

/// How far a place is on its way out of the lake: 0 in the middle of a bay, and 1 where the ground is left as it is.
fn out(at: Vec2) -> f32 {
    let of_bay = |(middle, sides): &(Vec2, Vec2)| {
        // A wavy shore, by a rule that everybody can follow.
        let wave = 0.05 * (at.x * 0.21).sin() + 0.04 * (at.y * 0.17 + at.x * 0.09).sin();
        ((at - middle) / sides).length() + wave
    };
    BAYS.iter().map(of_bay).fold(f32::INFINITY, f32::min)
}

/// How high the ground is with the lake in it.
fn lowered(at: Vec2, ground: f32) -> f32 {
    let out = out(at);
    if out >= 1.45 {
        return ground;
    }
    // From the shore, where it is 1, the ground goes down slowly at first, and up to where it was on the other side.
    let part = (1.0 - out).clamp(0.0, 1.0);
    let bed = LEVEL - DEEP * part * part * (3.0 - 2.0 * part) - 0.9 * part.min(0.1);
    if out <= 1.0 {
        return bed;
    }
    let part = ((out - 1.0) / 0.45).clamp(0.0, 1.0);
    let risen = part * part * (3.0 - 2.0 * part);
    let bank = LEVEL + 0.25 * ((out - 1.0) / 0.1).min(1.0);
    // Nowhere is the bank lower than the water.
    bank + (ground.max(bank) - bank) * risen
}

/// Makes the hollow in the land of one cell.
fn hollow(land: &mut RecordSpec, grid: [i32; 2]) {
    let old = sub(land, *b"VHGT").expect("the land has heights");
    let old = decode_vhgt(old).expect("the heights were written a moment ago");
    #[allow(clippy::cast_precision_loss, reason = "the world is small")]
    let place = |x: f32, y: f32| {
        let corner = grid.map(|at| at as f32 * SQUARES as f32);
        Vec2::new(corner[0] + x, corner[1] + y) * STEP
    };
    #[allow(
        clippy::cast_precision_loss,
        reason = "a cell has 33 points along a side"
    )]
    let at = |x: usize, y: usize| place(x as f32, y as f32);
    if (0..SIDE * SIDE).all(|point| out(at(point % SIDE, point / SIDE)) >= 1.45) {
        return;
    }
    let height = |x: usize, y: usize| lowered(at(x, y), old.get(x, y) / UNITS);
    let heights = Heights::from_fn(|x, y| height(x, y) * UNITS);
    let normals = (0..SIDE * SIDE).map(|point| {
        let (x, y) = (point % SIDE, point / SIDE);
        // At the side of a cell the neighbour is not known. There the slope is that between two points and not three.
        let between = |a: usize, b: usize, rise: f32| rise / (at(b, 0).x - at(a, 0).x);
        let (west, east) = (x.saturating_sub(1), (x + 1).min(SQUARES));
        let (south, north) = (y.saturating_sub(1), (y + 1).min(SQUARES));
        let normal = Vec3::new(
            -between(west, east, height(east, y) - height(west, y)),
            -between(south, north, height(x, north) - height(x, south)),
            1.0,
        );
        #[allow(clippy::cast_possible_truncation, reason = "each part is from -1 to 1")]
        let signed = |part: f32| ((part * 127.0).round() as i8).cast_unsigned();
        normal.normalize().to_array().map(signed)
    });
    let normals = encode_vnml(&normals.collect::<Vec<_>>());
    let tints = sub(land, *b"VCLR").expect("the land has tints");
    let tints = tints.chunks(3).enumerate().map(|(point, tint)| {
        let (x, y) = (point % SIDE, point / SIDE);
        // The sand is dark where it is wet, and a little above the water it is dry again.
        let over = (height(x, y) - LEVEL) / 0.22;
        let dry = 0.5 + 0.5 * over.clamp(0.0, 1.0);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to 255"
        )]
        let tint = [0, 1, 2].map(|part| (f32::from(tint[part]) * dry).round() as u8);
        tint
    });
    let tints = encode_vclr(&tints.collect::<Vec<_>>());
    let heights = encode_vhgt(&heights);
    for sub in &mut land.subs {
        match &sub.sig {
            b"VHGT" => sub.data.clone_from(&heights),
            b"VNML" => sub.data.clone_from(&normals),
            b"VCLR" => sub.data.clone_from(&tints),
            _ => {}
        }
    }
}

/// Whether a stone would hang over the hollow.
fn is_in_the_water(thing: &RecordSpec) -> bool {
    let Some(data) = sub(thing, *b"DATA") else {
        return false;
    };
    let place = [0, 4].map(|at| f32::from_le_bytes(data[at..at + 4].try_into().unwrap()));
    out(Vec2::from(place) / UNITS) < 1.45
}

/// The lake.
pub fn water() -> WaterState {
    let sides = BAYS.iter().map(|(middle, sides)| {
        let sides = *sides * 1.15;
        // A place counts to the south where the plugin counts to the north.
        Rect::from_center_half_size(Vec2::new(middle.x, -middle.y), sides)
    });
    let area = sides.reduce(|all, one| all.union(one));
    WaterState {
        surface: WaterSurface::Level {
            height: LEVEL,
            area: area.expect("there are bays"),
        },
        look: Shared(look().into()),
    }
}

/// Clear water with small waves.
fn look() -> WaterLook {
    let wave = |x: f32, y: f32, speed, scale, height| WaveState {
        direction: Vec2::new(x, y).normalize(),
        speed,
        scale,
        height,
    };
    WaterLook {
        shallow: Vec3::new(0.10, 0.20, 0.17),
        deep: Vec3::new(0.012, 0.045, 0.055),
        mirror: Vec3::ONE,
        image: 1.0,
        opacity: 0.25,
        mirrors_things: true,
        mirrored: 0.02,
        mirrored_from_side: 0.98,
        sun: 260.0,
        fog_above: WaterFog {
            near: 0.0,
            far: 5.0,
            amount: 0.96,
        },
        fog_below: WaterFog {
            near: 0.0,
            far: 18.0,
            amount: 0.97,
        },
        noise: None,
        waves: [
            wave(1.0, 0.35, 0.9, 14.0, 0.030),
            wave(0.8, 0.9, 0.7, 6.3, 0.014),
            wave(1.0, -0.4, 0.5, 2.7, 0.0045),
        ],
    }
}
