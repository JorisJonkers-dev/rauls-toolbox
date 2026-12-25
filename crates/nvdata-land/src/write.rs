// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-land
//! The writer of the subrecords this crate reads, for tests: with the feature `writer` for those of other crates.
//!
//! It builds made-up records from values. Nothing it writes comes from a file.

use crate::cell::CellFlags;
use crate::heights::{SCALE, SIDE, VHGT_LEN};

/// A cell's heights in world units, row-major, `SIDE` x `SIDE`.
#[derive(Debug, Clone, PartialEq)]
pub struct Heights(pub Vec<f32>);

impl Heights {
    /// A flat grid at `height`.
    #[must_use]
    pub fn flat(height: f32) -> Self {
        Self(vec![height; SIDE * SIDE])
    }

    /// A grid whose height at (`x`, `y`) is `f(x, y)`.
    #[must_use]
    pub fn from_fn(f: impl Fn(usize, usize) -> f32) -> Self {
        Self((0..SIDE * SIDE).map(|i| f(i % SIDE, i / SIDE)).collect())
    }
}

// source: land-vhgt-layout, land-vhgt-integration
/// Encode heights as VHGT bytes. Heights are quantised to multiples of [`SCALE`]; each delta between
/// neighbouring quantised heights must fit a signed byte, otherwise it is clamped (a synthetic fixture should not
/// ask for more).
#[must_use]
pub fn encode_vhgt(heights: &Heights) -> Vec<u8> {
    let steps: Vec<i32> = heights.0.iter().map(|h| quantise(*h)).collect();
    let offset = f32::from(i16::try_from(steps[0]).unwrap_or(i16::MAX));
    let mut out = Vec::with_capacity(VHGT_LEN);
    out.extend_from_slice(&offset.to_le_bytes());
    let base = steps[0];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let here = steps[y * SIDE + x];
            let previous = match (x, y) {
                (0, 0) => base,
                (0, _) => steps[(y - 1) * SIDE],
                _ => steps[y * SIDE + x - 1],
            };
            let delta = i8::try_from((here - previous).clamp(-128, 127)).unwrap_or(0);
            out.push(delta.to_le_bytes()[0]);
        }
    }
    out.extend_from_slice(&[0, 0, 0]);
    out
}

// source: land-vnml-layout
/// A VNML payload: three bytes per vertex of the 33 x 33 grid (`vertices` must hold 1089 triples).
///
/// # Panics
/// If `vertices` is not 1089 long.
#[must_use]
pub fn encode_vnml(vertices: &[[u8; 3]]) -> Vec<u8> {
    assert_eq!(vertices.len(), SIDE * SIDE, "a cell has 33 x 33 vertices");
    vertices.iter().flatten().copied().collect()
}

// source: land-vclr-layout
/// A VCLR payload: red, green, blue per vertex of the 33 x 33 grid.
///
/// # Panics
/// If `vertices` is not 1089 long.
#[must_use]
pub fn encode_vclr(vertices: &[[u8; 3]]) -> Vec<u8> {
    assert_eq!(vertices.len(), SIDE * SIDE, "a cell has 33 x 33 vertices");
    vertices.iter().flatten().copied().collect()
}

// source: land-layer-header
fn layer_header(texture: u32, quadrant: u8, layer: i16) -> Vec<u8> {
    let mut bytes = texture.to_le_bytes().to_vec();
    bytes.push(quadrant);
    bytes.push(0);
    bytes.extend_from_slice(&layer.to_le_bytes());
    bytes
}

/// A BTXT payload: LTEX `FormID`, quadrant, layer.
#[must_use]
pub fn encode_btxt(texture: u32, quadrant: u8, layer: i16) -> Vec<u8> {
    layer_header(texture, quadrant, layer)
}

/// An ATXT payload: LTEX `FormID`, quadrant, layer.
#[must_use]
pub fn encode_atxt(texture: u32, quadrant: u8, layer: i16) -> Vec<u8> {
    layer_header(texture, quadrant, layer)
}

