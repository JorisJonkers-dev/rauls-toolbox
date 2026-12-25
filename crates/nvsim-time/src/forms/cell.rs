// SPDX-License-Identifier: GPL-3.0-only

//! What a cell says about its reset.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

const ZONE: [u8; 4] = *b"XEZN";
const DATA: [u8; 4] = *b"DATA";

/// The mark never resets of an encounter zone: `[documented]`, claim C16 of `specs/inventory/leveled-lists.md`.
const NEVER_RESETS: u64 = 1;

/// A cell.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Cell {
    /// Its encounter zone, when it names one itself. The zone of its worldspace is not read, because nothing says yet in
    /// which worldspace a cell is.
    zone: Option<FormId>,
}

impl Form for Cell {
    const KIND: FormKind = FormKind::new(*b"CELL");

    /// A zone whose plugin is not there is none.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let zone = record.value(ZONE)?;
        let zone = zone.and_then(|zone| record.form_id(ZONE, &zone).ok().flatten());
        Ok(Self { zone })
    }
}

/// An encounter zone.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Zone {
    never_resets: bool,
}

impl Form for Zone {
    const KIND: FormKind = FormKind::new(*b"ECZN");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let data = record.value(DATA)?;
        let flags = data.as_ref().and_then(|data| data.field("flags"));
        let never_resets =
            matches!(flags, Some(Value::Flags { value, .. }) if value & NEVER_RESETS != 0);
        Ok(Self { never_resets })
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Cell>();
    kinds.add::<Zone>();
}

/// Whether a plugin has a cell with this id.
pub(crate) fn is_cell(forms: Forms<'_>, id: FormId) -> bool {
    forms.record_kind(id) == Some(Cell::KIND)
}

/// Whether the encounter zone of the cell keeps it from being reset: `[documented]`, claim C11 of
/// `specs/world/time-and-cell-reset.md`.
pub(crate) fn never_resets(forms: Forms<'_>, cell: FormId) -> bool {
    let zone = forms.get::<Cell>(cell).and_then(|cell| cell.zone);
    let zone = zone.and_then(|zone| forms.get::<Zone>(zone));
    zone.is_some_and(|zone| zone.never_resets)
}
