// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-land
//! The fields of a `CELL` record that place its ground: its flags, its place on the grid and its water height.
//!
//! Claims C1, C2 and C4 to C6 of `specs/records/cell-world-land.md`.

use crate::Error;

/// World units along one side of a cell (`[documented]`, claim C2).
// source: cell-size-units
pub const CELL_UNITS: f32 = 4096.0;

/// An `XCLW` of this value stands for "no height of its own" (`[hypothesis]`, claim C6).
// source: game-lod-water-height
pub const NO_OWN_WATER_HEIGHT: f32 = f32::MAX;

/// The flag byte of a `CELL` record (`[documented]`, claim C4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CellFlags(pub u8);

impl CellFlags {
    /// The cell is an interior.
    #[must_use]
    pub fn is_interior(self) -> bool {
        self.0 & 0x01 != 0
    }

    /// The cell has water.
    // source: cell-water
    #[must_use]
    pub fn has_water(self) -> bool {
        self.0 & 0x02 != 0
    }

    /// An interior that behaves like an exterior.
    #[must_use]
    pub fn behaves_like_exterior(self) -> bool {
        self.0 & 0x80 != 0
    }
}

/// Where an exterior cell lies (`[documented]`, claim C1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellGrid {
    /// The number of the cell along X.
    pub x: i32,
    /// The number of the cell along Y.
    pub y: i32,
    /// One bit for each quarter whose land is hidden, in the lowest four. Which bit is which quarter is open
    /// (`[hypothesis]`, request `land-hidden-quadrants`).
    pub hidden_quadrants: u8,
}

fn length(what: &'static str, payload: &[u8]) -> Error {
    Error::SubrecordLength {
        what,
        found: payload.len(),
    }
}

/// Decode an `XCLC` payload. The flags after the grid numbers may be missing.
///
/// # Errors
/// [`Error::SubrecordLength`] when the payload is shorter than 8 bytes.
pub fn decode_xclc(payload: &[u8]) -> Result<CellGrid, Error> {
    // source: cell-xclc-grid
    let ([x, y], rest) = payload
        .split_first_chunk::<4>()
        .and_then(|(x, rest)| {
            let (y, rest) = rest.split_first_chunk::<4>()?;
            Some(([i32::from_le_bytes(*x), i32::from_le_bytes(*y)], rest))
        })
        .ok_or_else(|| length("XCLC", payload))?;
    Ok(CellGrid {
        x,
        y,
        hidden_quadrants: rest.first().copied().unwrap_or(0) & 0x0F,
    })
}

/// Decode the `DATA` payload of a `CELL`.
///
/// # Errors
/// [`Error::SubrecordLength`] when the payload is empty.
pub fn decode_cell_flags(payload: &[u8]) -> Result<CellFlags, Error> {
    payload
        .first()
        .map(|flags| CellFlags(*flags))
        .ok_or_else(|| length("DATA", payload))
}

/// Decode an `XCLW` payload. A value that is no finite number is no height.
///
/// # Errors
/// [`Error::SubrecordLength`] when the payload is shorter than 4 bytes.
pub fn decode_xclw(payload: &[u8]) -> Result<Option<f32>, Error> {
    // source: cell-water
    let bytes = payload
        .first_chunk::<4>()
        .ok_or_else(|| length("XCLW", payload))?;
    Ok(Some(f32::from_le_bytes(*bytes)).filter(|height| height.is_finite()))
}

/// The water height a cell states for itself: `None` without one, and for [`NO_OWN_WATER_HEIGHT`].
#[must_use]
pub fn own_water_height(height: Option<f32>) -> Option<f32> {
    // source: game-lod-water-height
    height.filter(|h| *h < NO_OWN_WATER_HEIGHT)
}

/// The fields of one `CELL` record, collected from its subrecords.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CellFields {
    /// `DATA`; no bit set without one.
    pub flags: CellFlags,
    /// `XCLC`; `None` for an interior.
    pub grid: Option<CellGrid>,
    /// `XCLW` as stored; [`own_water_height`] says whether it is a height.
    pub water_height: Option<f32>,
}

