// SPDX-License-Identifier: GPL-3.0-only

//! A placed reference: one object that a plugin puts at one place in the world.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms, HashState, StateHash};

use crate::{Position, Space};

const BASE: [u8; 4] = *b"NAME";
const POSITION: [u8; 4] = *b"DATA";

/// What a plugin says about a placed reference, or whoever placed it in play. A reference is one thing at one place,
/// and its base object is what kind of thing it is, which many references share. `[documented]` for Oblivion: claim
/// C14 of `specs/esm/form-ids.md`, which also says that creatures and characters have records of their own; they are
/// no `ReferenceForm`.
///
/// The fields come from the layout of `REFR` in `nvdata-records`, whose `NAME` and `DATA` are `[documented]` there by
/// the definitions of xEdit. No page says it of `DATA`, so for the game it is a `[hypothesis]`: claim C12 of
/// `specs/records/placed-reference.md`. The angles in `DATA` are not read yet, because the order in which they apply is
/// an open question there.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceForm {
    /// The base object. For a reference of a plugin it is not checked that there is one.
    pub base: FormId,
    /// Where it was put first.
    pub position: Position,
    /// What its position counts in: the worldspace or the inner cell in which its plugin has it. Nothing for one that was
    /// made in play, because nobody says yet where that is, and for one of a plugin that has it in no cell.
    ///
    /// Which cell of a worldspace it is in follows from its position alone, also at the start: all persistent references
    /// of a worldspace are in the one cell that stands for the whole of it (`[documented]` for Oblivion: claim C9 of
    /// `specs/esm/group-hierarchy.md`).
    pub space: Option<Space>,
}

/// A reference that was made in play is state. It has no space.
impl HashState for ReferenceForm {
    fn hash_state(&self, hash: &mut StateHash) {
        let Self {
            base,
            position,
            space: _,
        } = self;
        hash.put(base);
        hash.put(position);
    }
}

/// Whether there is an object with this id that a reference can stand for: a record that is no reference itself.
pub(crate) fn is_object(forms: Forms<'_>, id: FormId) -> bool {
    let kind = forms.record_kind(id);
    kind.is_some_and(|kind| kind != ReferenceForm::KIND)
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
        let base = record.form_id(BASE, &record.need(BASE)?)?;
        Ok(Self {
            base: base.ok_or_else(|| wrong(BASE, "names no object"))?,
            position: position(&record.need(POSITION)?)?,
            // In a damaged plugin the cell can be lost and the worldspace is still known.
            space: (record.world().map(Space::World)).or(record.cell().map(Space::Inside)),
        })
    }
}

fn position(data: &Value) -> Result<Position, FormError> {
    let number = |axis| match data.field("position")?.field(axis)? {
        Value::Float32(number) => Some(*number),
        _ => None,
    };
    let (Some(x), Some(y), Some(z)) = (number("x"), number("y"), number("z")) else {
        return Err(wrong(POSITION, "has no position in its layout"));
    };
    Position::new([x, y, z]).map_err(|error| wrong(POSITION, format!("is wrong: {error}")))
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
        let form = |base, xyz| ReferenceForm {
            base,
            position: Position::new(xyz).unwrap(),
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
            ],
        )]);
        let problems: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        let said = [
            ("000001", "it has no NAME"),
            ("000002", "NAME names no object"),
            ("000003", "it has no DATA"),
            ("000004", "DATA does not fit its layout"),
            ("000005", "DATA is wrong: (0, inf, 0) is not a position"),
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
        let error = position(&data).unwrap_err();
        assert_eq!(error.to_string(), "DATA has no position in its layout");
    }
}
