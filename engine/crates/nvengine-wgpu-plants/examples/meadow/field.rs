// SPDX-License-Identifier: GPL-3.0-only

//! The hills of the made-up world with a meadow around the village: which grasses grow on the land, and where trees stand.

use bevy::math::{Rect, Vec2, Vec3};
use nvdata_land::heights::SIDE;
use nvdata_land::layers::{QUADRANT_SIDE, quadrant_origin};
use nvdata_land::write::{encode_atxt, encode_vtxt};
use nvdata_testkit::plugin_file::{RecordSpec, SubSpec};
use nvengine_render::place::{Shared, TreeState, TreesState};
use nvengine_testkit::places::hills::height;
use nvengine_testkit::places::{Hills, Place, Records, Size, Stand};
use nvsim_world::Space;

use super::painted::{Blades, Chance, File, TREES, trees};

/// The way between two points of the ground, in metres.
const STEP: f32 = 128.0 / 70.0;

/// The textures of the hills on which something grows.
const SAND: u32 = 0x110;
const GRAVEL: u32 = 0x111;
const TURF: u32 = 0x112;
/// The first of the grasses.
const GRASSES: u32 = 0x130;

/// A grass: how it looks, on which texture it grows, how dense, and how much its height and its colour differ.
struct Growing {
    blades: Blades,
    on: u32,
    density: u8,
    height: f32,
    colour: f32,
}

fn grasses() -> [Growing; 5] {
    let green = [Vec3::new(0.20, 0.27, 0.09), Vec3::new(0.60, 0.69, 0.29)];
    let gold = [Vec3::new(0.31, 0.31, 0.12), Vec3::new(0.88, 0.78, 0.44)];
    let tuft = |name, size: [f32; 2], count, width, hangs, colours| Blades {
        name,
        size: size.into(),
        count,
        width,
        hangs,
        colours,
        flowers: None,
    };
    [
        Growing {
            blades: tuft("green", [1.1, 0.42], 90, 0.013, 0.45, green),
            on: TURF,
            density: 85,
            height: 0.35,
            colour: 0.25,
        },
        Growing {
            blades: tuft("gold", [1.0, 0.72], 60, 0.010, 0.30, gold),
            on: TURF,
            density: 45,
            height: 0.45,
            colour: 0.25,
        },
        Growing {
            blades: Blades {
                flowers: Some((Vec3::new(0.93, 0.90, 0.82), 9)),
                ..tuft("daisies", [0.8, 0.50], 26, 0.010, 0.35, green)
            },
            on: TURF,
            density: 7,
            height: 0.25,
            colour: 0.10,
        },
        Growing {
            blades: Blades {
                flowers: Some((Vec3::new(0.93, 0.66, 0.14), 11)),
                ..tuft("marigolds", [0.7, 0.44], 24, 0.010, 0.35, green)
            },
            on: TURF,
            density: 5,
            height: 0.25,
            colour: 0.10,
        },
        Growing {
            blades: tuft("bunch", [0.7, 0.40], 34, 0.012, 0.55, gold),
            on: SAND,
            density: 9,
            height: 0.40,
            colour: 0.20,
        },
    ]
}

/// The hills with their meadow.
#[derive(Debug, Clone, Copy)]
pub struct Meadow;

impl Place for Meadow {
    fn space(&self) -> Space {
        Hills.space()
    }

    fn stands(&self) -> Vec<Stand> {
        Hills.stands()
    }

    fn records(&self, size: Size) -> Records {
        let mut records = Hills.records(size);
        let grasses = grasses();
        for (id, grass) in (GRASSES..).zip(&grasses) {
            let texture = records
                .top
                .iter_mut()
                .find(|record| record.form_id == grass.on && record.sig == *b"LTEX")
                .expect("the hills have this texture");
            let named = std::mem::replace(texture, RecordSpec::new(b"LTEX", grass.on));
            *texture = named.sub(b"GNAM", &id.to_le_bytes());
            records.top.push(grass.record(id));
        }
        let cells = records.worldspaces.iter_mut();
        for cell in cells.flat_map(|(_, cells)| cells) {
            let grid = sub(&cell.record, *b"XCLC").expect("it is in the grid of its world");
            let grid = [0, 4].map(|at| i32::from_le_bytes(grid[at..at + 4].try_into().unwrap()));
            for land in &mut cell.temporary {
                if land.sig == *b"LAND" {
                    sow(land, grid);
                }
            }
        }
        records
    }

