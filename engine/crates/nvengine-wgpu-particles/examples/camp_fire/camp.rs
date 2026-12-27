// SPDX-License-Identifier: GPL-3.0-only

//! The village with a camp fire beside it, two chimneys that smoke, and dust in its open house.
//!
//! The effects come out of files, as those of the games do: the fire is a model of its own, and the smoke of a chimney is the
//! addon node of a model that has nothing else.

use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};
use nvdata_nif::model::{Model, ModelPart, Transform};
use nvdata_nif::particles::{ModifierKind, Object, Particles};
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_testkit::places::{Place, Records, Size, Stand, Village};
use nvengine_world::axes::to_plugin;
use nvsim_world::Space;

use crate::{effects, pictures};

/// Where the fire is.
pub const FIRE: Vec3 = Vec3::new(9.0, 0.0, 43.5);
/// Where chimneys smoke: their upper ends.
const CHIMNEYS: [Vec3; 2] = [Vec3::new(0.5, 5.9, 39.1), Vec3::new(21.25, 5.9, 33.75)];
/// Between the window of the open house and where the sun shines on its wall.
const LIGHT: Vec3 = Vec3::new(12.9, 1.25, -5.7);

/// The number of the addon node.
const SMOKE: u32 = 3;
/// Its first id, which nobody else in the village has.
const IDS: u32 = 0x900;
/// The first of what stands there.
const PLACED: u32 = 0x980;

/// The models, in the order of their ids.
const MODELS: [&str; 4] = ["hearth", "camp fire", "chimney smoke", "dust in the light"];

/// The village with its camp.
#[derive(Debug, Clone, Copy)]
pub struct Camp;

impl Place for Camp {
    fn space(&self) -> Space {
        Village.space()
    }

    fn stands(&self) -> Vec<Stand> {
        Village.stands()
    }

    fn records(&self, size: Size) -> Records {
        let mut records = Village.records(size);
        for (id, name) in (IDS..).zip(MODELS) {
            let path = format!("made\\{name}.nif\0");
            let object = RecordSpec::new(b"STAT", id).sub(b"MODL", path.as_bytes());
            records.top.push(object);
        }
        // At most 150 particles for each chimney.
        let node = RecordSpec::new(b"ADDN", IDS + 0x40)
            .sub(b"MODL", b"made\\smoke of a chimney.nif\0")
            .sub(b"DATA", &SMOKE.to_le_bytes())
            .sub(b"DNAM", &[150, 0, 0, 0]);
        records.top.push(node);
        let things = [(0, FIRE), (1, FIRE), (3, LIGHT)];
        let things = things.into_iter().chain(CHIMNEYS.map(|place| (2, place)));
        let placed = (PLACED..).zip(things).map(|(id, (model, place))| {
            let place = to_plugin(place).into_iter().chain([0.0; 3]);
            let place: Vec<u8> = place.flat_map(f32::to_le_bytes).collect();
            RecordSpec::new(b"REFR", id)
                .sub(b"NAME", &(IDS + model).to_le_bytes())
                .sub(b"DATA", &place)
        });
        records.outside[0].1.extend(placed);
        records
    }

    fn files(&self, size: Size) -> Vec<(String, Vec<u8>)> {
        let mut files = Village.files(size);
        let mut chimney = effects::file(&[]);
        chimney.objects.push(Object {
            name: "Smoke".to_owned(),
            parent: Some(0),
            addon: Some(SMOKE),
            in_model: true,
            ..Object::default()
        });
        let smoke = effects::smoke(11.0, 17.0, 7.0);
        let bytes = |effect: &Particles| {
            let file = effect.to_file().and_then(|file| file.write());
            file.expect("the effect is sound")
        };
        files.extend(
            [
                (MODELS[0], hearth()),
                (MODELS[1], bytes(&effects::camp_fire())),
                (MODELS[2], bytes(&chimney)),
                (MODELS[3], bytes(&dust())),
                ("smoke of a chimney", bytes(&effects::file(&[(smoke, 0.0)]))),
            ]
            .map(|(name, bytes)| (format!("meshes/made/{name}.nif"), bytes)),
        );
        files.extend(pictures::all());
        files
    }
}

