// SPDX-License-Identifier: GPL-3.0-only

//! What the record of a placed thing says of being seen from afar.

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormRecord};

/// Bits of the header of a record: `[documented]` by the definitions of xEdit (row `fnv-object-records` of
/// `notices/lodwright-rs/provenance/sources.toml`).
const SEEN_FROM_AFAR: u32 = 0x8000;
const HIGH_PRIORITY: u32 = 0x0001_0000;

/// The object for which it stands.
const BASE: [u8; 4] = *b"NAME";
const POSITION: [u8; 4] = *b"DATA";
/// Three numbers, `[documented]` as data for the distance (fopdoc and xEdit, REFR). No page says what they mean.
const DISTANCES: [u8; 4] = *b"XLOD";
/// Bits for the look, `[documented]` by the layout of `REFR` in `nvdata-records`.
const LOOK: [u8; 4] = *b"XSRF";
const STAND_IN: u64 = 0x02;

/// What a plugin says of a placed thing for the far view.
///
/// The engine draws what the files of the far land have, and nothing here changes that. Whoever makes such files, or asks
/// why a thing is not in them, reads these. The object for which a thing stands can have the first two marks as well, and
/// then they count for it too (`docs/components/lodwright/spec/object-lod.md`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FarMarksForm {
    /// It is seen from afar.
    pub seen_from_afar: bool,
    /// It is seen from very far, so it is in the blocks of those things too.
    pub high_priority: bool,
    /// It is a stand-in for something that is not there when one is near. When which of the two is shown is not known.
    pub stand_in: bool,
    /// The three numbers for the distance as they are. Nothing uses them, because no page says what they mean. The place
    /// for them is not in the form itself, for there are some hundred thousand forms and few have the numbers.
    pub distances: Option<Box<[f32; 3]>>,
}

impl Form for FarMarksForm {
    const KIND: FormKind = FormKind::new(*b"REFR");

    /// A record that places nothing has no marks either. The form of the placed thing in `nvsim-world` leaves it out for the
    /// same reasons in the same words, so the start of a game names it once, and as left out as a whole.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let object = record.need(BASE)?;
        if record.form_id(BASE, &object)?.is_none() {
            return Err(FormError::Value {
                subrecord: BASE,
                reason: "names no object".to_owned(),
            });
        }
        record.need(POSITION)?;
        let look = match record.value(LOOK)? {
            Some(Value::Flags { value, .. }) => value,
            _ => 0,
        };
        Ok(Self {
            seen_from_afar: record.flags() & SEEN_FROM_AFAR != 0,
            high_priority: record.flags() & HIGH_PRIORITY != 0,
            stand_in: look & STAND_IN != 0,
            distances: distances(record)?,
        })
    }
}

fn distances(record: &FormRecord<'_>) -> Result<Option<Box<[f32; 3]>>, FormError> {
    let Some(value) = record.value(DISTANCES)? else {
        return Ok(None);
    };
    let three = || {
        let Value::Array(numbers) = value else {
            return None;
        };
        let numbers = numbers.iter().map(|number| match number {
            Value::Float32(number) => Some(*number),
            _ => None,
        });
        let numbers: Vec<f32> = numbers.collect::<Option<_>>()?;
        Box::try_from(numbers).ok()
    };
    three().map(Some).ok_or_else(|| FormError::Value {
        subrecord: DISTANCES,
        reason: "has no three numbers in its layout".to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::{id, placed};

    use super::*;
    use crate::testing::Game;

    #[test]
    fn a_placed_thing_says_how_it_is_seen_from_afar() {
        let thing = |form_id, flags| {
            let record = placed(form_id, 9, [0.0; 3]);
            RecordSpec { flags, ..record }
        };
        let numbers = [100.0_f32, -2.0, 0.5].map(f32::to_le_bytes).concat();
        let game = Game::new(&[
            thing(1, 0),
            thing(2, 0x8000),
            thing(3, 0x0001_8800).sub(b"XSRF", &[2, 0, 0, 0]),
            thing(4, 0)
                .sub(b"XSRF", &[4, 0, 0, 0])
                .sub(b"XLOD", &numbers),
            thing(5, 0).sub(b"XLOD", &numbers[..8]),
            RecordSpec::new(b"REFR", 6),
            // One names no object, one an object of a plugin that is not there, and one has no place.
            placed(7, 0, [0.0; 3]),
            placed(8, 0x0500_0009, [0.0; 3]),
            RecordSpec::new(b"REFR", 0xA).sub(b"NAME", &9_u32.to_le_bytes()),
        ]);
        let marks = |local| game.table.get::<FarMarksForm>(id(0, local)).cloned();
        let none = FarMarksForm::default();
        let afar = FarMarksForm {
            seen_from_afar: true,
            ..none.clone()
        };
        let stand_in = FarMarksForm {
            high_priority: true,
            stand_in: true,
            ..afar.clone()
        };
        let far = FarMarksForm {
            distances: Some(Box::new([100.0, -2.0, 0.5])),
            ..none.clone()
        };
        assert_eq!(
            [1, 2, 3, 4].map(marks),
            [none, afar, stand_in, far].map(Some)
        );
        // Damaged numbers cost the marks, and so does a record that places nothing. Both are named.
        assert_eq!([5, 6, 7, 8, 0xA].map(marks), [const { None }; 5]);
        assert_eq!(game.problems.len(), 5);
    }

    #[test]
    fn a_form_is_small_because_every_placed_thing_has_one() {
        assert_eq!(size_of::<FarMarksForm>(), 16);
    }
}
