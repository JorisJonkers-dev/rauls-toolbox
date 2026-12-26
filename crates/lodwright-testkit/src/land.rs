// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-testkit
//! Synthetic LAND subrecords. The writer moved to `nvdata-land`, with the reader that uses it; it stays reachable
//! here under its old path.

pub use nvdata_land::heights::{SCALE, SIDE, VHGT_LEN};
pub use nvdata_land::write::{
    Heights, encode_atxt, encode_btxt, encode_vclr, encode_vhgt, encode_vnml, encode_vtxt,
};

/// A wave of `long` samples and `high` steps of height, made of straight lines.
fn wave(at: i32, long: i32, high: i32) -> i32 {
    ((at.rem_euclid(long) * 2 - long).abs() * high) / long
}

/// The cell (`x`, `y`) of an endless made-up land: hills up to 880 units high, and in every fourth cell a pit of 3,200
/// units, half a cell wide, whose floor nobody sees who stands farther away than its rim.
#[must_use]
pub fn hills_with_pits(x: i32, y: i32) -> Heights {
    let at = |cell: i32, sample: usize| cell * 32 + i32::try_from(sample).unwrap_or(0);
    let steps = |x: i32, y: i32| {
        let ground = 400 + wave(x, 190, 60) + wave(y + x / 3, 130, 45) + wave(x - y, 37, 5);
        let from_middle = |v: i32| ((v - 32).rem_euclid(64) - 16).abs();
        let aside = from_middle(x).max(from_middle(y));
        ground - (400 - (aside - 7).max(0) * 80).max(0)
    };
    Heights::from_fn(|sx, sy| {
        let steps = steps(at(x, sx), at(y, sy));
        f32::from(i16::try_from(steps).unwrap_or(0)) * SCALE
    })
}