/// Small grains of dust, and a haze that is hardly seen between them.
fn dust() -> Particles {
    let mut haze = effects::smoke(45.0, 26.0, 5.0);
    (haze.adds, haze.is_lit) = (true, false);
    (haze.emitter.speed, haze.emitter.speed_variation) = (3.0, 2.0);
    haze.modifiers.retain(|one| {
        !matches!(
            one,
            ModifierKind::Gravity { .. } | ModifierKind::Scale { .. }
        )
    });
    for one in &mut haze.modifiers {
        if let ModifierKind::SimpleColour { colours, .. } = one {
            *colours = [[1.0, 0.85, 0.62, 0.055]; 3];
        }
    }
    let grains = effects::dust([150.0, 110.0, 95.0], 60.0);
    effects::file(&[(haze, 0.0), (grains, 0.0)])
}

/// Stones in a ring, and logs that lean on each other.
fn hearth() -> Vec<u8> {
    let ball: Vec<_> = (0..=6_u8)
        .map(|ring| {
            let turn = f32::from(ring) / 6.0 * TAU / 2.0;
            [turn.sin(), turn.cos()]
        })
        .collect();
    let stones = (0..11_u8).map(|number| {
        let part = f32::from(number);
        let turn = Quat::from_rotation_y(part / 11.0 * TAU);
        let odd = (part * 2.4).sin();
        let sides = Vec3::new(0.12 + 0.02 * odd, 0.085 + 0.02 * odd, 0.10);
        let place = turn * Vec3::Z * (0.5 + 0.03 * odd) + Vec3::Y * 0.05;
        let turn = turn * Quat::from_rotation_z(odd * 0.3);
        round(&ball, "ash", |at| {
            place + turn * (at * sides * (1.0 + 0.12 * (at.x * 5.0 + part).sin()))
        })
    });
    let log = [[0.0, 0.5], [0.045, 0.5], [0.055, -0.5], [0.0, -0.5]];
    let logs = (0..6_u8).map(|number| {
        let part = f32::from(number);
        let turn = Quat::from_rotation_y(part / 6.0 * TAU + 0.4);
        let lean = turn * Quat::from_rotation_x(-0.95 - 0.08 * (part * 1.7).sin());
        let place = turn * Vec3::Z * 0.27 + Vec3::Y * 0.21;
        round(&log, "bark", |at| {
            place + lean * (at * Vec3::new(1.0, 0.72, 1.0))
        })
    });
    let ashes = [[0.0, 0.035], [0.3, 0.025], [0.5, 0.0]];
    let ashes = round(&ashes, "ash", |at| at);
    let model = Model {
        parts: stones.chain(logs).chain([ashes]).collect(),
        left_out: Vec::new(),
    };
    let file = model.to_file().and_then(|file| file.write());
    file.expect("the model is sound")
}

/// Rings around an axis that goes up, each with how wide it is and how high, from the top down. `put` says where a place of it
/// comes to lie.
fn round(rings: &[[f32; 2]], texture: &str, put: impl Fn(Vec3) -> Vec3) -> ModelPart {
    const SIDES: u16 = 12;
    let mut part = ModelPart {
        transform: Transform::default(),
        textures: vec![format!("textures\\made\\{texture}.dds")],
        ..ModelPart::default()
    };
    let (mut normals, mut uv) = (Vec::new(), Vec::new());
    let place = |ring: usize, side: u16| {
        let [wide, high] = rings[ring];
        let (sin, cos) = (f32::from(side) / f32::from(SIDES) * TAU).sin_cos();
        put(Vec3::new(sin * wide, high, cos * wide))
    };
    for ring in 0..rings.len() {
        for side in 0..=SIDES {
            part.positions.push(to_plugin(place(ring, side)));
            let across = place(ring, side + 1) - place(ring, side + SIDES - 1);
            let down =
                place((ring + 1).min(rings.len() - 1), side) - place(ring.saturating_sub(1), side);
            let front = down.cross(across).normalize_or(Vec3::Y);
            normals.push(to_plugin(front).map(|number| number / 70.0));
            let along = f32::from(u16::try_from(ring).expect("there are few rings"));
            uv.push([f32::from(side) / f32::from(SIDES), along / 4.0]);
        }
    }
    let row = SIDES + 1;
    for ring in 0..u16::try_from(rings.len() - 1).expect("there are few rings") {
        for side in 0..SIDES {
            let first = ring * row + side;
            part.triangles.push([first, first + row, first + row + 1]);
            part.triangles.push([first, first + row + 1, first + 1]);
        }
    }
    part.normals = Some(normals);
    part.uv = Some(uv);
    part
}
