// SPDX-License-Identifier: GPL-3.0-only

//! A levelled list of items.

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::entry::{Entry, entries};

const CHANCE_OF_NOTHING: [u8; 4] = *b"LVLD";
const MARKS: [u8; 4] = *b"LVLF";
const ENTRY: [u8; 4] = *b"LVLO";

/// Entries from which some are drawn. The claims are those of `specs/inventory/leveled-lists.md`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct List {
    /// How often it gives nothing, of a hundred times: C3. A global variable that a list can name for it is not read
    /// yet.
    pub chance_of_nothing: u32,
    /// Whether every entry up to the level can come, and not the highest alone: the mark 1 of C4.
    pub all_levels: bool,
    /// Whether it is drawn from again for each of a count: the mark 2.
    pub each: bool,
    /// Whether it gives every entry: the mark 4.
    pub all: bool,
    /// The entries, each with its level.
    pub entries: Vec<(u32, Entry)>,
}

impl Form for List {
    const KIND: FormKind = FormKind::new(*b"LVLI");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let number = |value: Option<&Value>| match value {
            Some(Value::Unsigned(value) | Value::Flags { value, .. }) => {
                u32::try_from(*value).unwrap_or(u32::MAX)
            }
            _ => 0,
        };
        let marks = number(record.value(MARKS)?.as_ref());
        let level = |entry: &Value| number(entry.field("level"));
        Ok(Self {
            chance_of_nothing: number(record.value(CHANCE_OF_NOTHING)?.as_ref()),
            all_levels: marks & 1 != 0,
            each: marks & 2 != 0,
            all: marks & 4 != 0,
            entries: entries(record, ENTRY, "reference", level)?,
        })
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<List>();
}
