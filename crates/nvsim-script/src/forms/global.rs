// SPDX-License-Identifier: GPL-3.0-only

//! A global: a number that every script can read and set.

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::vm::rules;

const NUMBER: [u8; 4] = *b"FLTV";
const TYPE: [u8; 4] = *b"FNAM";

/// The bit of the flags in the header of the record that marks a constant: `[documented]` by the definitions of xEdit,
/// in the layout of `GLOB` in `nvdata-records`.
const CONSTANT: u32 = 1 << 6;

/// The letter of the type float, `[documented]` in the same layout. The others are short and long.
const FLOAT: i64 = b'f' as i64;

/// What a plugin says about a global.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalForm {
    /// The number that it starts with. A save has the present one: `[documented]`, claim C17 of
    /// `specs/script/language-variables-and-values.md`.
    pub starts_at: f32,
    /// Whether it holds whole numbers only: the types short and long.
    pub is_whole: bool,
    /// Whether it goes back to its first number at every load: `[documented]`, claim C18 of the same file.
    pub is_constant: bool,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<GlobalForm>();
}

impl Form for GlobalForm {
    const KIND: FormKind = FormKind::new(*b"GLOB");

    /// A global without a number starts at 0, and one without a type is a float. Both are choices of this engine; what
    /// the game does with such a record is not known.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let number = match record.value(NUMBER)? {
            Some(Value::Float32(number)) => number,
            _ => 0.0,
        };
        let is_whole = match record.value(TYPE)? {
            Some(Value::Enum { raw, .. }) => raw != FLOAT,
            _ => false,
        };
        let starts_at = rules::stored_in_global(is_whole, number.into());
        Ok(Self {
            starts_at: starts_at.map_err(|why| FormError::Value {
                subrecord: NUMBER,
                reason: why.to_string(),
            })?,
            is_whole,
            is_constant: record.flags() & CONSTANT != 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Game;
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::id;
    use nvsim_testkit::script::{a_global, constant};

    #[test]
    fn a_global_has_a_number_a_type_and_perhaps_no_change() {
        let records = [
            a_global(0x30, b'f', 0.5),
            a_global(0x31, b's', 3.0),
            constant(a_global(0x32, b'l', 9.0)),
            RecordSpec::new(b"GLOB", 0x33),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let stores = game.stores();
        let found = [0x30, 0x31, 0x32, 0x33].map(|local| {
            let form = stores.forms().get::<GlobalForm>(id(0, local)).unwrap();
            (form.starts_at.to_string(), form.is_whole, form.is_constant)
        });
        let expected = [
            ("0.5", false, false),
            ("3", true, false),
            ("9", true, true),
            ("0", false, false),
        ];
        let expected =
            expected.map(|(number, whole, constant)| (number.to_owned(), whole, constant));
        assert_eq!(found, expected);
    }
}
