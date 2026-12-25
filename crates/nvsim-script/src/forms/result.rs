// SPDX-License-Identifier: GPL-3.0-only

//! The scripts that a quest and a line of dialogue have in their own records.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvdata_script::unit::UnitOwner;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use super::script::{Script, units};

/// The scripts of one record, each with its place in it. `KIND` is the type of the record as a number, because Rust takes
/// no text there.
#[derive(Debug, Clone, PartialEq)]
struct Results<const KIND: u32>(Vec<(UnitOwner<()>, Arc<Script>)>);

type OfQuest = Results<{ u32::from_be_bytes(*b"QUST") }>;
type OfLine = Results<{ u32::from_be_bytes(*b"INFO") }>;

impl<const KIND: u32> Form for Results<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    /// Nothing in the record leaves the scripts out. One that cannot be read is named when it should run.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let units = units(record, KIND.to_be_bytes()).into_iter();
        let scripts = units.map(|unit| {
            let place = place(&unit.owner);
            (place, Arc::new(Script::of(record, Some(unit))))
        });
        Ok(Self(scripts.collect()))
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<OfQuest>();
    kinds.add::<OfLine>();
}

/// The place of a script in its record.
fn place<F: Copy>(owner: &UnitOwner<F>) -> UnitOwner<()> {
    let Ok(place) = owner.try_map_form(|_| Ok::<_, std::convert::Infallible>(()));
    place
}

/// The script of an entry of a stage, or one of the two of a line of dialogue.
#[must_use]
pub fn result(forms: Forms<'_>, owner: &UnitOwner<FormId>) -> Option<Arc<Script>> {
    let id = owner.form();
    let of_quest = forms.get::<OfQuest>(id).map(|quest| &quest.0);
    let all = of_quest.or_else(|| forms.get::<OfLine>(id).map(|line| &line.0))?;
    let place = place(owner);
    let found = all.iter().find(|(other, _)| *other == place);
    found.map(|(_, script)| Arc::clone(script))
}
