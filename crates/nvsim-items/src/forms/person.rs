// SPDX-License-Identifier: GPL-3.0-only

//! A person or a creature that a plugin puts in the world.

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};
use nvsim_world::Space;

const BASE: [u8; 4] = *b"NAME";

/// What a plugin says about one person or creature in the world. `KIND` is the type of its record as a number, because
/// Rust takes no text there: `ACHR` for a person and `ACRE` for a creature. Where they stand is in the reference
/// that `nvsim-world` makes from the same record.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Person<const KIND: u32> {
    /// Who it is, which several in the world can share.
    base: FormId,
    /// The worldspace or the room in which the plugin puts it.
    space: Option<Space>,
}

impl<const KIND: u32> Form for Person<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let base = record.form_id(BASE, &record.need(BASE)?)?;
        let base = base.ok_or_else(|| FormError::Value {
            subrecord: BASE,
            reason: "names nobody".to_owned(),
        })?;
        let space = Space::of_record(record);
        Ok(Self { base, space })
    }
}

type Human = Person<{ u32::from_be_bytes(*b"ACHR") }>;
type Creature = Person<{ u32::from_be_bytes(*b"ACRE") }>;

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Human>();
    kinds.add::<Creature>();
}

/// Who the person or the creature with this id is, when there is one.
pub(crate) fn base(forms: Forms<'_>, id: FormId) -> Option<FormId> {
    let human = forms.get::<Human>(id).map(|human| human.base);
    human.or_else(|| forms.get::<Creature>(id).map(|creature| creature.base))
}

/// The space in which the person or the creature with this id is.
pub(crate) fn space(forms: Forms<'_>, id: FormId) -> Option<Space> {
    let human = forms.get::<Human>(id).and_then(|human| human.space);
    human.or_else(|| forms.get::<Creature>(id)?.space)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, bare, of, person};

    #[test]
    fn people_and_creatures_are_there_and_one_who_is_nobody_is_a_problem() {
        let creature = bare(*b"ACRE", 0x31).sub(b"NAME", &[7, 0, 0, 0]);
        let records = [
            person(0x30, 7),
            creature,
            person(0x32, 0),
            bare(*b"ACHR", 0x33),
        ];
        let game = Game::of(&[("Base.esm", &[], &records)]);
        let forms = game.stores().forms();
        let bases = [0x30, 0x31, 0x32, 0x33].map(|local| base(forms, of(local)));
        assert_eq!(bases, [Some(of(7)), Some(of(7)), None, None]);
        let problems: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        assert!(problems[0].contains("NAME names nobody"), "{problems:?}");
        assert!(problems[1].contains("it has no NAME"), "{problems:?}");
    }
}
