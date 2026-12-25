// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-land
//! The fields of a `WRLD` record that the ground needs: the parent, what the world takes from it, the default heights
//! and the corners.
//!
//! Claims C22 to C25 of `specs/records/cell-world-land.md`. What a child takes from its parent is the business of the
//! caller: this module only says what the record states.

use crate::Error;

/// The `PNAM` bit "use land data" (`[documented]`, claim C23).
// source: wrld-parent
pub const TAKES_LAND_DATA: u16 = 0x01;

/// The fields of one `WRLD` record; the `FormID` of the parent as the plugin stores it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WorldFields {
    /// `WNAM`: the parent worldspace.
    pub parent: Option<u32>,
    /// `PNAM`: which data the world takes from its parent.
    pub parent_flags: Option<u16>,
    /// `DNAM`: the default height of the land.
    pub default_land_height: Option<f32>,
    /// `DNAM`: the default height of the water.
    pub default_water_height: Option<f32>,
    /// `NAM0`: x and y of the lower corner.
    pub min_corner: Option<[f32; 2]>,
    /// `NAM9`: x and y of the upper corner.
    pub max_corner: Option<[f32; 2]>,
}

/// The first `N` bytes of the payload of `what`.
fn first<'a, const N: usize>(what: &'static str, payload: &'a [u8]) -> Result<&'a [u8; N], Error> {
    payload.first_chunk::<N>().ok_or(Error::SubrecordLength {
        what,
        found: payload.len(),
    })
}

/// Two floats, each `None` when it is no finite number.
fn pair(what: &'static str, payload: &[u8]) -> Result<[Option<f32>; 2], Error> {
    let both = first::<8>(what, payload)?;
    let (low, high) = (
        first::<4>(what, both.as_slice())?,
        first::<4>(what, &both[4..])?,
    );
    Ok([*low, *high].map(|bytes| Some(f32::from_le_bytes(bytes)).filter(|v| v.is_finite())))
}

/// Decode a `WNAM` payload; the null `FormID` is no parent.
///
/// # Errors
/// [`Error::SubrecordLength`] when the payload is shorter than 4 bytes.
pub fn decode_wnam(payload: &[u8]) -> Result<Option<u32>, Error> {
    // source: wrld-parent
    Ok(Some(u32::from_le_bytes(*first("WNAM", payload)?)).filter(|id| *id != 0))
}

/// Decode a `PNAM` payload.
///
/// # Errors
/// [`Error::SubrecordLength`] when the payload is shorter than 2 bytes.
pub fn decode_pnam(payload: &[u8]) -> Result<u16, Error> {
    // source: wrld-parent
    Ok(u16::from_le_bytes(*first("PNAM", payload)?))
}

/// Decode a `DNAM` payload: the default land height, then the default water height. A value that is no finite number
/// is `None`.
///
/// # Errors
/// [`Error::SubrecordLength`] when the payload is shorter than 8 bytes.
pub fn decode_dnam(payload: &[u8]) -> Result<[Option<f32>; 2], Error> {
    // source: wrld-land-data
    pair("DNAM", payload)
}

/// Decode a `NAM0` or `NAM9` payload (`what` names it): a corner, x then y. `None` unless both are finite numbers.
///
/// # Errors
/// [`Error::SubrecordLength`] when the payload is shorter than 8 bytes.
pub fn decode_corner(payload: &[u8], what: &'static str) -> Result<Option<[f32; 2]>, Error> {
    // source: wrld-bounds
    let [x, y] = pair(what, payload)?;
    Ok(x.zip(y).map(|(x, y)| [x, y]))
}

impl WorldFields {
    /// Take one subrecord. Signatures that place nothing are passed over.
    ///
    /// # Errors
    /// [`Error::SubrecordLength`] for a field that is too short; the fields stay as they were.
    pub fn subrecord(&mut self, signature: [u8; 4], payload: &[u8]) -> Result<(), Error> {
        match &signature {
            b"WNAM" => self.parent = decode_wnam(payload)?,
            b"PNAM" => self.parent_flags = Some(decode_pnam(payload)?),
            b"DNAM" => {
                [self.default_land_height, self.default_water_height] = decode_dnam(payload)?;
            }
            b"NAM0" => self.min_corner = decode_corner(payload, "NAM0")?,
            b"NAM9" => self.max_corner = decode_corner(payload, "NAM9")?,
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{TAKES_LAND_DATA, WorldFields, decode_corner, decode_dnam, decode_wnam};
    use crate::Error;
    use crate::write::{encode_corner, encode_dnam, encode_pnam, encode_wnam};

    #[test]
    fn a_worldspace_is_collected_from_its_subrecords() {
        let mut world = WorldFields::default();
        for (signature, payload) in [
            (*b"EDID", b"Made up\0".to_vec()),
            (*b"WNAM", encode_wnam(0x0100_0042)),
            (*b"PNAM", encode_pnam(TAKES_LAND_DATA)),
            (*b"DNAM", encode_dnam(-64.0, 8.0)),
            (*b"NAM0", encode_corner([-4096.0, -8192.0])),
            (*b"NAM9", encode_corner([4096.0, 8192.0])),
        ] {
            world.subrecord(signature, &payload).unwrap();
        }
        assert_eq!(
            world,
            WorldFields {
                parent: Some(0x0100_0042),
                parent_flags: Some(1),
                default_land_height: Some(-64.0),
                default_water_height: Some(8.0),
                min_corner: Some([-4096.0, -8192.0]),
                max_corner: Some([4096.0, 8192.0]),
            }
        );
    }

    #[test]
    fn a_null_parent_and_values_that_are_no_numbers_are_left_out() {
        assert_eq!(decode_wnam(&encode_wnam(0)), Ok(None));
        assert_eq!(
            decode_dnam(&encode_dnam(f32::INFINITY, 2.0)),
            Ok([None, Some(2.0)])
        );
        assert_eq!(
            decode_corner(&encode_corner([1.0, f32::NAN]), "NAM0"),
            Ok(None)
        );
    }

    #[test]
    fn a_short_field_is_refused_by_name_and_changes_nothing() {
        let mut world = WorldFields::default();
        for (signature, what, len) in [
            (*b"WNAM", "WNAM", 3),
            (*b"PNAM", "PNAM", 1),
            (*b"DNAM", "DNAM", 7),
            (*b"NAM0", "NAM0", 4),
            (*b"NAM9", "NAM9", 0),
        ] {
            assert_eq!(
                world.subrecord(signature, &vec![1; len]),
                Err(Error::SubrecordLength { what, found: len })
            );
        }
        assert_eq!(world, WorldFields::default());
    }
}
