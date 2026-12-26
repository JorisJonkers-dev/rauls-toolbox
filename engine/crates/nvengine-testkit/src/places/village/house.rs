// SPDX-License-Identifier: GPL-3.0-only

//! What stands in the village besides the houses of the street: a house that is open and what is in it, the bell, the fire,
//! and the things that can be taken.

use std::f32::consts::TAU;

use bevy::math::{Vec2, Vec3};
use nvdata_nif::model::ModelPart;
use nvengine_world::axes::to_plugin;

use super::Piece;
use crate::models::{File, block, moved, squares, surface, texture};
use crate::places::room::slab;
use crate::places::street::roof;
use crate::places::{hills, room, street};

/// What stands where, in metres to the east and to the south.
pub const PLACES: &[(&str, f32, f32)] = &[
    ("open-house", 11.0, -7.4),
    ("table", 11.9, -5.9),
    ("shelf", 13.7, -8.0),
    ("bed", 8.7, -8.9),
    ("bell", 0.0, -4.0),
    ("fire", -1.7, 5.2),
    ("bench", 2.4, -7.4),
];

/// The models by name, each with its parts and with the blocks that a body bumps into.
pub fn pieces() -> Vec<Piece> {
    vec![house(), table(), shelf(), bed(), bell(), fire(), bench()]
}

