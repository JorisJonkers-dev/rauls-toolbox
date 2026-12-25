// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-fuzz
//! Fuzz harness for a whole LAND record: the input is a run of subrecords, each one byte that picks the signature,
//! two of length and then the payload. Arbitrary bytes never panic, the layers stay within their limit, and every
//! height and opacity that was taken is finite.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdata_land::land::LandReader;
use nvdata_land::layers::{MAX_ALPHA_LAYERS, decode_vtxt};

const SIGNATURES: [[u8; 4]; 8] = [
    *b"VHGT", *b"VNML", *b"VCLR", *b"BTXT", *b"ATXT", *b"VTXT", *b"DATA", *b"ZZZZ",
];

fuzz_target!(|data: &[u8]| {
    if let Ok(grid) = decode_vtxt(data) {
        assert!(grid.iter().all(|v| v.is_finite()));
    }
    let mut reader = LandReader::default();
    let mut rest = data;
    while let [pick, low, high, tail @ ..] = rest {
        let length = usize::from(u16::from_le_bytes([*low, *high])).min(tail.len());
        let (payload, after) = tail.split_at(length);
        let signature = SIGNATURES[usize::from(*pick) % SIGNATURES.len()];
        let _ = reader.subrecord(signature, payload);
        rest = after;
    }
    let land = reader.finish();
    assert!(land.layers.alpha.len() <= MAX_ALPHA_LAYERS);
    for layer in &land.layers.alpha {
        assert!(layer.opacity_grid().iter().all(|v| v.is_finite()));
    }
    if let Some(heights) = &land.heights {
        assert!(heights.as_slice().iter().all(|h| h.is_finite()));
    }
});
