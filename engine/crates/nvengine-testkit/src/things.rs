// SPDX-License-Identifier: GPL-3.0-only

//! The objects that more than one place has. They are in every made-up world, and stand nowhere by themselves.

use bevy::math::Vec3;
use nvdata_nif::model::{Alpha, AlphaTest, ModelPart};
use nvdata_resolve::FormId;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{id, object};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;

use crate::models::{File, SIZE, block, model, moved, named, squares, surface, texture};

/// Grass, 12 metres wide and deep. Its upper side is at the height of the reference.
pub(crate) const GRASS: u32 = 1;
/// A red box.
pub(crate) const BOX: u32 = 2;
/// A blue post. It has no texture.
pub(crate) const POST: u32 = 3;
/// A yellow board on which no light falls.
pub(crate) const BOARD: u32 = 4;
/// A white fence, half of which is holes.
pub(crate) const FENCE: u32 = 5;
/// An object whose model is in no archive.
pub const LOST: u32 = 6;
/// An object without a model, which is seen as nothing. A test can take it for the body of a player.
pub const UNSEEN: u32 = 7;

/// How large the box, the post and the board are, in metres to the east, up and to the south.
const BOX_SIDES: Vec3 = Vec3::ONE;
const POST_SIDES: Vec3 = Vec3::new(0.4, 2.0, 0.4);
const BOARD_SIDES: Vec3 = Vec3::new(1.0, 0.5, 0.05);

/// A block of one colour that stands in the world, for a test that looks for it. Everything is in metres, with the axes
/// of `nvengine_world::axes`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thing {
    /// The number of its reference in the plugin of the world.
    number: u32,
    /// The number of its object.
    base: u32,
    /// Where its middle is before anybody moves it.
    pub middle: Vec3,
    /// How large it is along each axis.
    pub sides: Vec3,
}

impl Thing {
    /// The red box, a metre along each side.
    pub(crate) const fn a_box(number: u32, middle: Vec3) -> Self {
        Self {
            number,
            base: BOX,
            middle,
            sides: BOX_SIDES,
        }
    }

    /// The blue post, 0.4 metres wide and 2 metres high.
    pub(crate) const fn post(number: u32, middle: Vec3) -> Self {
        Self {
            number,
            base: POST,
            middle,
            sides: POST_SIDES,
        }
    }

    /// The yellow board, a metre wide and half a metre high.
    pub(crate) const fn board(number: u32, middle: Vec3) -> Self {
        Self {
            number,
            base: BOARD,
            middle,
            sides: BOARD_SIDES,
        }
    }

    /// Its reference, in a world whose plugin is the first one.
    #[must_use]
    pub fn id(self) -> FormId {
        id(0, self.number)
    }

    /// The command that moves it.
    #[must_use]
    pub fn moved_to(self, to: Vec3) -> WorldCommand {
        let to = to_plugin(to);
        let reference = self.id();
        WorldCommand::from(move_::Command { reference, to })
    }

    /// The record that places it.
    pub(crate) fn record(self) -> RecordSpec {
        at(self.number, self.base, self.middle)
    }
}

/// The record that places an object there. It is not turned.
pub(crate) fn at(number: u32, base: u32, place: Vec3) -> RecordSpec {
    let turned = [0.0; 3];
    RecordSpec::new(b"REFR", number)
        .sub(b"NAME", &base.to_le_bytes())
        .sub(b"DATA", &stands(place, turned))
}

/// Where a reference is, as its record has it, and how far it is turned about each axis of a file, in radians.
pub(crate) fn stands(place: Vec3, turned: [f32; 3]) -> Vec<u8> {
    let all = [to_plugin(place), turned];
    all.map(|three| three.map(f32::to_le_bytes).concat())
        .concat()
}

/// The records of the objects.
pub(crate) fn objects() -> Vec<RecordSpec> {
    vec![
        named(GRASS, "ground"),
        named(BOX, "box"),
        named(POST, "post"),
        named(BOARD, "board"),
        named(FENCE, "fence"),
        named(LOST, "lost"),
        object(UNSEEN),
    ]
}

/// Their models and textures.
pub(crate) fn files() -> Vec<File> {
    let ground = ModelPart {
        textures: texture("grass"),
        ..block([12.0, 0.1, 12.0], 6.0)
    };
    let ground = moved(ground, Vec3::NEG_Y * 0.05);
    let red = ModelPart {
        textures: texture("paint"),
        ..block(BOX_SIDES.to_array(), 1.0)
    };
    let post = block(POST_SIDES.to_array(), 1.0);
    let blue = vec![[0.1, 0.2, 0.9, 1.0]; post.positions.len()];
    let post = ModelPart {
        colours: Some(blue),
        ..post
    };
    let board = ModelPart {
        textures: texture("light"),
        unlit: true,
        ..block(BOARD_SIDES.to_array(), 1.0)
    };
    let test = AlphaTest {
        function: 4,
        threshold: 128,
    };
    // One side of a block is enough, because it is seen from behind too.
    let fence = block([8.0, 1.0, 0.0], 8.0);
    let fence = ModelPart {
        triangles: fence.triangles[8..10].to_vec(),
        textures: texture("bars"),
        double_sided: true,
        alpha: Alpha {
            blend: false,
            test: Some(test),
        },
        ..fence
    };
    vec![
        model("ground", vec![ground]),
        model("box", vec![red]),
        model("post", vec![post]),
        model("board", vec![board]),
        model("fence", vec![fence]),
        surface("grass", squares(0x0046_7a3c, 0x003a_6632)),
        surface("paint", squares(0x00c8_281e, 0x00a0_2018)),
        surface("light", squares(0x00fa_dc28, 0x00fa_dc28)),
        surface("bars", bars()),
    ]
}

/// White bars with holes between them.
fn bars() -> Vec<u8> {
    masked_file(SIZE, SIZE, 1, &Layout::ARGB8888, |_, x, _| {
        if x % 8 < 4 { 0xffe6_e6e6 } else { 0x00e6_e6e6 }
    })
}
