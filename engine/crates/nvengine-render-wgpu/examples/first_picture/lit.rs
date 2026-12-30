// SPDX-License-Identifier: GPL-3.0-only

//! Two rooms with a light of their own, as a plugin that adds them to the made-up world. Both have the walls, the table and
//! the window of the room of that world.
//!
//! The house behaves like the outside, so the sun comes in by day, and at night there are only the lamps. The cellar has the
//! light and the fog of its own record, whatever the clock says. Among the lamps is one of each kind that a record knows.

use bevy::math::{Vec2, Vec3};
use nvdata_nif::model::{Model, ModelPart};
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_loop::RunningGame;
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::things::UNSEEN;
use nvengine_world::axes::to_plugin;
use nvsim_actors::commands::join;
use nvsim_actors::{ActorCommand, CharacterId};
use nvsim_core::{CommandSource, PeerId};
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

use crate::world::thing;

/// The slot of the plugin, and the top byte of its ids: the plugin has one master.
const SLOT: u32 = 2;
const OWN: u32 = 1 << 24;

const HOUSE: u32 = 0x10;
const CELLAR: u32 = 0x11;
const BULB: u32 = 0x12;
const CRATE: u32 = 0x13;

/// The objects of the made-up world: the walls, a red box and a blue post.
const WALLS: u32 = 8;
const BOX: u32 = 2;
const POST: u32 = 3;

/// How long a metre is in a file.
const METRE: f32 = 70.0;

/// The marks of a lamp in its record.
const NEGATIVE: u32 = 1 << 2;
const FLICKERS: u32 = 1 << 3;
const PULSES: u32 = 1 << 7;
const SPOT_WITH_SHADOW: u32 = 1 << 10;

/// A lamp that hangs in a room.
struct Lamp {
    /// To the east, up and to the south, in metres.
    at: [f32; 3],
    /// Degrees about each axis of a file.
    turned: [f32; 3],
    radius: f32,
    colour: [u8; 3],
    marks: u32,
    exponent: f32,
    /// The whole cone of a spot, in degrees.
    angle: f32,
    fade: f32,
}

const PLAIN: Lamp = Lamp {
    at: [0.0; 3],
    turned: [0.0; 3],
    radius: 4.0,
    colour: [255; 3],
    marks: 0,
    exponent: 1.0,
    angle: 90.0,
    fade: 1.0,
};

/// Above the table, on the box, and in the corner of the post.
const IN_THE_HOUSE: [Lamp; 3] = [
    Lamp {
        at: [0.0, 2.05, 0.95],
        radius: 5.5,
        colour: [255, 206, 140],
        ..PLAIN
    },
    Lamp {
        at: [3.2, 1.25, -2.2],
        radius: 3.2,
        colour: [255, 120, 48],
        marks: FLICKERS,
        ..PLAIN
    },
    Lamp {
        at: [-3.3, 1.7, -2.2],
        radius: 2.8,
        colour: [96, 150, 255],
        exponent: 2.0,
        ..PLAIN
    },
];

/// A spot from the ceiling on the box, one that pulses at the post, and one that takes light away behind the table.
const IN_THE_CELLAR: [Lamp; 4] = [
    Lamp {
        at: [2.2, 2.9, -0.2],
        // It shines down when it is not turned, and this one shines to the box.
        turned: [-38.0, 20.0, 0.0],
        radius: 7.0,
        colour: [255, 232, 196],
        marks: SPOT_WITH_SHADOW,
        angle: 50.0,
        ..PLAIN
    },
    Lamp {
        at: [-3.0, 1.2, 2.2],
        radius: 3.0,
        colour: [90, 255, 120],
        marks: PULSES,
        ..PLAIN
    },
    Lamp {
        at: [0.6, 0.4, 2.2],
        radius: 2.6,
        colour: [70, 70, 70],
        marks: NEGATIVE,
        ..PLAIN
    },
    Lamp {
        at: [0.3, 0.95, 1.1],
        radius: 2.2,
        colour: [255, 170, 80],
        fade: 0.8,
        ..PLAIN
    },
];

/// The room in which somebody is.
pub fn house() -> Space {
    Space::Inside(id(SLOT, HOUSE))
}

/// The other one.
pub fn cellar() -> Space {
    Space::Inside(id(SLOT, CELLAR))
}

/// The plugin, which goes after that of the corner of the village.
pub fn plugin() -> PluginFile {
    let lamps = (OWN + 0x100..).zip(IN_THE_HOUSE.iter().chain(&IN_THE_CELLAR));
    let records = lamps.map(|(number, lamp)| lamp.record(number));
    let objects = [(BULB, "bulb"), (CRATE, "crate")].map(|(number, model)| {
        object(OWN + number).sub(b"MODL", format!("made\\{model}.nif\0").as_bytes())
    });
    let cells = vec![
        // It is inside, and behaves like the outside.
        CellSpec::new(cell(HOUSE, 0x81), things(0x1000, 0x100, &IN_THE_HOUSE)),
        CellSpec::new(
            cell(CELLAR, 1).sub(b"XCLL", &light()),
            things(0x2000, 0x103, &IN_THE_CELLAR),
        ),
    ];
    PluginFile::new()
        .master(MadeUpWorld::PLUGIN)
        .group(records.fold(GroupSpec::top(b"LIGH"), GroupSpec::record))
        .group(
            objects
                .into_iter()
                .fold(GroupSpec::top(b"STAT"), GroupSpec::record),
        )
        .group(inner_cells(cells))
}

