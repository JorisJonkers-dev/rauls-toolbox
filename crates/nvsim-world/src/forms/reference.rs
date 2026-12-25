// SPDX-License-Identifier: GPL-3.0-only

//! A placed reference: one object that a plugin puts at one place in the world.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms, HashState, StateHash};

use super::person;
use crate::{Position, Space, Turn};

const BASE: [u8; 4] = *b"NAME";
const POSITION: [u8; 4] = *b"DATA";

/// What a plugin says about a placed reference, or whoever placed it in play. A reference is one thing at one place,
/// and its base object is what kind of thing it is, which many references share. `[documented]` for Oblivion: claim
/// C14 of `specs/esm/form-ids.md`, which also says that creatures and characters have records of their own. What is in
/// such a record is a `ReferenceForm` too, but [`Forms::get`] finds it under none of those ids: ask [`find`].
///
/// The fields come from the layout of `REFR` in `nvdata-records`, whose `NAME` and `DATA` are `[documented]` there by
/// the definitions of xEdit. No page says it of `DATA`, so for the game it is a `[hypothesis]`: claim C12 of
/// `specs/records/placed-reference.md`.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceForm {
    /// The base object. For a reference of a plugin it is not checked that there is one.
    pub base: FormId,
    /// Where it was put first.
    pub position: Position,
    /// How it was turned then. What it means is said by [`Turn::axes`] alone.
    pub turn: Turn,
    /// What its position counts in: the worldspace or the inner cell in which its plugin has it, or in which it was made in
    /// play. Nothing for one of a plugin that has it in no cell, and for one that was made before a save said where.
    ///
    /// Which cell of a worldspace it is in follows from its position alone, also at the start: all persistent references
    /// of a worldspace are in the one cell that stands for the whole of it (`[documented]` for Oblivion: claim C9 of
    /// `specs/esm/group-hierarchy.md`).
    pub space: Option<Space>,
}

/// A reference that was made in play is state.
impl HashState for ReferenceForm {
    fn hash_state(&self, hash: &mut StateHash) {
        let Self {
            base,
            position,
            turn,
            space,
        } = self;
        hash.put(base);
        hash.put(position);
        hash.put(turn);
        hash.put(space);
    }
}

/// The placed reference with this id, of whatever type its record is: a thing, a person or a creature.
#[must_use]
pub fn find(forms: Forms<'_>, id: FormId) -> Option<&ReferenceForm> {
    let thing = forms.get::<ReferenceForm>(id);
    thing.or_else(|| person::find(forms, id))
}

/// Every placed reference that [`find`] finds. First the things, then the people, then the creatures, each in the order of
/// the ids.
pub fn all(forms: Forms<'_>) -> impl Iterator<Item = (FormId, &ReferenceForm)> {
    let ids = forms.ids_of::<ReferenceForm>().chain(person::ids(forms));
    ids.filter_map(move |id| Some((id, find(forms, id)?)))
}

/// Whether there is an object with this id that a reference can stand for: a record that is no reference itself.
pub(crate) fn is_object(forms: Forms<'_>, id: FormId) -> bool {
    let kind = forms.record_kind(id);
    kind.is_some_and(|kind| kind != ReferenceForm::KIND && !person::is_kind(kind))
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<ReferenceForm>();
}

impl Form for ReferenceForm {
    const KIND: FormKind = FormKind::new(*b"REFR");

    /// A reference without a base object or without a place is left out, because there is nothing to put anywhere. That
    /// is a choice of this engine; what the game does with such a record is not known.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let form = Self::of(record, "names no object")?;
        form.ok_or(FormError::Missing {
            subrecord: POSITION,
        })
    }
}

impl ReferenceForm {
    /// What a record says that puts something into the world, or nothing when it says no place. `no_base` is what is
    /// wrong with one that names no base object.
    pub(super) fn of(record: &FormRecord<'_>, no_base: &str) -> Result<Option<Self>, FormError> {
        let base = record.form_id(BASE, &record.need(BASE)?)?;
        let base = base.ok_or_else(|| wrong(BASE, no_base))?;
        let Some(place) = record.value(POSITION)? else {
            return Ok(None);
        };
        let (position, turn) = stands(&place).map_err(|reason| wrong(POSITION, reason))?;
        Ok(Some(Self {
            base,
            position,
            turn,
            space: Space::of_record(record),
        }))
    }
}

/// The position and the turn in a value that has both, or what is wrong with it.
fn stands(value: &Value) -> Result<(Position, Turn), String> {
    let three = |name: &str| {
        let part = value.field(name);
        let number = |axis| match part?.field(axis)? {
            Value::Float32(number) => Some(*number),
            _ => None,
        };
        let all = || Some([number("x")?, number("y")?, number("z")?]);
        all().ok_or_else(|| format!("has no {name} in its layout"))
    };
    let wrong = |error: &dyn std::fmt::Display| format!("is wrong: {error}");
    let position = Position::new(three("position")?).map_err(|error| wrong(&error))?;
    let turn = Turn::new(three("rotation_radians")?).map_err(|error| wrong(&error))?;
    Ok((position, turn))
}

