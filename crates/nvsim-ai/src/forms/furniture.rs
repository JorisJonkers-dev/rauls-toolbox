// SPDX-License-Identifier: GPL-3.0-only

//! What people sit, lie and lean on, as a plugin has it.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};
use nvsim_world::forms::reference::find;

use super::idle::FOLDER;

const MARKS: [u8; 4] = *b"MNAM";
const MODEL: [u8; 4] = *b"MODL";

/// The bit for a piece on which people lie: claim C6 of `specs/nif/furniture.md`.
const LIES: u32 = 1 << 31;

/// How many marks the record can switch on. The bits behind them say other things.
const SWITCHES: usize = 30;

/// A piece of furniture: claims C5 and C6 of `specs/nif/furniture.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Furniture {
    marks: u32,
    /// The file with the model that has the marks, by its path in the game.
    pub model: Option<Arc<str>>,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Furniture>();
}

impl Form for Furniture {
    const KIND: FormKind = FormKind::new(*b"FURN");

    /// A piece without the field has all its marks. No page says what the game does with one.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let marks = match record.value(MARKS)? {
            Some(Value::Bytes(bytes)) => bytes.first_chunk().map(|raw| u32::from_le_bytes(*raw)),
            _ => None,
        };
        let model = match record.value(MODEL)? {
            Some(Value::Text(path)) => Some(format!("{FOLDER}\\{path}").into()),
            _ => None,
        };
        Ok(Self {
            marks: marks.unwrap_or(u32::MAX >> 2),
            model,
        })
    }
}

impl Furniture {
    /// Whether people use the mark with this number in the list of the model.
    #[must_use]
    pub const fn uses(&self, mark: usize) -> bool {
        mark < SWITCHES && self.marks & 1 << mark != 0
    }

    /// Whether people lie on it.
    #[must_use]
    pub const fn is_to_lie_on(&self) -> bool {
        self.marks & LIES != 0
    }
}

/// The furniture that a placed reference is, when it is one.
#[must_use]
pub fn furniture_of(forms: Forms<'_>, reference: FormId) -> Option<&Furniture> {
    forms.get(find(forms, reference)?.base)
}