fn cell(number: u32, marks: u8) -> RecordSpec {
    RecordSpec::new(b"CELL", OWN + number).sub(b"DATA", &[marks])
}

/// What is in both rooms, and its lamps. Each of them hangs in a small bulb.
fn things(first: u32, lamp: u32, lamps: &[Lamp]) -> Vec<RecordSpec> {
    let rests = [
        (WALLS, Vec3::ZERO, 0.0),
        (BOX, Vec3::new(3.2, 0.5, -2.2), 0.0),
        (POST, Vec3::new(-3.6, 1.0, 2.6), 0.0),
        (OWN + CRATE, Vec3::new(1.6, 0.0, -1.5), 25.0),
        (OWN + CRATE, Vec3::new(-2.6, 0.0, 0.9), 70.0),
    ];
    let rests = rests.map(|(base, at, around)| (base, at, [0.0, 0.0, around], 1.0));
    let hang = (OWN + lamp..).zip(lamps);
    let hang = hang.map(|(base, lamp)| (base, lamp.at.into(), lamp.turned, 1.0));
    let shines = lamps.iter().filter(|lamp| lamp.marks & NEGATIVE == 0);
    let bulbs = shines.map(|lamp| (OWN + BULB, lamp.at.into(), lamp.turned, 1.0));
    let all = rests.into_iter().chain(hang).chain(bulbs);
    let all = (OWN + first..).zip(all);
    all.map(|(number, (base, at, turned, size))| thing(number, base, at, turned, size))
        .collect()
}

/// The light of the cellar: little from all sides, a bluish light from a corner of the ceiling, and a thin fog.
fn light() -> Vec<u8> {
    let colours = [[24, 26, 34, 0], [40, 46, 64, 0], [30, 36, 46, 0]].concat();
    let fog = [1.0 * METRE, 14.0 * METRE].map(f32::to_le_bytes).concat();
    // The way in which the light goes: down to the south-west, so it comes from 50 degrees up in the north-east.
    let turn = [210_i32, -50].map(i32::to_le_bytes).concat();
    // How strong the directed light is, where drawing ends, and the power of the fog.
    let last = [1.0, 60.0 * METRE, 0.8].map(f32::to_le_bytes).concat();
    [colours, fog, turn, last].concat()
}

impl Lamp {
    fn record(&self, number: u32) -> RecordSpec {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is a small number above 0"
        )]
        let radius = (self.radius * METRE) as u32;
        let [r, g, b] = self.colour;
        let data = [
            // It burns for ever.
            (-1_i32).to_le_bytes(),
            radius.to_le_bytes(),
            [r, g, b, 0],
            self.marks.to_le_bytes(),
            self.exponent.to_le_bytes(),
            self.angle.to_le_bytes(),
            0_u32.to_le_bytes(),
            0.0_f32.to_le_bytes(),
        ];
        let record = RecordSpec::new(b"LIGH", number).sub(b"DATA", &data.concat());
        record.sub(b"FNAM", &self.fade.to_le_bytes())
    }
}

/// The model of a bulb and its texture, for the archive: a small ball on which no light falls.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let bulb = Model {
        parts: vec![ball(0.05 * METRE)],
        left_out: Vec::new(),
    };
    let file = bulb.to_file().and_then(|file| file.write());
    let bytes = file.expect("the model is sound");
    let glow = masked_file(4, 4, 1, &Layout::XRGB8888, |_, _, _| 0x00ff_f2cc);
    vec![
        ("meshes/made/bulb.nif".to_owned(), bytes),
        ("textures/made/bulb.dds".to_owned(), glow),
    ]
}

/// A ball of twelve by six sides around the middle.
fn ball(radius: f32) -> ModelPart {
    const AROUND: u16 = 12;
    const UP: u16 = 6;
    let points = (0..=UP).flat_map(|up| (0..AROUND).map(move |around| [around, up]));
    let points = points.map(|[around, up]| {
        let turn = |part: u16, of: u16| f32::from(part) / f32::from(of) * std::f32::consts::PI;
        let ring = Vec2::from_angle(turn(up, UP));
        let side = Vec2::from_angle(2.0 * turn(around, AROUND)) * ring.y;
        [side.x, side.y, -ring.x].map(|part| part * radius)
    });
    let positions: Vec<_> = points.collect();
    let rows = (0..UP).flat_map(|up| (0..AROUND).map(move |around| [around, up]));
    let sides = rows.flat_map(|[around, up]| {
        let point = |around: u16, up: u16| up * AROUND + around % AROUND;
        let [low, high] = [up, up + 1].map(|up| [point(around, up), point(around + 1, up)]);
        [[low[0], low[1], high[1]], [low[0], high[1], high[0]]]
    });
    ModelPart {
        triangles: sides.collect(),
        textures: vec!["textures\\made\\bulb.dds".to_owned()],
        uv: Some(vec![[0.5; 2]; positions.len()]),
        unlit: true,
        positions,
        ..ModelPart::default()
    }
}

/// Brings somebody into a room, whose body is seen as nothing. The lamps and the light of a room are known only where
/// somebody plays. Each of the two rooms has a player of its own, who stays there.
pub fn somebody_comes_in(game: &mut RunningGame, space: Space) {
    let number = u16::from(space == cellar());
    let command = join::Command {
        player: PeerId(number),
        character: CharacterId(number.into()),
        base: id(0, UNSEEN),
        space,
        at: to_plugin(Vec3::new(0.0, 0.0, -2.0)),
        around: 0,
    };
    game.send(CommandSource::Lab, ActorCommand::from(command))
        .expect("there is a number left");
}
