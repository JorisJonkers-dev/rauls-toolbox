// SPDX-License-Identifier: GPL-3.0-only

//! A plate of grass in a worldspace without a land, with a few things of one colour each. A test of a picture begins here,
//! because nothing else is there. Its ids are 0x10 to 0x2f, 0x200 and 0x201.

use bevy::math::Vec3;
use nvsim_actors::Look;
use nvsim_testkit::id;
use nvsim_world::Space;

use super::{Place, Records, Size, Stand};
use crate::things::{FENCE, GRASS, Thing, UNSEEN, at};

/// The worldspace.
const FLAT: u32 = 0x200;

/// The red box.
pub const BOX: Thing = Thing::a_box(0x10, Vec3::new(-1.5, 0.5, 0.0));
/// The blue post.
pub const POST: Thing = Thing::post(0x11, Vec3::new(1.5, 1.0, 0.0));
/// The yellow board, which hangs in the air.
pub const BOARD: Thing = Thing::board(0x12, Vec3::new(0.0, 1.75, -1.0));

/// The place.
#[derive(Debug, Clone, Copy)]
pub struct Yard;

impl Place for Yard {
    fn space(&self) -> Space {
        Space::World(id(0, FLAT))
    }

    fn stands(&self) -> Vec<Stand> {
        vec![Stand {
            feet: Vec3::Z * 6.0,
            look: Look::level(0),
            sees: vec![BOX, POST, BOARD],
        }]
    }

    fn records(&self, _: Size) -> Records {
        let things = vec![
            BOX.record(),
            POST.record(),
            BOARD.record(),
            at(0x20, GRASS, Vec3::ZERO),
            at(0x21, FENCE, Vec3::new(0.0, 0.5, -3.0)),
            // Right in front of the first camera, and it is seen as nothing.
            at(0x22, UNSEEN, Vec3::new(0.0, 1.6, 5.0)),
        ];
        Records {
            worldspaces: vec![(FLAT, Vec::new())],
            outside: vec![(FLAT, things)],
            ..Records::default()
        }
    }

    fn files(&self, _: Size) -> Vec<(String, Vec<u8>)> {
        Vec::new()
    }
}
