// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-land
//! A whole `LAND` record, collected from its subrecords in the order of the file.
//!
//! The order counts: a `VTXT` belongs to the `ATXT` before it (`[documented]`, claim C17 of
//! `specs/records/cell-world-land.md`).

use crate::Error;
use crate::heights::{CellHeights, decode_vhgt};
use crate::layers::{CellLayers, LayerReader};

/// What one `LAND` record says about the ground of its cell.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Land {
    /// The heights, when the record has a `VHGT`.
    pub heights: Option<CellHeights>,
    /// Normals, colours and texture layers; empty when they were not asked for.
    pub layers: CellLayers,
}

/// Collects the subrecords of one `LAND` record.
#[derive(Debug, Default)]
pub struct LandReader {
    heights: Option<CellHeights>,
    layers: LayerReader,
    heights_only: bool,
}

impl LandReader {
    /// A reader of the heights alone: it does not look at the other subrecords, so it neither keeps nor refuses them.
    #[must_use]
    pub fn heights_only() -> Self {
        Self {
            heights_only: true,
            ..Self::default()
        }
    }

    /// Take one subrecord. Signatures that say nothing about the ground are passed over.
    ///
    /// # Errors
    /// What is wrong with the subrecord.
    pub fn subrecord(&mut self, signature: [u8; 4], payload: &[u8]) -> Result<(), Error> {
        if &signature == b"VHGT" {
            self.heights = Some(decode_vhgt(payload)?);
        } else if !self.heights_only {
            self.layers.subrecord(signature, payload)?;
        }
        Ok(())
    }

    /// The record.
    #[must_use]
    pub fn finish(self) -> Land {
        Land {
            heights: self.heights,
            layers: self.layers.finish(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Land, LandReader};
    use crate::Error;
    use crate::heights::CellHeights;
    use crate::write::{Heights, encode_atxt, encode_btxt, encode_vhgt, encode_vtxt};

    fn subrecords() -> Vec<([u8; 4], Vec<u8>)> {
        vec![
            (*b"DATA", vec![1, 0, 0, 0]),
            (*b"VHGT", encode_vhgt(&Heights::flat(16.0))),
            (*b"BTXT", encode_btxt(0x11, 0, 0)),
            (*b"ATXT", encode_atxt(0x22, 3, 0)),
            (*b"VTXT", encode_vtxt(&[(288, 1.0)])),
        ]
    }

    fn read(mut reader: LandReader) -> Land {
        for (signature, payload) in subrecords() {
            reader.subrecord(signature, &payload).unwrap();
        }
        reader.finish()
    }

    #[test]
    fn a_record_is_collected_from_its_subrecords() {
        let land = read(LandReader::default());
        assert_eq!(land.heights, Some(CellHeights::flat(16.0)));
        assert_eq!(land.layers.base, [Some(0x11), None, None, None]);
        assert_eq!(land.layers.alpha.len(), 1);
        assert_eq!(land.layers.alpha[0].vertex_opacity(32, 32), Some(1.0));
    }

    #[test]
    fn a_reader_of_heights_alone_leaves_the_layers_unread() {
        let land = read(LandReader::heights_only());
        assert_eq!(land.heights, Some(CellHeights::flat(16.0)));
        assert_eq!(land.layers, crate::layers::CellLayers::default());
        let mut reader = LandReader::heights_only();
        assert_eq!(reader.subrecord(*b"VNML", &[0; 5]), Ok(()));
        assert_eq!(
            LandReader::default().subrecord(*b"VNML", &[0; 5]),
            Err(Error::SubrecordLength {
                what: "VNML",
                found: 5
            })
        );
    }

    #[test]
    fn a_record_without_subrecords_has_no_ground() {
        assert_eq!(LandReader::default().finish(), Land::default());
    }
}
