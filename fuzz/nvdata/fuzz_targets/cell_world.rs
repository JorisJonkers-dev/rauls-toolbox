// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the fields of CELL and WRLD that place the ground: the input is a run of subrecords, each one byte
//! that picks the signature, one of length and then the payload. Arbitrary bytes never panic, a refused field changes
//! nothing, and every height and corner that was taken is finite.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdata_land::cell::CellFields;
use nvdata_land::world::WorldFields;

const CELL: [[u8; 4]; 4] = [*b"DATA", *b"XCLC", *b"XCLW", *b"ZZZZ"];
const WORLD: [[u8; 4]; 6] = [*b"WNAM", *b"PNAM", *b"DNAM", *b"NAM0", *b"NAM9", *b"ZZZZ"];

fuzz_target!(|data: &[u8]| {
    let mut cell = CellFields::default();
    let mut world = WorldFields::default();
    let mut rest = data;
    while let [pick, length, tail @ ..] = rest {
        let (payload, after) = tail.split_at(usize::from(*length).min(tail.len()));
        let pick = usize::from(*pick);
        let before = (cell, world);
        if cell.subrecord(CELL[pick % CELL.len()], payload).is_err() {
            assert_eq!(cell, before.0);
        }
        if world.subrecord(WORLD[pick % WORLD.len()], payload).is_err() {
            assert_eq!(world, before.1);
        }
        rest = after;
    }
    assert!(cell.water_height.is_none_or(f32::is_finite));
    let heights = [world.default_land_height, world.default_water_height];
    assert!(heights.into_iter().flatten().all(f32::is_finite));
    let corners = [world.min_corner, world.max_corner];
    assert!(corners.into_iter().flatten().flatten().all(f32::is_finite));
});