/// The models of the things that can be taken, each around its middle.
pub fn things() -> [(&'static str, Vec<ModelPart>); 5] {
    let round = turned;
    let bar = |sides: [f32; 3], middle: Vec3| {
        let part = ModelPart {
            textures: texture("iron"),
            ..block(sides, 1.0)
        };
        moved(part, middle)
    };
    [
        (
            "clapper",
            vec![
                // It lies on its side.
                bar([0.34, 0.035, 0.035], Vec3::new(-0.05, -0.02, 0.0)),
                bar([0.05, 0.09, 0.03], Vec3::new(-0.23, -0.02, 0.0)),
                moved(
                    round(
                        &[
                            [0.0, 0.055],
                            [0.04, 0.04],
                            [0.055, 0.0],
                            [0.04, -0.04],
                            [0.0, -0.055],
                        ],
                        "brass",
                    ),
                    Vec3::new(0.14, 0.0, 0.0),
                ),
            ],
        ),
        (
            "flask",
            vec![round(
                &[
                    [0.0, 0.13],
                    [0.022, 0.13],
                    [0.022, 0.09],
                    [0.06, 0.05],
                    [0.06, -0.12],
                    [0.0, -0.12],
                ],
                "tank",
            )],
        ),
        (
            "tin",
            vec![
                round(&[[0.0, 0.06], [0.045, 0.06], [0.045, 0.045]], "iron"),
                round(&[[0.044, 0.045], [0.044, -0.045]], "label"),
                round(&[[0.045, -0.045], [0.045, -0.06], [0.0, -0.06]], "iron"),
            ],
        ),
        (
            "wrench",
            vec![
                bar([0.22, 0.02, 0.03], Vec3::ZERO),
                bar([0.05, 0.02, 0.07], Vec3::new(0.12, 0.0, 0.0)),
                bar([0.04, 0.02, 0.02], Vec3::new(0.155, 0.0, 0.028)),
                bar([0.04, 0.02, 0.02], Vec3::new(0.155, 0.0, -0.028)),
            ],
        ),
        (
            "coin",
            vec![round(
                &[[0.0, 0.002], [0.012, 0.002], [0.012, -0.002], [0.0, -0.002]],
                "brass",
            )],
        ),
    ]
}

/// The files of the textures, with those of the street and of the room that the models here have too.
pub fn textures(pixels: u32) -> Vec<File> {
    let cloth = |at: Vec2| {
        let stripe = if (at.y * 8.0).fract() < 0.3 { 0.8 } else { 1.0 };
        Vec3::new(0.52, 0.24, 0.18) * stripe * (0.85 + 0.2 * hills::cloud(at, 16, 61))
    };
    let mut all = vec![
        surface("cloth", hills::picture(pixels, cloth)),
        surface("iron", squares(0x0056_5450, 0x004e_4c48)),
        surface("brass", squares(0x00b0_8a3c, 0x00a6_8236)),
        surface("label", squares(0x00a0_3c28, 0x00c8_b48c)),
        surface("ember", squares(0x00ff_9824, 0x00ff_a02c)),
    ];
    all.extend(room::textures(pixels));
    all.extend(street::textures());
    all
}

/// Half of the house along each side, and how high its walls are.
const HALF: Vec3 = Vec3::new(3.0, 2.7, 2.7);
/// How thick its walls are.
const WALL: f32 = 0.2;
/// Where the way in begins and ends on the southern wall, how high it is, and the window beside it.
const DOOR: [f32; 2] = [-1.7, -0.5];
const LINTEL: f32 = 2.15;
const WINDOW: [f32; 2] = [0.1, 1.9];
const SILL: [f32; 2] = [0.95, 2.0];

fn wood(from: [f32; 3], to: [f32; 3]) -> ModelPart {
    slab(from.into(), to.into(), "planks")
}

/// The open house. Its way in and a window are to the south, and there is a window on each other side.
fn house() -> Piece {
    let Vec3 { x, y: top, z } = HALF;
    let (out, deep) = (x + WALL, z + WALL);
    // Each side has two walls beside its opening, and one over and one under it.
    let south = |from: f32, to: f32, low: f32, high: f32| {
        [Vec3::new(from, low, z), Vec3::new(to, high, deep)]
    };
    let mut walls = vec![
        south(-out, DOOR[0], 0.0, top),
        south(DOOR[0], DOOR[1], LINTEL, top),
        south(DOOR[1], WINDOW[0], 0.0, top),
        south(WINDOW[0], WINDOW[1], 0.0, SILL[0]),
        south(WINDOW[0], WINDOW[1], SILL[1], top),
        south(WINDOW[1], out, 0.0, top),
    ];
    let north = [(-out, -0.7, 0.0, top), (-0.7, 0.7, 0.0, SILL[0])];
    let north = north
        .into_iter()
        .chain([(-0.7, 0.7, SILL[1], top), (0.7, out, 0.0, top)]);
    walls.extend(
        north.map(|(from, to, low, high)| [Vec3::new(from, low, -deep), Vec3::new(to, high, -z)]),
    );
    for (from, to) in [(-out, -x), (x, out)] {
        let side = |near: f32, far: f32, low: f32, high: f32| {
            [Vec3::new(from, low, near), Vec3::new(to, high, far)]
        };
        walls.extend([
            side(-z, -0.6, 0.0, top),
            side(-0.6, 0.6, 0.0, SILL[0]),
            side(-0.6, 0.6, SILL[1], top),
            side(0.6, z, 0.0, top),
        ]);
    }
    let mut parts: Vec<_> = walls
        .iter()
        .map(|[from, to]| slab(*from, *to, "plaster"))
        .collect();
    parts.extend([
        // The floor lies on the land, and the ceiling under the roof.
        wood([-x, -0.05, -z], [x, 0.03, deep]),
        wood([-out, top, -deep], [out, top + 0.06, deep]),
        roof(2.0 * out + 0.7, 1.7, 2.0 * deep + 0.7, top + 0.06),
        // Around the way in, and the sill of the window.
        wood(
            [DOOR[0] - 0.08, 0.0, z - 0.03],
            [DOOR[0], LINTEL, deep + 0.03],
        ),
        wood(
            [DOOR[1], 0.0, z - 0.03],
            [DOOR[1] + 0.08, LINTEL, deep + 0.03],
        ),
        wood(
            [DOOR[0] - 0.08, LINTEL, z - 0.03],
            [DOOR[1] + 0.08, LINTEL + 0.1, deep + 0.03],
        ),
        wood(
            [WINDOW[0] - 0.05, SILL[0] - 0.04, z - 0.08],
            [WINDOW[1] + 0.05, SILL[0], deep + 0.08],
        ),
        wood([0.97, SILL[0], z + 0.07], [1.03, SILL[1], z + 0.13]),
    ]);
    for beam in [-1.5, 0.0, 1.5] {
        parts.push(wood([beam - 0.08, top - 0.18, -z], [beam + 0.08, top, z]));
    }
    // The door itself stands open along the wall outside.
    parts.push(wood(
        [DOOR[0] - 1.2, 0.05, deep + 0.05],
        [DOOR[0] - 0.05, LINTEL - 0.02, deep + 0.11],
    ));
    Piece {
        name: "open-house",
        parts,
        bumps: walls,
    }
}

/// A table with two cups on it. Its board is 0.78 metres high.
fn table() -> Piece {
    let mut parts = vec![wood([-0.9, 0.72, -0.45], [0.9, 0.78, 0.45])];
    for (x, z) in [(-0.8, -0.35), (0.8, -0.35), (0.8, 0.35), (-0.8, 0.35)] {
        parts.push(wood([x - 0.04, 0.0, z - 0.04], [x + 0.04, 0.72, z + 0.04]));
    }
    let cup = [
        [0.0, 0.02],
        [0.026, 0.02],
        [0.032, 0.09],
        [0.038, 0.09],
        [0.03, 0.0],
    ];
    for place in [Vec3::new(0.55, 0.78, 0.1), Vec3::new(0.35, 0.78, -0.22)] {
        parts.push(moved(turned(&cup, "tank"), place));
    }
    Piece {
        name: "table",
        parts,
        bumps: vec![[Vec3::new(-0.9, 0.0, -0.45), Vec3::new(0.9, 0.78, 0.45)]],
    }
}

/// A shelf that leans at the eastern wall, with jars on its boards.
fn shelf() -> Piece {
    let (from, to) = (Vec3::new(-0.2, 0.0, -0.7), Vec3::new(0.2, 1.9, 0.7));
    let mut parts = vec![
        wood([from.x, 0.0, from.z], [to.x, to.y, from.z + 0.04]),
        wood([from.x, 0.0, to.z - 0.04], [to.x, to.y, to.z]),
    ];
    let jar = [
        [0.0, 0.2],
        [0.045, 0.2],
        [0.05, 0.16],
        [0.065, 0.13],
        [0.065, 0.0],
    ];
    for (high, jars) in [(0.3, 2), (0.85, 4), (1.4, 3)] {
        parts.push(wood([from.x, high - 0.03, from.z], [to.x, high, to.z]));
        for jar_number in 0..jars {
            let along = -0.5 + 0.27 * f32::from(u8::try_from(jar_number).unwrap_or(0));
            let name = if jar_number == 1 { "label" } else { "tank" };
            parts.push(moved(turned(&jar, name), Vec3::new(0.0, high, along)));
        }
    }
    Piece {
        name: "shelf",
        parts,
        bumps: vec![[from, to]],
    }
}

fn bed() -> Piece {
    let cloth = |from: [f32; 3], to: [f32; 3]| slab(from.into(), to.into(), "cloth");
    let parts = vec![
        wood([-0.5, 0.0, -1.0], [0.5, 0.3, 1.0]),
        wood([-0.5, 0.0, -1.06], [0.5, 0.85, -1.0]),
        cloth([-0.47, 0.3, -0.98], [0.47, 0.46, 0.98]),
        slab(
            Vec3::new(-0.35, 0.46, -0.9),
            Vec3::new(0.35, 0.56, -0.5),
            "plaster",
        ),
    ];
    Piece {
        name: "bed",
        parts,
        bumps: vec![[Vec3::new(-0.5, 0.0, -1.06), Vec3::new(0.5, 0.5, 1.0)]],
    }
}

/// The bell between two posts, over a step of stone. It has no clapper.
fn bell() -> Piece {
    let bell = [
        [0.0, 0.62],
        [0.12, 0.60],
        [0.2, 0.52],
        [0.23, 0.3],
        [0.28, 0.12],
        [0.38, 0.0],
        [0.34, 0.0],
        [0.24, 0.13],
        [0.19, 0.3],
        [0.16, 0.5],
        [0.0, 0.56],
    ];
    let posts = [-0.85, 0.85].map(|x| {
        [
            Vec3::new(x - 0.09, 0.0, -0.09),
            Vec3::new(x + 0.09, 2.9, 0.09),
        ]
    });
    let step = [Vec3::new(-1.3, 0.0, -0.7), Vec3::new(1.3, 0.18, 0.7)];
    let mut parts = vec![
        slab(step[0], step[1], "wall"),
        wood([-1.15, 2.72, -0.1], [1.15, 2.9, 0.1]),
        wood([-0.05, 2.35, -0.05], [0.05, 2.72, 0.05]),
        moved(turned(&bell, "brass"), Vec3::Y * 1.75),
        roof(2.9, 0.55, 1.2, 2.9),
    ];
    parts.extend(posts.map(|[from, to]| slab(from, to, "planks")));
    Piece {
        name: "bell",
        parts,
        bumps: [step].into_iter().chain(posts).collect(),
    }
}

/// A barrel with a fire in it, on which no light falls.
fn fire() -> Piece {
    let mut barrel = [
        [0.0, 0.0],
        [0.3, 0.0],
        [0.3, 0.28],
        [0.32, 0.3],
        [0.3, 0.32],
        [0.3, 0.6],
        [0.32, 0.62],
        [0.3, 0.64],
        [0.3, 0.9],
        [0.27, 0.9],
        [0.27, 0.8],
        [0.0, 0.8],
    ];
    barrel.reverse();
    let flame = |wide: f32, high: f32, place: Vec3| {
        let rings = [
            [0.0, high],
            [wide * 0.35, high * 0.6],
            [wide, high * 0.2],
            [wide * 0.7, 0.0],
        ];
        let part = ModelPart {
            unlit: true,
            ..turned(&rings, "ember")
        };
        moved(part, place)
    };
    Piece {
        name: "fire",
        parts: vec![
            turned(&barrel, "iron"),
            flame(0.13, 0.55, Vec3::new(0.02, 0.8, 0.0)),
            flame(0.10, 0.36, Vec3::new(-0.13, 0.8, 0.07)),
            flame(0.09, 0.30, Vec3::new(0.12, 0.8, -0.1)),
        ],
        bumps: vec![[Vec3::new(-0.3, 0.0, -0.3), Vec3::new(0.3, 0.9, 0.3)]],
    }
}

fn bench() -> Piece {
    let parts = vec![
        wood([-0.9, 0.4, -0.2], [0.9, 0.46, 0.2]),
        wood([-0.8, 0.0, -0.16], [-0.7, 0.4, 0.16]),
        wood([0.7, 0.0, -0.16], [0.8, 0.4, 0.16]),
    ];
    Piece {
        name: "bench",
        parts,
        bumps: vec![[Vec3::new(-0.9, 0.0, -0.2), Vec3::new(0.9, 0.46, 0.2)]],
    }
}

/// How many sides something round has.
const SIDES: u16 = 16;

/// Something round: rings around the upright axis, each with half of its width and its height, from the top along the
/// outside. What is inside of a ring faces the axis.
fn turned(rings: &[[f32; 2]], name: &str) -> ModelPart {
    let mut part = ModelPart {
        textures: texture(name),
        ..ModelPart::default()
    };
    let (mut normals, mut uv) = (Vec::new(), Vec::new());
    for pair in rings.windows(2) {
        let [from, to] = [Vec2::from(pair[0]), Vec2::from(pair[1])];
        // Out of the ring, a quarter of a turn from the way along it.
        let along = (to - from).normalize();
        let out = Vec2::new(-along.y, along.x);
        let first = u16::try_from(part.positions.len()).expect("few rings");
        for side in 0..=SIDES {
            let angle = f32::from(side) / f32::from(SIDES) * TAU;
            let place = |ring: Vec2| Vec3::new(ring.x * angle.cos(), ring.y, ring.x * angle.sin());
            for (ring, high) in [(from, 0.0), (to, 1.0)] {
                part.positions.push(to_plugin(place(ring)));
                normals.push(to_plugin(place(out)).map(|number| number / 70.0));
                uv.push([f32::from(side) / 8.0, high]);
            }
            if side < SIDES {
                let at = first + side * 2;
                part.triangles.push([at, at + 2, at + 1]);
                part.triangles.push([at + 1, at + 2, at + 3]);
            }
        }
    }
    part.normals = Some(normals);
    part.uv = Some(uv);
    part
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The side of a triangle from which it is seen, and the normal of its first corner.
    fn sides(part: &ModelPart) -> impl Iterator<Item = (Vec3, Vec3)> {
        let normals = part.normals.as_ref().unwrap();
        part.triangles.iter().filter_map(|triangle| {
            let [a, b, c] = triangle.map(|at| Vec3::from(part.positions[usize::from(at)]));
            let front = (b - a).cross(c - a);
            let normal = Vec3::from(normals[usize::from(triangle[0])]);
            // At the axis two corners are one.
            (front.length() > 1e-4).then_some((front, normal))
        })
    }

    #[test]
    fn a_round_thing_is_seen_from_the_side_to_which_its_normals_point() {
        let known: Vec<_> = sides(&block([1.0; 3], 1.0)).collect();
        assert!(known.iter().all(|(front, normal)| front.dot(*normal) > 0.0));
        let ball = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0]];
        for (front, normal) in sides(&turned(&ball, "iron")) {
            assert!(front.dot(normal) > 0.0, "{front} {normal}");
        }
        let top = turned(&ball, "iron").normals.unwrap()[0];
        assert!(top[2] > 0.5, "{top:?}");
    }
}
