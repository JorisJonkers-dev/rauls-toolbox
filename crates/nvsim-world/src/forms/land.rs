// SPDX-License-Identifier: GPL-3.0-only

//! The land of a cell.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_land::land::LandReader;
use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::ground::{Ground, Layer, Quarter};

/// What a plugin says about the land of a cell. The claims are C8 to C21 of `specs/records/cell-world-land.md`.
#[derive(Debug, Clone, PartialEq)]
pub struct LandForm {
    /// The cell in whose group the plugin has it: claim C7.
    pub cell: Option<FormId>,
    /// The surface.
    pub ground: Arc<Ground>,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<LandForm>();
}

impl Form for LandForm {
    const KIND: FormKind = FormKind::new(*b"LAND");

    /// A land without heights, or with one part that cannot be read, is left out as a whole: a ground that is wrong in one
    /// place hides the fault. That is a choice of this engine; what the game does is not known.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let mut reader = LandReader::default();
        let mut textures = BTreeMap::new();
        for part in record.subrecords() {
            reader
                .subrecord(part.sig, &part.data)
                .map_err(|error| refused(part.sig, error))?;
            // The reader gives the number that the plugin has. Which form it names, the layout and the masters say.
            if matches!(&part.sig, b"ATXT" | b"BTXT")
                && let Some(value @ Value::FormId(number)) = record.decode(part)?.field("texture")
            {
                textures.insert(number.as_u32(), record.form_id(part.sig, value)?);
            }
        }
        let land = reader.finish();
        let subrecord = *b"VHGT";
        let heights = land.heights.ok_or(FormError::Missing { subrecord })?;
        let texture = |number| textures.get(&number).copied().flatten();
        let mut quarters: [Quarter; 4] = Default::default();
        for (quarter, base) in quarters.iter_mut().zip(land.layers.base) {
            quarter.base = base.and_then(texture);
        }
        // They come in the order in which they lie on each other.
        for layer in &land.layers.alpha {
            let quarter = &mut quarters[usize::from(layer.quadrant)];
            quarter
                .layers
                .push(Layer::new(texture(layer.texture), layer));
        }
        let (normals, colours) = (land.layers.normals, land.layers.colors);
        Ok(Self {
            cell: record.cell(),
            ground: Ground::new(heights, normals, colours, quarters).into(),
        })
    }
}

/// A subrecord that the reader of the land refuses.
pub(super) fn refused(subrecord: [u8; 4], error: nvdata_land::Error) -> FormError {
    FormError::Value {
        subrecord,
        reason: format!("is wrong: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use nvdata_land::write::{
        Heights, encode_atxt, encode_btxt, encode_vclr, encode_vhgt, encode_vnml, encode_vtxt,
    };
    use nvdata_testkit::plugin_file::RecordSpec;

    use super::*;
    use crate::testing::{cell, id, small_world};

    fn land(form_id: u32) -> RecordSpec {
        RecordSpec::new(b"LAND", form_id)
    }

    /// Higher by 8 with each point to the east, and by 16 with each to the north.
    #[allow(clippy::cast_precision_loss, reason = "the numbers are small")]
    fn slope() -> Vec<u8> {
        encode_vhgt(&Heights::from_fn(|x, y| (x * 8 + y * 16) as f32))
    }

    #[test]
    fn a_land_has_its_cell_its_heights_and_what_covers_it() {
        let mut up = [[0, 0, 127]; Ground::SIDE * Ground::SIDE];
        up[1] = [127, 0, 127];
        up[2] = [0, 0, 0x81];
        let mut colours = [[255; 3]; Ground::SIDE * Ground::SIDE];
        colours[Ground::SIDE] = [10, 20, 30];
        let record = land(0x30)
            .sub(b"VNML", &encode_vnml(&up))
            .sub(b"VHGT", &slope())
            .sub(b"VCLR", &encode_vclr(&colours))
            .sub(b"BTXT", &encode_btxt(0x50, 2, 0))
            // The second layer comes first in the file.
            .sub(b"ATXT", &encode_atxt(0x51, 2, 1))
            .sub(b"VTXT", &encode_vtxt(&[(18, 0.5), (0, 7.0)]))
            .sub(b"ATXT", &encode_atxt(0x52, 2, 0))
            .sub(b"VTXT", &encode_vtxt(&[(288, 1.0)]));
        let game = small_world(vec![(cell(0x20, Some([0, 0])), vec![record])]);
        assert_eq!(game.problems, []);
        let form = game.table.get::<LandForm>(id(0, 0x30)).unwrap();
        assert_eq!(form.cell, Some(id(0, 0x20)));
        let ground = &form.ground;
        let heights = [(0, 0), (1, 0), (0, 1), (32, 32)].map(|(x, y)| ground.height(x, y));
        assert_eq!(heights, [0.0, 8.0, 16.0, 768.0]);
        assert_eq!(ground.normal(0, 0), Some([0.0, 0.0, 1.0]));
        let [x, y, z] = ground.normal(1, 0).unwrap();
        assert!((x - z).abs() < 1e-6 && (x * x + z * z - 1.0).abs() < 1e-6 && y == 0.0);
        assert_eq!(ground.normal(2, 0), None);
        assert_eq!(
            [ground.colour(0, 1), ground.colour(1, 0)],
            [[10, 20, 30], [255; 3]]
        );
        let quarter = &ground.quarters()[2];
        assert_eq!(quarter.base, Some(id(0, 0x50)));
        let order: Vec<_> = quarter.layers.iter().map(|layer| layer.texture).collect();
        assert_eq!(order, [Some(id(0, 0x52)), Some(id(0, 0x51))]);
        let second = &quarter.layers[1].opacity;
        assert_eq!([second[0], second[1], second[18]], [255, 0, 128]);
        assert_eq!(ground.quarters()[0], Quarter::default());
        assert_eq!(
            ground.textures(),
            [0x50, 0x51, 0x52].map(|local| id(0, local))
        );
    }

    #[test]
    fn a_land_that_cannot_be_read_is_named_and_the_others_are_there() {
        let cells = [
            land(0x30).sub(b"DATA", &[0; 4]),
            land(0x31).sub(b"VHGT", &[0; 10]),
            land(0x32)
                .sub(b"VHGT", &slope())
                .sub(b"BTXT", &encode_btxt(0x50, 4, 0)),
            land(0x33)
                .sub(b"VHGT", &slope())
                .sub(b"BTXT", &encode_btxt(0x0700_0050, 0, 0)),
            land(0x34).sub(b"VHGT", &slope()),
        ];
        let cells = (0..).zip(cells).map(|(x, land)| {
            let id = 0x20 + u32::try_from(x).unwrap();
            (cell(id, Some([x, 0])), vec![land])
        });
        let game = small_world(cells.collect());
        let left: Vec<_> = game.table.ids_of::<LandForm>().collect();
        assert_eq!(left, [id(0, 0x34)]);
        let told: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        let said = [
            ("000030", "it has no VHGT"),
            (
                "000031",
                "VHGT is wrong: a VHGT payload is 1096 bytes, found 10",
            ),
            (
                "000032",
                "BTXT is wrong: a LAND layer names quadrant 4, the last is 3",
            ),
            ("000033", "BTXT: "),
        ];
        assert_eq!(told.len(), said.len(), "{told:#?}");
        for (told, (local, why)) in told.iter().zip(said) {
            let start = format!("Base.esm: LAND Base.esm:{local} is left out: {why}");
            assert!(told.starts_with(&start), "{told}");
        }
    }
}
