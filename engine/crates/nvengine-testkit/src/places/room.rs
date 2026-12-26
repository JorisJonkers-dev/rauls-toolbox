// SPDX-License-Identifier: GPL-3.0-only

//! An inner cell with a floor, walls, a window to the south and a few things. Its ids are 8 and 0x300 to 0x30f.

use bevy::math::{FloatExt, Vec2, Vec3};
use nvdata_nif::model::{ModelPart, Transform};
use nvengine_world::axes::to_plugin;
use nvsim_actors::Look;
use nvsim_testkit::{CellSpec, cell, id};
use nvsim_world::Space;

use super::{Place, Records, Size, Stand, hills};
use crate::models::{File, block, model, named, surface, texture};
use crate::things::{BOX, POST, Thing, at};

/// The inner cell.
const ROOM: u32 = 0x300;
/// The object whose model is the room itself.
const WALLS: u32 = 8;

/// A board on which no light falls. It hangs beside the window.
pub const LAMP: Thing = Thing::board(0x304, Vec3::new(2.9, 1.8, 2.9));

/// Half of the room along each side, in metres. Its floor is at a height of 0.
const HALF: Vec3 = Vec3::new(4.0, 1.6, 3.0);

/// The place.
#[derive(Debug, Clone, Copy)]
pub struct Room;

impl Place for Room {
    fn space(&self) -> Space {
        Space::Inside(id(0, ROOM))
    }

    /// Somebody who comes in. The window is on the other side.
    fn stands(&self) -> Vec<Stand> {
        vec![Stand {
            feet: Vec3::new(-2.4, 0.0, -2.4),
            // 2.6 of the 6.28 parts of a turn.
            look: Look::level(27_120),
            sees: vec![LAMP],
        }]
    }

    fn records(&self, _: Size) -> Records {
        let things = vec![
            at(0x301, WALLS, Vec3::ZERO),
            at(0x302, BOX, Vec3::new(3.2, 0.5, -2.2)),
            at(0x303, POST, Vec3::new(-3.6, 1.0, 2.6)),
            LAMP.record(),
        ];
        Records {
            top: vec![named(WALLS, "room")],
            rooms: vec![CellSpec::new(cell(ROOM, None), things)],
            ..Records::default()
        }
    }

    fn files(&self, size: Size) -> Vec<(String, Vec<u8>)> {
        let walls = model("room", walls());
        [walls].into_iter().chain(textures(size.pixels)).collect()
    }
}

/// The model of the room itself.
fn walls() -> Vec<ModelPart> {
    let Vec3 { x, y, z } = HALF;
    let top = 2.0 * y;
    // As thick as the walls.
    let out = 0.3;
    let wall = |from: [f32; 3], to: [f32; 3]| slab(from.into(), to.into(), "plaster");
    let wood = |from: [f32; 3], to: [f32; 3]| slab(from.into(), to.into(), "planks");
    let mut parts = vec![
        wood([-x, -0.1, -z], [x, 0.0, z]),
        wall([-x, top, -z], [x, top + 0.1, z]),
        wall([-x - out, 0.0, -z], [-x, top, z]),
        wall([x, 0.0, -z], [x + out, top, z]),
        wall([-x, 0.0, -z - out], [x, top, -z]),
        // Around the window.
        wall([-x, 0.0, z], [-1.5, top, z + out]),
        wall([1.5, 0.0, z], [x, top, z + out]),
        wall([-1.5, 0.0, z], [1.5, 0.9, z + out]),
        wall([-1.5, 2.5, z], [1.5, top, z + out]),
        wood([-1.6, 0.86, z - 0.12], [1.6, 0.92, z + out]),
        wood([-0.04, 0.9, z + 0.1], [0.04, 2.5, z + 0.18]),
    ];
    for beam in [-3.0, -1.0, 1.0, 3.0] {
        parts.push(wood([beam - 0.1, top - 0.24, -z], [beam + 0.1, top, z]));
    }
    // A table before the window.
    parts.push(wood([-1.0, 0.72, 0.4], [1.0, 0.78, 1.5]));
    for [left, near] in [[-0.95, 0.45], [0.87, 0.45], [-0.95, 1.37], [0.87, 1.37]] {
        parts.push(wood([left, 0.0, near], [left + 0.08, 0.72, near + 0.08]));
    }
    parts
}

/// The files of its textures.
pub(super) fn textures(pixels: u32) -> [File; 2] {
    let planks = |at: Vec2| {
        let plank = at.y * 5.0;
        let along = Vec2::new(at.x * 0.25, at.y);
        let grain = hills::cloud(Vec2::new(along.x, along.y + plank.floor() * 0.37), 24, 51);
        let gap = (plank.fract() - 0.5).abs().remap(0.46, 0.5, 1.0, 0.35);
        let light = 0.2 + 0.6 * grain + 0.25 * hills::tile(Vec2::new(0.0, at.y), 5, 52);
        Vec3::new(0.30, 0.20, 0.13).lerp(Vec3::new(0.62, 0.45, 0.29), light) * gap.clamp(0.35, 1.0)
    };
    let plaster = |at: Vec2| {
        let stain = hills::cloud(at, 3, 53);
        let light = 0.72 + 0.25 * stain + 0.08 * (hills::tile(at, 128, 54) - 0.5);
        Vec3::new(0.86, 0.80, 0.68) * light
    };
    [
        surface("planks", hills::picture(pixels, planks)),
        surface("plaster", hills::picture(pixels, plaster)),
    ]
}

/// A block between two corners, with a texture that is there once in two metres.
pub(super) fn slab(from: Vec3, to: Vec3, name: &str) -> ModelPart {
    let sides = to - from;
    let mut part = block(sides.to_array(), 1.0);
    let uv = part.uv.iter_mut().flatten().enumerate();
    for (number, uv) in uv {
        // Four corners for each face: two to the sides, two up and down, and two to the front and back.
        let face = match number / 8 {
            0 => [sides.z, sides.y],
            1 => [sides.x, sides.z],
            _ => [sides.x, sides.y],
        };
        *uv = [uv[0] * face[0] / 2.0, uv[1] * face[1] / 2.0];
    }
    ModelPart {
        textures: texture(name),
        transform: Transform {
            translation: to_plugin(from.midpoint(to)),
            ..Transform::default()
        },
        ..part
    }
}
