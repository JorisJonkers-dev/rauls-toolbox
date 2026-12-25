// SPDX-License-Identifier: GPL-3.0-only

//! The settings of the game that the values of a person follow from.

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::values::setting;

const NAME: [u8; 4] = *b"EDID";
const NUMBER: [u8; 4] = *b"DATA";

/// One of the settings that this crate needs, or nothing for a record (`GMST`) of any other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Setting(pub(crate) Option<(&'static str, f32)>);

impl Form for Setting {
    const KIND: FormKind = FormKind::new(*b"GMST");

    /// That the number is an `f32`, which the f at the start of these names stands for, and that capitals and small
    /// letters of a name count alike is a `[hypothesis]`. The request `actor-value-derived-formulas` reads the settings
    /// once in the game, and that beside their records would decide it.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let Some(Value::Text(name)) = record.value(NAME)? else {
            return Ok(Self(None));
        };
        let Some(name) = setting(&name) else {
            return Ok(Self(None));
        };
        let number = match record.need(NUMBER)? {
            Value::Bytes(bytes) => <[u8; 4]>::try_from(&*bytes).map(f32::from_le_bytes).ok(),
            _ => None,
        };
        let number = number.filter(|number| number.is_finite());
        let number = number.ok_or_else(|| FormError::Value {
            subrecord: NUMBER,
            reason: format!("is no number for the setting {name}"),
        })?;
        Ok(Self(Some((name, number + 0.0))))
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Setting>();
}
