// SPDX-License-Identifier: GPL-3.0-only

//! A placed reference: one object that a plugin puts at one place in the world.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms, HashState, StateHash};

use super::person;
use crate::{Position, Space, Turn};

const BASE: [u8; 4] = *b"NAME";
const POSITION: [u8; 4] = *b"DATA";
const PARENT: [u8; 4] = *b"XESP";
const DOOR: [u8; 4] = *b"XTEL";
const LOCK: [u8; 4] = *b"XLOC";

/// The flag of a record that is switched off when the game starts: `[documented]`, claim C6 of
/// `specs/script/jip-references-2.md`.
const IS_DISABLED: u32 = 0x800;

/// The flag of an enable parent whose child is on when it is off. The layout of `XESP` in `nvdata-records` names it so.
const IS_OPPOSITE: u64 = 1;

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
    /// Whether it is switched off when the game starts. With a parent that is there this does not count.
    pub is_disabled: bool,
    /// Who decides whether it is switched on, when somebody does.
    pub parent: Option<EnableParent>,
    /// Where it leads, when it is a door to somewhere else. Few references are.
    pub door: Option<Box<Door>>,
}

/// The enable parent of a reference: a reference that is on or off for both. That there is such a thing is `[documented]`:
/// claim C12 of `specs/script/jip-references-1.md` and claim C28 of `specs/script/showoff-misc.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnableParent {
    /// Which one. It is not checked that there is one.
    pub reference: FormId,
    /// Whether the child is on when the parent is off, and the other way round.
    pub is_opposite: bool,
}

/// Where a door leads. The fields are those that the layout of `XTEL` in `nvdata-records` names (`[documented]` there by
/// the definitions of xEdit). [`behind`](crate::stores::spaces::behind) says what they mean in play.
#[derive(Debug, Clone, PartialEq)]
pub struct Door {
    /// The door on the other side. It is not checked that there is one.
    pub to: FormId,
    /// Where one comes out, in the space of that door.
    pub at: Position,
    /// How one is turned then.
    pub turn: Turn,
}

impl ReferenceForm {
    /// A reference that is made in play: it is switched on, nobody decides for it, and it leads nowhere.
    pub(crate) const fn made(
        base: FormId,
        position: Position,
        turn: Turn,
        space: Option<Space>,
    ) -> Self {
        Self {
            base,
            position,
            turn,
            space,
            is_disabled: false,
            parent: None,
            door: None,
        }
    }
}

/// A reference that was made in play is state. What only a plugin can say of one is not.
impl HashState for ReferenceForm {
    fn hash_state(&self, hash: &mut StateHash) {
        let Self {
            base,
            position,
            turn,
            space,
            is_disabled: _,
            parent: _,
            door: _,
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

/// Every placed reference that was made in play, in the order of the ids: those of [`all`] whose id
/// [is of the run time](FormId::is_run_time). Nobody else is asked, so a system can ask in every tick. A person made in play is
/// a [`ReferenceForm`] too.
pub fn all_made(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
    forms.made_ids_of::<ReferenceForm>()
}

/// Whether there is an object with this id that a reference can stand for: a record that is no reference itself.
pub(crate) fn is_object(forms: Forms<'_>, id: FormId) -> bool {
    let kind = forms.record_kind(id);
    kind.is_some_and(|kind| kind != ReferenceForm::KIND && !person::is_kind(kind))
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<ReferenceForm>();
    kinds.add::<Locked>();
}

/// Whether a reference is locked, as far as its record says: it has an `XLOC` whose level is not 0. That a level of 0 is
/// an open lock is a `[hypothesis]`, as it is for `nvsim-ai`: the levels are those of the skill that picks a lock.
///
/// It is a form of its own, like the size, so that a damaged lock leaves out the lock alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Locked(bool);

impl Form for Locked {
    const KIND: FormKind = FormKind::new(*b"REFR");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        ReferenceForm::from_record(record)?;
        let locked = match record.value(LOCK)? {
            Some(value) => match value.field("level") {
                Some(Value::Unsigned(level)) => *level != 0,
                _ => false,
            },
            None => false,
        };
        Ok(Self(locked))
    }
}

/// Whether a reference is locked by its record. One that was made in play is not, and so is one that nobody knows.
#[must_use]
pub fn is_locked(forms: Forms<'_>, reference: FormId) -> bool {
    forms
        .get::<Locked>(reference)
        .is_some_and(|Locked(locked)| *locked)
}

impl Form for ReferenceForm {
    const KIND: FormKind = FormKind::new(*b"REFR");

    /// A reference without a base object or without a place is left out, because there is nothing to put anywhere. That
    /// is a choice of this engine; what the game does with such a record is not known.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let form = Self::of(record, "names no object")?;
        let form = form.ok_or(FormError::Missing {
            subrecord: POSITION,
        })?;
        let door = door(record)?.map(Box::new);
        Ok(Self { door, ..form })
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
            is_disabled: record.flags() & IS_DISABLED != 0,
            parent: parent(record)?,
            ..Self::made(base, position, turn, Space::of_record(record))
        }))
    }
}

