// SPDX-License-Identifier: GPL-3.0-only

//! A made-up street around the things of [`crate::world`], for whoever looks at the sky: houses, poles and a
//! water tower stand before it on every side and throw shadows.

use bevy::math::Vec3;
use nvdata_nif::model::ModelPart;
use nvengine_world::axes::to_plugin;

use crate::world::{More, block, moved, squares, texture};

pub fn street() -> More {
    More {
        models: models(),
        textures: textures(),
        things: THINGS.to_vec(),
    }
}

/// The models by name, each with its parts.
fn models() -> Vec<(&'static str, Vec<ModelPart>)> {
    vec![
        (
            "dust",
            vec![part([400.0, 0.1, 400.0], Vec3::NEG_Y * 0.05, "dust", 100.0)],
        ),
        ("wide", house(9.0, 6.0)),
        ("deep", house(6.0, 9.0)),
        ("pole", pole()),
        ("tower", tower()),
        ("crate", vec![part([1.2; 3], Vec3::Y * 0.6, "crate", 1.0)]),
    ]
}

/// The textures by name.
fn textures() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("dust", squares(0x00a4_8a68, 0x009c_8262)),
        ("wall", squares(0x00b8_ac98, 0x00b2_a692)),
        ("roof", squares(0x006e_4438, 0x0068_4034)),
        ("dark", squares(0x0024_2826, 0x0020_2422)),
        ("wood", squares(0x0064_5040, 0x005c_4a3a)),
        ("tank", squares(0x008c_7466, 0x0084_6c5e)),
        ("crate", squares(0x009a_7448, 0x0086_6440)),
    ]
}

/// What stands where: the name of a model, and metres to the east and to the south.
const THINGS: [(&str, f32, f32); 31] = [
    ("dust", 0.0, 0.0),
    // North.
    ("wide", -17.0, -30.0),
    ("deep", 3.0, -34.0),
    ("wide", 24.0, -31.0),
    // East.
    ("deep", 33.0, -13.0),
    ("wide", 37.0, 3.0),
    ("deep", 32.0, 18.0),
    // South.
    ("wide", 19.0, 33.0),
    ("deep", -1.0, 38.0),
    ("wide", -20.0, 32.0),
    // West.
    ("deep", -34.0, 15.0),
    ("wide", -38.0, -2.0),
    ("deep", -32.0, -17.0),
    ("tower", 13.0, -21.0),
    ("tower", -15.0, 22.0),
    // Along two streets.
    ("pole", -40.0, 24.0),
    ("pole", -24.0, 24.0),
    ("pole", -8.0, 24.0),
    ("pole", 8.0, 24.0),
    ("pole", 24.0, 24.0),
    ("pole", 40.0, 24.0),
    ("pole", -40.0, -22.0),
    ("pole", -24.0, -22.0),
    ("pole", -8.0, -22.0),
    ("pole", 8.0, -22.0),
    ("pole", 24.0, -22.0),
    ("pole", 40.0, -22.0),
    ("crate", 5.0, 3.0),
    ("crate", 6.6, 2.4),
    ("crate", -6.0, -5.0),
    ("crate", -4.0, 6.5),
];

fn part(sides: [f32; 3], middle: Vec3, name: &str, times: f32) -> ModelPart {
    let part = ModelPart {
        textures: texture(name),
        ..block(sides, times)
    };
    moved(part, middle)
}

