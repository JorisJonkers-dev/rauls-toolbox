// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a made-up world, and a body that goes through it.

use std::sync::Arc;

use nvdata_land::heights::{CellHeights, decode_vhgt};
use nvdata_land::write::{Heights, encode_vhgt};
use nvdata_resolve::FormId;

use crate::cell::CellKey;
use crate::solids::Thing;

/// The worldspace of these tests.
pub const WORLD: FormId = FormId::MAX;

pub fn id(local: u32) -> FormId {
    FormId::from_parts(0, local).unwrap()
}

/// Land whose heights a function gives, by the points from the west and from the south. They are rounded to 8 units.
pub fn land(height: impl Fn(u16, u16) -> f32) -> Arc<CellHeights> {
    let point = |number: usize| u16::try_from(number).unwrap();
    let heights = Heights::from_fn(|x, y| height(point(x), point(y)));
    decode_vhgt(&encode_vhgt(&heights)).unwrap().into()
}

/// A box between two corners, along the axes of the world.
pub fn block(local: u32, low: [f32; 3], high: [f32; 3]) -> Thing {
    Thing {
        id: id(local),
        at: [0.0; 3],
        turn: [0.0, 0.0, 0.0, 1.0],
        low,
        high,
    }
}

pub fn at(grid: [i32; 2]) -> CellKey {
    let (space, grid) = (WORLD, Some(grid));
    CellKey { space, grid }
}
