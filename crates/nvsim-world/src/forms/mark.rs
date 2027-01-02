// SPDX-License-Identifier: GPL-3.0-only

//! A map mark: a placed reference that marks a place on the maps of the wrist computer.

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use super::reference::ReferenceForm;

const MARK: [u8; 4] = *b"XMRK";
const NAME: [u8; 4] = *b"FULL";
const KIND: [u8; 4] = *b"TNAM";
const RADIUS: [u8; 4] = *b"XRDS";
const FLAGS: [u8; 4] = *b"FNAM";

/// The bits of `FNAM`, as its layout names them.
const VISIBLE: u64 = 1 << 0;
const CAN_TRAVEL: u64 = 1 << 1;
const SHOW_ALL_HIDDEN: u64 = 1 << 2;

/// What a record says that makes a reference a map mark.
///
/// The fields come from the layouts of `REFR` and of the subrecords that every record may hold, in
/// `nvdata-records`: `XMRK` is named "Map Marker Data" there, `FULL` "Name", `TNAM` "Map Marker Type / Patrol
/// Topic", `XRDS` "Radius" and `FNAM` "Map Marker Flags" with the bits "Visible", "Can Travel To" and
/// "\"Show All\" Hidden", each `[documented]` by the definitions of xEdit. What the game does with them, and which
/// of them the name and the size of a place come from, is in `specs/world/places.md`.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// The name of the place. Nothing for a mark whose record has no `FULL`; which subrecord the game reads for the
    /// name is a `[hypothesis]` (claim C3 of `specs/world/places.md`).
    pub name: Option<String>,
    /// The kind of the mark, as the number that decides its picture (`[documented]`: claim C27 of
    /// `specs/menus/wrist-computer.md`). Nothing when the record has no `TNAM`, or one that names a topic instead.
    pub kind: Option<u8>,
    /// The radius of the place. Nothing when the record has no `XRDS`; that the radius is the size of the place is a
    /// `[hypothesis]` (claim C4 of `specs/world/places.md`).
    pub radius: Option<f32>,
    /// Whether the mark is visible from the start, so that the place is known without an event of discovery. What the
    /// flag does is a `[hypothesis]` (claim C12 of `specs/world/places.md`).
    pub visible: bool,
    /// Whether a player can travel to the place. Read and named, and what it does is left to the display.
    pub can_travel: bool,
    /// Whether the mark is hidden when the map shows all. Read and named, and what it does is left to the display.
    pub show_all_hidden: bool,
}

/// The map mark of a reference, when its record is one.
///
/// It is a form of its own, as [`SizeOf`](super::size) is, so that a damaged mark leaves out the mark alone: the
/// reference is there, and the start of the game says of the record that it is left out in part. A reference whose
/// record has no `XMRK` is no mark, and that is no fault, so no problem is told of the many references that are none.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkForm {
    /// What makes the reference a mark, when it is one.
    pub mark: Option<Mark>,
}

impl Form for MarkForm {
    const KIND: FormKind = ReferenceForm::KIND;

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        // What is no reference is told once already, by the form of the reference itself, with the same words.
        ReferenceForm::from_record(record)?;
        let is_mark = match record.value(MARK)? {
            None => false,
            Some(Value::Struct(_)) => true,
            Some(_) => return Err(wrong(MARK, "is no mark data")),
        };
        if !is_mark {
            return Ok(Self { mark: None });
        }
        let name = match record.value(NAME)? {
            None => None,
            Some(Value::Text(name)) => Some(name),
            Some(_) => return Err(wrong(NAME, "is no name")),
        };
        let kind = match record.value(KIND)? {
            // A `TNAM` of four bytes names a topic, not a kind of mark.
            None | Some(Value::FormId(_)) => None,
            Some(value) => match value.field("type") {
                Some(Value::Enum { raw, .. }) => {
                    let kind =
                        u8::try_from(*raw).map_err(|_| wrong(KIND, "is no kind of a mark"))?;
                    Some(kind)
                }
                _ => return Err(wrong(KIND, "has no type in its layout")),
            },
        };
        let radius = match record.value(RADIUS)? {
            None => None,
            Some(Value::Float32(radius)) if radius.is_finite() && radius >= 0.0 => Some(radius),
            Some(Value::Float32(radius)) => {
                return Err(wrong(
                    RADIUS,
                    &format!("is wrong: {radius} is not a radius"),
                ));
            }
            Some(_) => return Err(wrong(RADIUS, "is no number")),
        };
        let flags = match record.value(FLAGS)? {
            None => 0,
            Some(Value::Flags { value, .. }) => value,
            Some(_) => return Err(wrong(FLAGS, "is no flags")),
        };
        Ok(Self {
            mark: Some(Mark {
                name,
                kind,
                radius,
                visible: flags & VISIBLE != 0,
                can_travel: flags & CAN_TRAVEL != 0,
                show_all_hidden: flags & SHOW_ALL_HIDDEN != 0,
            }),
        })
    }
}

