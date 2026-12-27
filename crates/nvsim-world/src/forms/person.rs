// SPDX-License-Identifier: GPL-3.0-only

//! A person or a creature that a plugin puts in the world: a [`ReferenceForm`] too, from a type of record of its own.

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use super::reference::ReferenceForm;

/// The reference in a record of a person or a creature. `KIND` is the type of the record as a number, because Rust takes
/// no text there: `ACHR` for a person and `ACRE` for a creature, whose `NAME` and `DATA` have the layouts of `REFR`
/// (`[documented]` in `nvdata-records` by the definitions of xEdit).
///
/// Nothing stands for a record without a place. Such a person is not in the world, and that alone is no problem of the
/// plugin, because other domains read who somebody is from the same record and need no place. For the same reason a record
/// that names nobody is a problem, with a place or without one.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Person<const KIND: u32>(Option<ReferenceForm>);

impl<const KIND: u32> Form for Person<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        // The words of the other domains, so that the start tells them once.
        ReferenceForm::of(record, "names nobody").map(Self)
    }
}

pub(super) type Human = Person<{ u32::from_be_bytes(*b"ACHR") }>;
pub(super) type Creature = Person<{ u32::from_be_bytes(*b"ACRE") }>;

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Human>();
    kinds.add::<Creature>();
}

/// Whether this is the type of the record of a person or a creature in the world.
pub(super) fn is_kind(kind: FormKind) -> bool {
    [Human::KIND, Creature::KIND].contains(&kind)
}

/// Whether this is the type of the record of who a person or what a creature is.
pub(crate) fn is_somebody(kind: FormKind) -> bool {
    [*b"NPC_", *b"CREA"].contains(&kind.signature())
}

/// The person or the creature with this id, when it has a place.
pub(super) fn find(forms: Forms<'_>, id: FormId) -> Option<&ReferenceForm> {
    let human = forms.get::<Human>(id).map(|Person(form)| form);
    let found = human.or_else(|| forms.get::<Creature>(id).map(|Person(form)| form));
    found?.as_ref()
}

/// The ids of all of them, also of those without a place.
pub(super) fn ids(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
    forms.ids_of::<Human>().chain(forms.ids_of::<Creature>())
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;

    use crate::forms::reference::{all, find, is_object};
    use crate::testing::{Game, id, standing};
    use crate::{Space, Stand, Turn};

    #[test]
    fn a_person_and_a_creature_are_references_with_a_base_a_place_and_a_turn() {
        let at = Stand::turned([1.0, 2.0, 3.0], [0.0, 0.0, 1.5]);
        let somebody = |kind: &[u8; 4], id| standing(*kind, id, 7, at);
        let game = Game::new(&[(
            "Base.esm",
            &[],
            &[
                somebody(b"ACRE", 0x11),
                somebody(b"REFR", 0x12),
                somebody(b"ACHR", 0x10),
            ],
        )]);
        assert_eq!(game.problems, []);
        let stores = game.stores();
        let forms = stores.forms();
        for (id, form) in all(forms) {
            assert_eq!(find(forms, id), Some(form));
            assert_eq!(form.base, crate::testing::id(0, 7));
            assert_eq!(form.position.xyz(), [1.0, 2.0, 3.0]);
            assert_eq!(form.turn, Turn::new([0.0, 0.0, 1.5]).unwrap());
            // Whoever is in the world is no object of which one more can be put there.
            assert!(!is_object(forms, id));
        }
        let ids: Vec<_> = all(forms).map(|(id, _)| id).collect();
        assert_eq!(ids, [0x12, 0x10, 0x11].map(|local| id(0, local)));
        assert_eq!(find(forms, id(0, 7)), None);
    }

    #[test]
    fn a_person_is_in_the_room_where_the_plugin_has_them() {
        let person = standing(*b"ACHR", 0x30, 7, [0.0; 3]);
        let near = crate::testing::cell(0x20, Some([0, 0]));
        let game = crate::testing::small_world(vec![(near, vec![person])]);
        let stores = game.stores();
        let form = find(stores.forms(), id(0, 0x30)).unwrap();
        assert_eq!(form.space, Some(Space::World(id(0, 1))));
    }

    #[test]
    fn who_has_no_place_is_not_in_the_world_and_only_a_wrong_record_is_a_problem() {
        let bare = |id| RecordSpec::new(b"ACHR", id);
        let game = Game::new(&[(
            "Base.esm",
            &[],
            &[
                bare(1).sub(b"NAME", &[7, 0, 0, 0]),
                // Without a place too, and without a word of who it is.
                bare(2),
                standing(*b"ACHR", 3, 0, [1.0; 3]),
                bare(4).sub(b"NAME", &[7, 0, 0, 0]).sub(b"DATA", &[0; 10]),
                standing(*b"ACHR", 5, 7, [f32::NAN; 3]),
            ],
        )]);
        let problems: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        let said = [
            ("000002", "it has no NAME"),
            ("000003", "NAME names nobody"),
            ("000004", "DATA does not fit its layout"),
            ("000005", "DATA is wrong: (NaN, NaN, NaN) is not a position"),
        ];
        assert_eq!(problems.len(), said.len(), "{problems:#?}");
        for (problem, (local, why)) in problems.iter().zip(said) {
            let start = format!("Base.esm: ACHR Base.esm:{local} is left out: {why}");
            assert!(problem.starts_with(&start), "{problem}");
        }
        let stores = game.stores();
        assert_eq!(all(stores.forms()).count(), 0);
        assert!(!is_object(stores.forms(), id(0, 1)));
    }
}