    fn files(&self, size: Size) -> Vec<File> {
        let mut files = Hills.files(size);
        for (seed, grass) in (11..).zip(grasses()) {
            files.extend(grass.blades.files(seed));
        }
        files.push(trees());
        files
    }
}

impl Growing {
    /// The record of the grass.
    fn record(&self, id: u32) -> RecordSpec {
        // The density, the slopes from none to 40 degrees, and nothing about water.
        let mut data = vec![self.density, 0, 40, 0];
        data.extend(0_u16.to_le_bytes());
        data.extend([0; 2]);
        data.extend(0_u32.to_le_bytes());
        // How far a tuft is moved in units, how much its height and its colour differ, and the seconds of one swing.
        for number in [60.0, self.height, self.colour, 2.6] {
            data.extend(f32::to_le_bytes(number));
        }
        // It follows the slope of the ground.
        data.extend([4, 0, 0, 0]);
        let model = format!("made\\meadow\\{}.nif\0", self.blades.name);
        RecordSpec::new(b"GRAS", id)
            .sub(b"MODL", model.as_bytes())
            .sub(b"DATA", &data)
    }
}

fn sub(record: &RecordSpec, sig: [u8; 4]) -> Option<&[u8]> {
    let sub = record.subs.iter().find(|sub| sub.sig == sig)?;
    Some(&sub.data)
}

/// Chance at each whole number and a smooth way between them.
fn noise(at: Vec2, seed: u32) -> f32 {
    let corner = at.floor();
    let within = at - corner;
    let share = within * within * (Vec2::splat(3.0) - 2.0 * within);
    let chance = |x: f32, y: f32| {
        #[expect(clippy::cast_possible_truncation, reason = "the world is small")]
        let [x, y] = [corner.x + x, corner.y + y].map(|at| (at as i32).cast_unsigned());
        let seed = x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca77) ^ seed;
        Chance(seed.wrapping_mul(0xc2b2_ae3d)).next()
    };
    let south = chance(0.0, 0.0) * (1.0 - share.x) + chance(1.0, 0.0) * share.x;
    let north = chance(0.0, 1.0) * (1.0 - share.x) + chance(1.0, 1.0) * share.x;
    south * (1.0 - share.y) + north * share.y
}