// source: land-vtxt-layout
/// A VTXT payload from (position, opacity) points.
#[must_use]
pub fn encode_vtxt(points: &[(u16, f32)]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (position, opacity) in points {
        bytes.extend_from_slice(&position.to_le_bytes());
        bytes.extend_from_slice(&[0, 0]);
        bytes.extend_from_slice(&opacity.to_le_bytes());
    }
    bytes
}

/// An `XCLC` payload of 12 bytes: the grid numbers and the hide bits of the quarters.
#[must_use]
pub fn encode_xclc(x: i32, y: i32, hidden_quadrants: u8) -> Vec<u8> {
    [
        x.to_le_bytes(),
        y.to_le_bytes(),
        u32::from(hidden_quadrants).to_le_bytes(),
    ]
    .concat()
}

/// The `DATA` payload of a `CELL`.
#[must_use]
pub fn encode_cell_flags(flags: CellFlags) -> Vec<u8> {
    vec![flags.0]
}

/// An `XCLW` payload.
#[must_use]
pub fn encode_xclw(height: f32) -> Vec<u8> {
    height.to_le_bytes().to_vec()
}

// source: wrld-parent
/// A `WNAM` payload: the parent's `FormID`.
#[must_use]
pub fn encode_wnam(parent: u32) -> Vec<u8> {
    parent.to_le_bytes().to_vec()
}

/// A `PNAM` payload: what the world takes from its parent.
#[must_use]
pub fn encode_pnam(flags: u16) -> Vec<u8> {
    flags.to_le_bytes().to_vec()
}

// source: wrld-land-data
/// A `DNAM` payload: the default land and water height.
#[must_use]
pub fn encode_dnam(land: f32, water: f32) -> Vec<u8> {
    [land.to_le_bytes(), water.to_le_bytes()].concat()
}

// source: wrld-bounds
/// A `NAM0` or `NAM9` payload: one corner.
#[must_use]
pub fn encode_corner(corner: [f32; 2]) -> Vec<u8> {
    [corner[0].to_le_bytes(), corner[1].to_le_bytes()].concat()
}

#[allow(clippy::cast_possible_truncation)]
fn quantise(height: f32) -> i32 {
    (height / SCALE).round() as i32
}

#[cfg(test)]
mod tests {
    use super::{Heights, SCALE, SIDE, VHGT_LEN, encode_vhgt};
    use crate::heights::decode_vhgt;

    fn step(n: usize) -> f32 {
        f32::from(u16::try_from(n).unwrap())
    }

    fn decoded(heights: &Heights) -> Vec<f32> {
        decode_vhgt(&encode_vhgt(heights))
            .unwrap()
            .as_slice()
            .to_vec()
    }

    #[test]
    fn flat_terrain_round_trips() {
        let h = Heights::flat(64.0);
        assert_eq!(encode_vhgt(&h).len(), VHGT_LEN);
        assert_eq!(decoded(&h), h.0);
    }

    #[test]
    fn a_slope_round_trips_within_quantisation() {
        let h = Heights::from_fn(|x, y| 100.0 + 8.0 * step(x) + 16.0 * step(y));
        for (a, b) in h.0.iter().zip(decoded(&h)) {
            assert!((a - b).abs() <= SCALE / 2.0, "{a} vs {b}");
        }
    }

    #[test]
    fn negative_heights_round_trip() {
        let h = Heights::from_fn(|x, _| -200.0 + 8.0 * step(x));
        for (a, b) in h.0.iter().zip(decoded(&h)) {
            assert!((a - b).abs() <= SCALE / 2.0);
        }
    }

    #[test]
    fn the_first_column_integrates_downwards() {
        let h = Heights::from_fn(|_, y| 8.0 * step(y));
        let bytes = encode_vhgt(&h);
        // first delta of every row after the first is +1 step
        assert_eq!(bytes[4 + SIDE], 1);
        assert_eq!(bytes[4 + 2 * SIDE], 1);
    }
}
