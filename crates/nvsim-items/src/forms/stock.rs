// SPDX-License-Identifier: GPL-3.0-only

//! What a container, a person or a creature starts with.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use crate::entry::{Entry, entries};

const DATA: [u8; 4] = *b"DATA";
const ENTRY: [u8; 4] = *b"CNTO";

/// The mark respawns of a container: `[documented]`, claim C17 of `specs/world/time-and-cell-reset.md`.
const RESPAWNS: u64 = 2;

/// What a base form gives to everyone who has it. `KIND` is the type of its record as a number: `CONT`, `NPC_` or
/// `CREA`.
#[derive(Debug, Clone, PartialEq)]
struct Stock<const KIND: u32> {
    entries: Vec<Entry>,
    respawns: bool,
}

impl<const KIND: u32> Form for Stock<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    /// The template of a person, whose things he can have in place of his own, is not followed yet.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let entries = entries(record, ENTRY, "item", |_| ())?;
        let entries = entries.into_iter().map(|((), entry)| entry).collect();
        // The flags of a person mean something else and stand elsewhere.
        let respawns = Self::KIND == CONTAINER && {
            let data = record.value(DATA)?;
            let flags = data.as_ref().and_then(|data| data.field("flags"));
            matches!(flags, Some(Value::Flags { value, .. }) if value & RESPAWNS != 0)
        };
        Ok(Self { entries, respawns })
    }
}

const CONTAINER: FormKind = FormKind::new(*b"CONT");

type Container = Stock<{ u32::from_be_bytes(*b"CONT") }>;
type Human = Stock<{ u32::from_be_bytes(*b"NPC_") }>;
type Creature = Stock<{ u32::from_be_bytes(*b"CREA") }>;

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Container>();
    kinds.add::<Human>();
    kinds.add::<Creature>();
}

/// The entries of a container, a person or a creature with this base form. Another form has none.
pub(crate) fn entries_of(forms: Forms<'_>, base: FormId) -> &[Entry] {
    if let Some(container) = forms.get::<Container>(base) {
        return &container.entries;
    }
    if let Some(human) = forms.get::<Human>(base) {
        return &human.entries;
    }
    let creature = forms.get::<Creature>(base);
    creature.map_or(&[], |creature| &creature.entries)
}

/// Whether this is a container that is filled again when its cell is reset.
pub(crate) fn respawns(forms: Forms<'_>, base: FormId) -> bool {
    let container = forms.get::<Container>(base);
    container.is_some_and(|container| container.respawns)
}
