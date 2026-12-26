// SPDX-License-Identifier: GPL-3.0-only

//! How large a placed reference is by its record.

use std::fmt;
use std::marker::PhantomData;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use super::person::{Creature, Human};
use super::reference::ReferenceForm;
use crate::Size;

/// The size. That a thing, a person and a creature can have one is `[documented]`: claim C13 of
/// `specs/records/placed-reference.md`.
const SIZE: [u8; 4] = *b"XSCL";

/// How large the reference is that `F` makes of the same record.
///
/// It is a form of its own, so that a damaged size leaves out the size alone: the thing is there as large as its model, and
/// the start of the game says of the record that it is left out in part.
struct SizeOf<F>(Size, PhantomData<fn() -> F>);

impl<F> fmt::Debug for SizeOf<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SizeOf").field(&self.0).finish()
    }
}

impl<F: Form> Form for SizeOf<F> {
    const KIND: FormKind = F::KIND;

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        // What is no thing has no size. The same error is told once, and without this the start would say that a part of the
        // record is there.
        F::from_record(record)?;
        let size = match record.value(SIZE)? {
            // Without one a thing is as large as its model: `[hypothesis]`, claim C14.
            None => Size::ONE,
            Some(Value::Float32(times)) => Size::new(times).map_err(|error| wrong(&error))?,
            Some(_) => return Err(wrong(&"its layout has no number")),
        };
        Ok(Self(size, PhantomData))
    }
}

fn wrong(error: &dyn fmt::Display) -> FormError {
    FormError::Value {
        subrecord: SIZE,
        reason: format!("is wrong: {error}"),
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<SizeOf<ReferenceForm>>();
    kinds.add::<SizeOf<Human>>();
    kinds.add::<SizeOf<Creature>>();
}

/// How large a reference is. One that was made in play is as large as its model, and so is one that nobody knows.
///
/// Nothing in play changes it yet.
#[must_use]
pub fn size_of(forms: Forms<'_>, reference: FormId) -> Size {
    fn of<F: Form>(forms: Forms<'_>, id: FormId) -> Option<Size> {
        forms.get::<SizeOf<F>>(id).map(|form| form.0)
    }
    of::<ReferenceForm>(forms, reference)
        .or_else(|| of::<Human>(forms, reference))
        .or_else(|| of::<Creature>(forms, reference))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;

    use super::*;
    use crate::Space;
    use crate::forms::reference::find;
    use crate::testing::{Game, cell, id, object, place, placed, sized, standing};

    #[test]
    fn a_thing_a_person_and_a_creature_have_the_size_of_their_record_and_one_without() {
        let somebody = |kind: &[u8; 4], local| standing(*kind, local, 7, [0.0; 3]);
        let records = [
            object(7),
            placed(0x10, 7, [0.0; 3]),
            sized(placed(0x11, 7, [0.0; 3]), 0.5),
            sized(somebody(b"ACHR", 0x12), 1.25),
            sized(somebody(b"ACRE", 0x13), 3.0),
            somebody(b"ACHR", 0x14),
            cell(3, None),
        ];
        // The last plugin that has the record says how large the thing is, also when it says nothing.
        let other = [
            sized(placed(0x10, 7, [0.0; 3]), 2.0),
            placed(0x11, 7, [0.0; 3]),
        ];
        let sizes = |game: &Game| {
            assert_eq!(game.problems, []);
            let mut stores = game.stores();
            let made = place(&mut stores, id(0, 7), Space::Inside(id(0, 3)), [0.0; 3]);
            let known = [0x10, 0x11, 0x12, 0x13, 0x14, 0x99].map(|local| id(0, local));
            let all = known.into_iter().chain([made]);
            let all = all.map(|id| size_of(stores.forms(), id).times());
            all.collect::<Vec<_>>()
        };
        let alone = Game::new(&[("Base.esm", &[], &records)]);
        assert_eq!(sizes(&alone), [1.0, 0.5, 1.25, 3.0, 1.0, 1.0, 1.0]);
        let both = Game::new(&[
            ("Base.esm", &[], &records),
            ("Mod.esp", &["Base.esm"], &other),
        ]);
        assert_eq!(sizes(&both), [2.0, 1.0, 1.25, 3.0, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn a_damaged_size_leaves_out_the_size_and_not_the_thing() {
        let there = |local| placed(local, 7, [0.0; 3]);
        let records = [
            sized(there(0x10), 0.0),
            sized(there(0x11), f32::NAN),
            there(0x12).sub(b"XSCL", &[0, 0]),
            sized(standing(*b"ACHR", 0x13, 7, [0.0; 3]), -1.0),
            sized(there(0x14), 2.0),
            // It is nothing at all, so its size is no part that is left.
            sized(RecordSpec::new(b"REFR", 0x15), 2.0),
            sized(RecordSpec::new(b"REFR", 0x16), 0.0),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let problems: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        let said = [
            (
                "REFR",
                "10 is left out in part: XSCL is wrong: 0 is not a size",
            ),
            (
                "REFR",
                "11 is left out in part: XSCL is wrong: NaN is not a size",
            ),
            (
                "REFR",
                "12 is left out in part: XSCL does not fit its layout",
            ),
            (
                "ACHR",
                "13 is left out in part: XSCL is wrong: -1 is not a size",
            ),
            ("REFR", "15 is left out: it has no NAME"),
            ("REFR", "16 is left out: it has no NAME"),
        ];
        assert_eq!(problems.len(), said.len(), "{problems:#?}");
        for (problem, (kind, why)) in problems.iter().zip(said) {
            let start = format!("Base.esm: {kind} Base.esm:0000{why}");
            assert!(problem.starts_with(&start), "{problem}");
        }
        let stores = game.stores();
        for (local, times) in [
            (0x10, 1.0),
            (0x11, 1.0),
            (0x12, 1.0),
            (0x13, 1.0),
            (0x14, 2.0),
        ] {
            assert!(find(stores.forms(), id(0, local)).is_some());
            let size = size_of(stores.forms(), id(0, local));
            assert_eq!(size, Size::new(times).unwrap(), "{local:#x}");
        }
    }
}