fn wrong(subrecord: [u8; 4], reason: &str) -> FormError {
    FormError::Value {
        subrecord,
        reason: reason.to_owned(),
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<MarkForm>();
}

#[cfg(test)]
mod tests {
    use nvsim_core::Forms;

    use super::*;
    use crate::forms::reference::find;
    use crate::testing::{
        Game, cell, id, marked, named, object, of_kind, placed, small_world, with_flags,
        with_radius,
    };

    /// The mark of a reference, as the table has it.
    fn mark_of(game: &Game, local: u32) -> Option<Mark> {
        game.table
            .get::<MarkForm>(id(0, local))
            .and_then(|form| form.mark.clone())
    }

    #[test]
    fn a_mark_has_its_name_kind_radius_and_flags_and_a_reference_without_xmrk_is_none() {
        let records = [
            object(7),
            cell(3, None),
            marked(named(
                of_kind(
                    with_flags(with_radius(placed(0x10, 7, [1.0; 3]), 512.0), 0b101),
                    5,
                ),
                "Deep Cave",
            )),
            marked(placed(0x11, 7, [2.0; 3])),
            placed(0x12, 7, [3.0; 3]),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        assert_eq!(game.problems, []);
        assert_eq!(
            mark_of(&game, 0x10),
            Some(Mark {
                name: Some("Deep Cave".to_owned()),
                kind: Some(5),
                radius: Some(512.0),
                visible: true,
                can_travel: false,
                show_all_hidden: true,
            })
        );
        assert_eq!(
            mark_of(&game, 0x11),
            Some(Mark {
                name: None,
                kind: None,
                radius: None,
                visible: false,
                can_travel: false,
                show_all_hidden: false,
            })
        );
        assert_eq!(mark_of(&game, 0x12), None);
    }

    #[test]
    fn a_mark_whose_tnam_names_a_topic_has_no_kind() {
        let topic = placed(0x10, 7, [1.0; 3]).sub(b"TNAM", &7u32.to_le_bytes());
        let game = Game::new(&[("Base.esm", &[], &[object(7), marked(topic)])]);
        assert_eq!(game.problems, []);
        assert_eq!(mark_of(&game, 0x10).unwrap().kind, None);
    }

    #[test]
    fn a_damaged_mark_leaves_out_the_mark_and_not_the_reference() {
        let records = [
            object(7),
            marked(placed(0x10, 7, [1.0; 3]).sub(b"TNAM", &[9])),
            marked(with_radius(placed(0x11, 7, [1.0; 3]), f32::NAN)),
            marked(with_radius(placed(0x12, 7, [1.0; 3]), -1.0)),
            marked(placed(0x13, 7, [1.0; 3]).sub(b"XRDS", &[0, 0])),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let problems: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        assert_eq!(problems.len(), 4, "{problems:#?}");
        for (problem, local) in problems.iter().zip([0x10, 0x11, 0x12, 0x13]) {
            let start = format!("Base.esm: REFR Base.esm:{local:06X} is left out in part: ");
            assert!(problem.starts_with(&start), "{problem}");
        }
        assert!(problems[0].contains("TNAM does not fit its layout"));
        assert!(problems[1].contains("XRDS is wrong: NaN is not a radius"));
        assert!(problems[2].contains("XRDS is wrong: -1 is not a radius"));
        assert!(problems[3].contains("XRDS does not fit its layout"));
        // The references are there, and each damaged mark is left out alone.
        for local in [0x10, 0x11, 0x12, 0x13] {
            assert!(
                game.table.get::<MarkForm>(id(0, local)).is_none(),
                "{local:#x}"
            );
            let forms = Forms::new(&game.table);
            assert!(find(forms, id(0, local)).is_some(), "{local:#x}");
        }
    }

    #[test]
    fn two_marks_at_one_place_are_two_marks() {
        let one = marked(named(placed(0x10, 7, [1.0; 3]), "One"));
        let other = marked(named(placed(0x11, 7, [1.0; 3]), "Other"));
        let game = small_world(vec![(cell(0x20, Some([0, 0])), vec![one, other])]);
        assert_eq!(game.problems, []);
        assert_eq!(mark_of(&game, 0x10).unwrap().name.as_deref(), Some("One"));
        assert_eq!(mark_of(&game, 0x11).unwrap().name.as_deref(), Some("Other"));
    }
}