/// The enable parent in a record. One with the id 0 is none.
fn parent(record: &FormRecord<'_>) -> Result<Option<EnableParent>, FormError> {
    let Some(value) = record.value(PARENT)? else {
        return Ok(None);
    };
    let (Some(reference), Some(Value::Flags { value: flags, .. })) =
        (value.field("reference"), value.field("flags"))
    else {
        return Err(wrong(PARENT, "has no reference and flags in its layout"));
    };
    let reference = record.form_id(PARENT, reference)?;
    let is_opposite = flags & IS_OPPOSITE != 0;
    Ok(reference.map(|reference| EnableParent {
        reference,
        is_opposite,
    }))
}

/// Where a door leads by its record. One with the id 0 leads nowhere.
fn door(record: &FormRecord<'_>) -> Result<Option<Door>, FormError> {
    let Some(value) = record.value(DOOR)? else {
        return Ok(None);
    };
    let (Some(to), Some(place)) = (value.field("door"), value.field("pos_rot")) else {
        return Err(wrong(DOOR, "has no door and place in its layout"));
    };
    let Some(to) = record.form_id(DOOR, to)? else {
        return Ok(None);
    };
    let (at, turn) = stands(place).map_err(|reason| wrong(DOOR, reason))?;
    Ok(Some(Door { to, at, turn }))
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
    use crate::Stand;
    use crate::testing::{Game, cell, id, leading, placed, small_world, switched_off, with_parent};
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
        let form = |base, xyz| ReferenceForm::made(base, Position::new(xyz).unwrap(), turn, None);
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
    fn a_reference_knows_whether_it_starts_switched_off_and_who_decides_for_it() {
        let there = |id| placed(id, 7, [0.0; 3]);
        let short = there(0x15).sub(b"XESP", &[0x11, 0, 0]);
        let records = [
            there(0x10),
            switched_off(there(0x11)),
            with_parent(there(0x12), 0x11, false),
            with_parent(there(0x13), 0x11, true),
            // No parent is meant.
            with_parent(there(0x14), 0, true),
            short,
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let said = |local| {
            let form = game.table.get::<ReferenceForm>(id(0, local)).unwrap();
            let parent = form
                .parent
                .map(|parent| (parent.reference, parent.is_opposite));
            (form.is_disabled, parent)
        };
        let lamp = id(0, 0x11);
        assert_eq!(
            [0x10, 0x11, 0x12, 0x13, 0x14].map(said),
            [
                (false, None),
                (true, None),
                (false, Some((lamp, false))),
                (false, Some((lamp, true))),
                (false, None)
            ]
        );
        let [problem] = &game.problems[..] else {
            panic!("{:?}", game.problems)
        };
        assert!(problem.to_string().contains("XESP does not fit its layout"));
    }

    #[test]
    fn a_door_knows_the_one_on_the_other_side_and_where_one_comes_out() {
        let there = |local| placed(local, 7, [0.0; 3]);
        let way = Stand::turned([1.0, 2.0, 3.0], [0.0, 0.0, -1.5]);
        // Another plugin leads the second door elsewhere: the top byte 00 is its master, and 01 the plugin itself.
        let base = [
            leading(there(0x10), 0x11, way),
            leading(there(0x11), 0x10, way),
        ];
        let other = [
            leading(there(0x11), 0x0100_0020, [4.0; 3]),
            there(0x0100_0020),
        ];
        let bad = [
            leading(there(0x30), 0x10, [f32::NAN; 3]),
            there(0x31).sub(b"XTEL", &[0x10, 0, 0, 0, 0]),
        ];
        let game = Game::new(&[
            ("Base.esm", &[], &base),
            ("Other.esp", &["Base.esm"], &other),
            ("Bad.esp", &[], &bad),
        ]);
        let door = |id| game.table.get::<ReferenceForm>(id).unwrap().door.clone();
        let to = |to, xyz, radians| {
            let (at, turn) = (Position::new(xyz).unwrap(), Turn::new(radians).unwrap());
            Some(Box::new(Door { to, at, turn }))
        };
        let first = to(id(0, 0x11), [1.0, 2.0, 3.0], [0.0, 0.0, -1.5]);
        assert_eq!(door(id(0, 0x10)), first);
        assert_eq!(door(id(0, 0x11)), to(id(1, 0x20), [4.0; 3], [0.0; 3]));
        assert_eq!(door(id(1, 0x20)), None);
        let problems: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("XTEL is wrong: (NaN, NaN, NaN) is not a position"));
        assert!(problems[1].contains("XTEL does not fit its layout"));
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