fn smooth(at: f32, from: f32, to: f32) -> f32 {
    let part = ((at - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// How much turf there is at a place, to the east and to the north. In the village people walk, so nothing grows there.
fn turf(at: Vec2) -> f32 {
    let trodden = at.length() + 9.0 * (noise(at / 7.0, 5) - 0.5);
    let bare = 0.65 * noise(at / 19.0, 1) + 0.35 * noise(at / 5.5, 2);
    let steep = {
        let rise = |to: Vec2| (height(at + to) - height(at - to)).abs() / 4.0;
        rise(Vec2::X * 2.0).max(rise(Vec2::Y * 2.0))
    };
    smooth(trodden, 24.0, 36.0) * smooth(bare, 0.24, 0.42) * (1.0 - smooth(steep, 0.35, 0.6))
}

/// Lets turf cover more of the land of one cell.
fn sow(land: &mut RecordSpec, grid: [i32; 2]) {
    #[expect(clippy::cast_precision_loss, reason = "the world is small")]
    let place = |x: usize, y: usize| {
        let squares = (SIDE - 1) as f32;
        Vec2::new(
            grid[0] as f32 * squares + x as f32,
            grid[1] as f32 * squares + y as f32,
        ) * STEP
    };
    let texture = |sub: &SubSpec| u32::from_le_bytes(sub.data[..4].try_into().unwrap());
    for quarter in 0..4_u8 {
        let layer = |subs: &[SubSpec], of: u32| {
            subs.iter()
                .position(|sub| sub.sig == *b"ATXT" && texture(sub) == of && sub.data[4] == quarter)
        };
        // The bed of the river stays free.
        let mut gravel = [0.0_f32; QUADRANT_SIDE * QUADRANT_SIDE];
        if let Some(at) = layer(&land.subs, GRAVEL) {
            for point in land.subs[at + 1].data.as_chunks::<8>().0 {
                let number = u16::from_le_bytes([point[0], point[1]]);
                gravel[usize::from(number)] =
                    f32::from_le_bytes([point[4], point[5], point[6], point[7]]);
            }
        }
        let (west, south) = quadrant_origin(quarter);
        let points = (0_u16..).zip(gravel).filter_map(|(number, gravel)| {
            let (x, y) = (
                usize::from(number) % QUADRANT_SIDE,
                usize::from(number) / QUADRANT_SIDE,
            );
            let covers = turf(place(west + x, south + y)) * (1.0 - gravel);
            (covers > 0.0).then_some((number, covers))
        });
        let points = encode_vtxt(&points.collect::<Vec<_>>());
        if points.is_empty() {
            continue;
        }
        if let Some(at) = layer(&land.subs, TURF) {
            land.subs[at + 1].data = points;
        } else {
            let header = encode_atxt(TURF, quarter, 1);
            let layers = [(*b"ATXT", header), (*b"VTXT", points)];
            // It lies on the gravel and below the rock.
            let after = layer(&land.subs, GRAVEL).map(|at| at + 2);
            let base = |sub: &SubSpec| sub.sig == *b"BTXT" && sub.data[4] == quarter;
            let after = after.or_else(|| Some(land.subs.iter().position(base)? + 1));
            let after = after.expect("each quarter has a texture below all others");
            let layers = layers.map(|(sig, data)| SubSpec {
                sig,
                data,
                extended: false,
            });
            land.subs.splice(after..after, layers);
        }
    }
}

/// The trees around the village, which count as one kind: some that stand where one looks, and more where the hills begin.
pub fn standing() -> TreesState {
    // To the east, to the north, which picture, and how high it is.
    let chosen = [
        (-33.0, -22.0, 0, 9.5),
        (-41.0, 4.0, 1, 8.0),
        (37.0, -30.0, 1, 10.0),
        (46.0, -8.0, 0, 8.5),
        (30.0, 34.0, 2, 11.0),
        (-26.0, 38.0, 0, 9.0),
        (8.0, 44.0, 2, 10.0),
        (-52.0, -40.0, 3, 7.5),
        (56.0, -46.0, 0, 9.0),
    ];
    let mut chance = Chance(77);
    let more = std::iter::from_fn(|| {
        let way = Vec2::from_angle(chance.between(0.0, std::f32::consts::TAU));
        let at = way * chance.between(62.0, 230.0);
        let kind = match chance.next() {
            ..0.35 => 0,
            ..0.6 => 1,
            ..0.93 => 2,
            _ => 3,
        };
        Some((at.x, at.y, kind, chance.between(6.0, 11.5)))
    });
    let grows = |(x, y, ..): &(f32, f32, usize, f32)| turf(Vec2::new(*x, *y)) > 0.5;
    let trees = chosen.into_iter().chain(more.filter(grows).take(150));
    let trees = trees.map(|(x, north, kind, high)| {
        let corner = [[0.0, 0.0], [0.5, 0.0], [0.0, 0.5], [0.5, 0.5]][kind];
        let corner = Vec2::from(corner);
        TreeState {
            // A little of the trunk is in the ground.
            place: Vec3::new(x, height(Vec2::new(x, north)) - 0.15, -north),
            size: Vec2::splat(high),
            part: Rect::from_corners(corner, corner + 0.5),
        }
    });
    TreesState {
        bright: 1.0,
        picture: TREES.into(),
        trees: Shared(trees.collect()),
    }
}
