// SPDX-License-Identifier: GPL-3.0-only

//! A street in the valley of the [hills](super::Hills), without which it cannot be: houses, poles and two water towers
//! stand before the sky on every side and throw shadows. In the middle are a few things of one colour each. Its ids are
//! 0x380 to 0x4ff.

use bevy::math::Vec3;
use nvdata_nif::model::ModelPart;
use nvengine_world::axes::to_plugin;
use nvsim_actors::Look;
use nvsim_world::Space;

use super::hills::WORLD;
use super::{Hills, Place, Records, Size, Stand};
use crate::models::{File, block, model, moved, named, squares, surface, texture};
use crate::things::{FENCE, Thing, UNSEEN, at};

/// The first of its models.
const MODELS: u32 = 0x380;
/// The first of what stands along the street.
const FIRST: u32 = 0x400;

/// The red box.
pub const BOX: Thing = Thing::a_box(0x3f0, Vec3::new(-1.5, 0.5, 0.0));
/// The blue post.
pub const POST: Thing = Thing::post(0x3f1, Vec3::new(1.5, 1.0, 0.0));

/// The place.
#[derive(Debug, Clone, Copy)]
pub struct Street;

impl Place for Street {
    fn space(&self) -> Space {
        Hills.space()
    }

    fn stands(&self) -> Vec<Stand> {
        vec![Stand {
            feet: Vec3::Z * 6.0,
            look: Look::level(0),
            sees: vec![BOX, POST],
        }]
    }

    fn records(&self, _: Size) -> Records {
        let models = models();
        let base = |model: &str| {
            let place = models.iter().position(|(name, _)| *name == model);
            MODELS + u32::try_from(place.expect("the model is there")).expect("there are few")
        };
        let mut things = vec![
            BOX.record(),
            POST.record(),
            at(0x3f2, FENCE, Vec3::new(0.0, 0.5, -3.0)),
            // Right in front of the first camera, and it is seen as nothing.
            at(0x3f3, UNSEEN, Vec3::new(0.0, 1.6, 5.0)),
        ];
        things.extend((FIRST..).zip(THINGS).map(|(number, (name, east, south))| {
            at(number, base(name), Vec3::new(east, 0.0, south))
        }));
        Records {
            top: (models.iter().map(|(name, _)| named(base(name), name))).collect(),
            outside: vec![(WORLD, things)],
            ..Records::default()
        }
    }

    fn files(&self, _: Size) -> Vec<(String, Vec<u8>)> {
        let models = models().into_iter();
        let models = models.map(|(name, parts)| model(name, parts));
        models.chain(textures()).collect()
    }
}

/// The files of their textures.
pub(super) fn textures() -> [File; 6] {
    [
        ("wall", squares(0x00b8_ac98, 0x00b2_a692)),
        ("roof", squares(0x006e_4438, 0x0068_4034)),
        ("dark", squares(0x0024_2826, 0x0020_2422)),
        ("wood", squares(0x0064_5040, 0x005c_4a3a)),
        ("tank", squares(0x008c_7466, 0x0084_6c5e)),
        ("crate", squares(0x009a_7448, 0x0086_6440)),
    ]
    .map(|(name, bytes)| surface(name, bytes))
}

/// The blocks that a body bumps into at one of the models, each between two corners. Nobody comes as high as a roof.
pub(super) fn bumps(name: &str) -> Vec<[Vec3; 2]> {
    let around = |half: f32, deep: f32, high: f32, x: f32, z: f32| {
        [
            Vec3::new(x - half, 0.0, z - deep),
            Vec3::new(x + half, high, z + deep),
        ]
    };
    match name {
        "wide" => vec![around(4.5, 3.0, 3.2, 0.0, 0.0)],
        "deep" => vec![around(3.0, 4.5, 3.2, 0.0, 0.0)],
        "pole" => vec![around(0.14, 0.14, 7.5, 0.0, 0.0)],
        "tower" => LEGS.map(|(x, z)| around(0.125, 0.125, 7.0, x, z)).to_vec(),
        _ => vec![around(0.6, 0.6, 1.2, 0.0, 0.0)],
    }
}

/// The models by name, each with its parts.
pub(super) fn models() -> [(&'static str, Vec<ModelPart>); 5] {
    [
        ("wide", house(9.0, 6.0)),
        ("deep", house(6.0, 9.0)),
        ("pole", pole()),
        ("tower", tower()),
        ("crate", vec![part([1.2; 3], Vec3::Y * 0.6, "crate", 1.0)]),
    ]
}

/// What stands where: the name of a model, and metres to the east and to the south.
pub(super) const THINGS: [(&str, f32, f32); 30] = [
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
pub(super) fn roof(width: f32, high: f32, depth: f32, above: f32) -> ModelPart {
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

/// Where the legs of a tower are, from its middle.
const LEGS: [(f32, f32); 4] = [(-1.5, -1.5), (1.5, -1.5), (1.5, 1.5), (-1.5, 1.5)];

fn tower() -> Vec<ModelPart> {
    let mut parts = vec![
        part([3.6, 2.8, 3.6], Vec3::Y * 8.4, "tank", 2.0),
        roof(4.0, 1.2, 4.1, 9.8),
        part([4.4, 0.2, 4.4], Vec3::Y * 6.9, "wood", 2.0),
    ];
    for (x, z) in LEGS {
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