impl CellFields {
    /// Take one subrecord. Signatures that place nothing are passed over.
    ///
    /// # Errors
    /// [`Error::SubrecordLength`] for a field that is too short; the fields stay as they were.
    pub fn subrecord(&mut self, signature: [u8; 4], payload: &[u8]) -> Result<(), Error> {
        match &signature {
            b"DATA" => self.flags = decode_cell_flags(payload)?,
            b"XCLC" => self.grid = Some(decode_xclc(payload)?),
            b"XCLW" => self.water_height = decode_xclw(payload)?,
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CellFields, CellFlags, CellGrid, NO_OWN_WATER_HEIGHT, decode_cell_flags, decode_xclc,
        decode_xclw, own_water_height,
    };
    use crate::Error;
    use crate::write::{encode_cell_flags, encode_xclc, encode_xclw};

    fn short(what: &'static str, found: usize) -> Error {
        Error::SubrecordLength { what, found }
    }

    #[test]
    fn a_grid_place_round_trips_with_negative_numbers_and_hidden_quarters() {
        let grid = CellGrid {
            x: -40,
            y: 7,
            hidden_quadrants: 0b1010,
        };
        assert_eq!(decode_xclc(&encode_xclc(-40, 7, 0b1010)), Ok(grid));
    }

    #[test]
    fn a_grid_place_without_flags_hides_nothing_and_unknown_bits_are_left_out() {
        let bytes = encode_xclc(1, 2, 0xF0);
        assert_eq!(decode_xclc(&bytes).unwrap().hidden_quadrants, 0);
        assert_eq!(decode_xclc(&bytes[..8]).unwrap().hidden_quadrants, 0);
        assert_eq!(decode_xclc(&bytes[..7]), Err(short("XCLC", 7)));
    }

    #[test]
    fn the_flags_name_interior_water_and_behaviour() {
        let flags = decode_cell_flags(&encode_cell_flags(CellFlags(0x83))).unwrap();
        assert!(flags.is_interior() && flags.has_water() && flags.behaves_like_exterior());
        let none = CellFlags(0x7C);
        assert!(!none.is_interior() && !none.has_water() && !none.behaves_like_exterior());
        assert_eq!(decode_cell_flags(&[]), Err(short("DATA", 0)));
    }

    #[test]
    fn a_water_height_is_a_finite_number_and_the_largest_float_is_none_of_its_own() {
        assert_eq!(decode_xclw(&encode_xclw(-12.5)), Ok(Some(-12.5)));
        assert_eq!(decode_xclw(&encode_xclw(f32::NAN)), Ok(None));
        assert_eq!(decode_xclw(&[0; 3]), Err(short("XCLW", 3)));
        assert_eq!(own_water_height(Some(3.0)), Some(3.0));
        assert_eq!(own_water_height(Some(NO_OWN_WATER_HEIGHT)), None);
        assert_eq!(own_water_height(None), None);
    }

    #[test]
    fn a_cell_is_collected_and_a_short_field_changes_nothing() {
        let mut cell = CellFields::default();
        cell.subrecord(*b"DATA", &encode_cell_flags(CellFlags(0x02)))
            .unwrap();
        cell.subrecord(*b"XCLW", &encode_xclw(5.0)).unwrap();
        cell.subrecord(*b"XCLC", &encode_xclc(3, -3, 0)).unwrap();
        cell.subrecord(*b"EDID", b"Made up\0").unwrap();
        let whole = cell;
        for signature in [*b"DATA", *b"XCLW", *b"XCLC"] {
            assert!(cell.subrecord(signature, &[]).is_err());
        }
        assert_eq!(cell, whole);
        assert_eq!(cell.grid.map(|g| (g.x, g.y)), Some((3, -3)));
        assert_eq!(cell.water_height, Some(5.0));
        assert!(cell.flags.has_water());
    }
}