/// A house of this width and depth, with a roof whose ridge goes along the longer side.
fn house(width: f32, depth: f32) -> Vec<ModelPart> {
    let high = 3.2;
    let mut parts = vec![
        part([width, high, depth], Vec3::Y * high / 2.0, "wall", 3.0),
        roof(width + 0.8, 2.2, depth + 0.8, high),
        part(
            [0.7, 1.4, 0.7],
            Vec3::new(width / 4.0, high + 2.0, depth / 8.0),
            "wall",
            1.0,
        ),
    ];
    // Windows and doors on every side, a hand in front of the wall.
    for (side, along, half, long) in [
        (Vec3::Z, Vec3::X, depth / 2.0, width),
        (Vec3::NEG_Z, Vec3::X, depth / 2.0, width),
        (Vec3::X, Vec3::Z, width / 2.0, depth),
        (Vec3::NEG_X, Vec3::Z, width / 2.0, depth),
    ] {
        for (at, wide, tall, middle) in [
            (-0.28, 1.4, 1.2, 1.7),
            (0.02, 1.0, 2.1, 1.05),
            (0.3, 1.4, 1.2, 1.7),
        ] {
            let sides = along * wide + side.abs() * 0.1 + Vec3::Y * tall;
            let place = side * half + along * at * long + Vec3::Y * middle;
            parts.push(part(sides.to_array(), place, "dark", 1.0));
        }
    }
    parts
}

/// A roof with two slopes and two ends.
fn roof(width: f32, high: f32, depth: f32, above: f32) -> ModelPart {
    let turned = depth > width;
    let (long, short) = if turned {
        (depth, width)
    } else {
        (width, depth)
    };
    let place = |x: f32, y: f32, z: f32| {
        if turned {
            Vec3::new(z, y, -x)
        } else {
            Vec3::new(x, y, z)
        }
    };
    let (x, z) = (long / 2.0, short / 2.0);
    let ridge = [place(-x, high, 0.0), place(x, high, 0.0)];
    let mut part = ModelPart {
        textures: texture("roof"),
        ..ModelPart::default()
    };
    let (mut normals, mut uv) = (Vec::new(), Vec::new());
    let mut side = |corners: &[Vec3]| {
        let front = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .normalize();
        let first = u16::try_from(part.positions.len()).expect("a roof is small");
        for (number, corner) in corners.iter().enumerate() {
            part.positions.push(to_plugin(*corner + Vec3::Y * above));
            normals.push(to_plugin(front).map(|number| number / 70.0));
            uv.push([[0.0, 3.0], [3.0, 3.0], [3.0, 0.0], [0.0, 0.0]][number]);
        }
        part.triangles.push([first, first + 1, first + 2]);
        if corners.len() == 4 {
            part.triangles.push([first, first + 2, first + 3]);
        }
    };
    let low = |x, z| place(x, 0.0, z);
    side(&[low(-x, z), low(x, z), ridge[1], ridge[0]]);
    side(&[low(x, -z), low(-x, -z), ridge[0], ridge[1]]);
    side(&[low(x, z), low(x, -z), ridge[1]]);
    side(&[low(-x, -z), low(-x, z), ridge[0]]);
    side(&[low(-x, -z), low(x, -z), low(x, z), low(-x, z)]);
    part.normals = Some(normals);
    part.uv = Some(uv);
    part
}

fn pole() -> Vec<ModelPart> {
    vec![
        part([0.28, 7.5, 0.28], Vec3::Y * 3.75, "wood", 1.0),
        part([2.4, 0.18, 0.18], Vec3::Y * 6.9, "wood", 1.0),
        part([1.8, 0.18, 0.18], Vec3::Y * 6.1, "wood", 1.0),
    ]
}

fn tower() -> Vec<ModelPart> {
    let mut parts = vec![
        part([3.6, 2.8, 3.6], Vec3::Y * 8.4, "tank", 2.0),
        roof(4.0, 1.2, 4.1, 9.8),
        part([4.4, 0.2, 4.4], Vec3::Y * 6.9, "wood", 2.0),
    ];
    for (x, z) in [(-1.5, -1.5), (1.5, -1.5), (1.5, 1.5), (-1.5, 1.5)] {
        parts.push(part([0.25, 7.0, 0.25], Vec3::new(x, 3.5, z), "wood", 1.0));
    }
    for high in [2.4, 4.8] {
        for z in [-1.5, 1.5] {
            parts.push(part(
                [3.0, 0.15, 0.15],
                Vec3::new(0.0, high, z),
                "wood",
                1.0,
            ));
            parts.push(part(
                [0.15, 0.15, 3.0],
                Vec3::new(z, high, 0.0),
                "wood",
                1.0,
            ));
        }
    }
    parts
}