fn wrong(subrecord: [u8; 4], reason: impl Into<String>) -> FormError {
    FormError::Value {
        subrecord,
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, cell, id, placed, small_world};
    use nvdata_testkit::plugin_file::RecordSpec;

    #[test]
    fn a_record_becomes_a_reference_with_its_position() {
        // In the file of the mod, the top byte 00 stands for its first master and 01 for the mod itself.
        let game = Game::new(&[
            ("First.esm", &[], &[]),
            ("Base.esm", &[], &[placed(0x20, 0x7, [0.0; 3])]),
            (
                "Mod.esp",
                &["Base.esm"],
                &[
                    placed(0x0100_0010, 0x7, [1.5, -2.25, 4096.0]),
                    placed(0x20, 0x0100_0008, [9.0, 8.0, 7.0]),
                ],
            ),
        ]);
        assert_eq!(game.problems, []);
        let reference = |id| game.table.get::<ReferenceForm>(id).cloned();
        // The angles that `placed` gives every reference.
        let turn = Turn::new([0.5, 0.25, 0.125]).unwrap();
        let form = |base, xyz| ReferenceForm {
            base,
            position: Position::new(xyz).unwrap(),
            turn,
            space: None,
        };
        assert_eq!(
            reference(id(2, 0x10)),
            Some(form(id(1, 0x7), [1.5, -2.25, 4096.0]))
        );
        // The last plugin that has a record says where its reference stands.
        assert_eq!(
            reference(id(1, 0x20)),
            Some(form(id(2, 0x8), [9.0, 8.0, 7.0]))
        );
    }

    #[test]
    fn a_record_without_a_base_or_a_place_is_a_problem_and_the_others_are_there() {
        let bytes = |xyz: [f32; 6]| xyz.map(f32::to_le_bytes).concat();
        let bare = |id| RecordSpec::new(b"REFR", id);
        let game = Game::new(&[(
            "Base.esm",
            &[],
            &[
                bare(1).sub(b"DATA", &bytes([0.0; 6])),
                placed(2, 0, [0.0; 3]),
                bare(3).sub(b"NAME", &[7, 0, 0, 0]),
                bare(4).sub(b"NAME", &[7, 0, 0, 0]).sub(b"DATA", &[0; 10]),
                placed(5, 7, [0.0, f32::INFINITY, 0.0]),
                placed(6, 7, [1.0; 3]),
                bare(8)
                    .sub(b"NAME", &[7, 0, 0, 0])
                    .sub(b"DATA", &bytes([0.0, 0.0, 0.0, 1.0, f32::NAN, 0.0])),
            ],
        )]);
        let problems: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        let said = [
            ("000001", "it has no NAME"),
            ("000002", "NAME names no object"),
            ("000003", "it has no DATA"),
            ("000004", "DATA does not fit its layout"),
            ("000005", "DATA is wrong: (0, inf, 0) is not a position"),
            ("000008", "DATA is wrong: (1, NaN, 0) is not a turn"),
        ];
        assert_eq!(problems.len(), said.len(), "{problems:#?}");
        for (problem, (local, why)) in problems.iter().zip(said) {
            let start = format!("Base.esm: REFR Base.esm:{local} is left out: {why}");
            assert!(problem.starts_with(&start), "{problem}");
        }
        let left: Vec<_> = game.table.ids_of::<ReferenceForm>().collect();
        assert_eq!(left, [id(0, 6)]);
    }

    #[test]
    fn a_reference_knows_its_worldspace_or_its_inner_cell() {
        let near = placed(0x11, 7, [5.0, 5.0, 0.0]);
        let game = small_world(vec![(cell(0x20, Some([0, 0])), vec![near])]);
        let space = |local| {
            let form = game.table.get::<ReferenceForm>(id(0, local)).unwrap();
            form.space.unwrap()
        };
        // The persistent one is in the cell that stands for the whole worldspace.
        assert_eq!([space(0x11), space(0x12)], [Space::World(id(0, 1)); 2]);
        assert_eq!(space(0x13), Space::Inside(id(0, 3)));
    }

    #[test]
    fn a_reference_whose_cell_is_lost_is_still_in_its_worldspace() {
        // The group names an object and no cell.
        let game = small_world(vec![(
            RecordSpec::new(b"STAT", 0x20),
            vec![placed(0x11, 7, [0.0; 3])],
        )]);
        let form = game.table.get::<ReferenceForm>(id(0, 0x11));
        assert_eq!(form.unwrap().space, Some(Space::World(id(0, 1))));
    }

    #[test]
    fn a_layout_without_a_position_is_told() {
        let data = Value::Struct(vec![("position".to_owned(), Value::Float32(1.0))]);
        let error = wrong(POSITION, stands(&data).unwrap_err());
        assert_eq!(error.to_string(), "DATA has no position in its layout");
    }
}
