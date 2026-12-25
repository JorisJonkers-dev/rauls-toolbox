// SPDX-License-Identifier: GPL-3.0-only

//! What a placed reference says to those who walk: where a door leads, and which marker comes after a marker.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};
use nvsim_world::Position;

use crate::lines::turned;
use crate::numbers::LONGEST_WAIT;

const LINK: [u8; 4] = *b"XLKR";
const TELEPORT: [u8; 4] = *b"XTEL";
const LOCK: [u8; 4] = *b"XLOC";
const PLACE: [u8; 4] = *b"DATA";
const IDLE_TIME: [u8; 4] = *b"XPRD";

/// What a plugin says about one placed reference, beside what `nvsim-world` keeps of it. `KIND` is the type of its record
/// as a number, because Rust takes no text there.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed<const KIND: u32> {
    /// Its linked reference, of which there is at most one: `[documented]`, claim C13 of
    /// `specs/actors/tasks-of-a-person.md`. On a person it is a marker of the patrol, on a marker the next one.
    pub link: Option<FormId>,
    /// Where it leads, when it is a door to another cell. A reference is that seldom, and there are very many of them, so
    /// it does not lie in the form itself.
    pub door: Option<Box<Door>>,
    /// How somebody waits here on a patrol. Without it he goes through without a stop.
    pub wait: Option<Wait>,
}

/// How somebody waits at a marker: `[documented]`, claim C25 of `specs/actors/tasks-of-a-person.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wait {
    /// For how many ticks.
    pub ticks: u32,
    /// Which way he is turned, like the marker, in steps of which a whole turn has 65,536.
    pub turn: u16,
}

/// A door to another cell: `[documented]`, claim C18 of `specs/world/ground-for-paths.md`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Door {
    /// Where it stands.
    pub at: Position,
    /// The door on the other side.
    pub other: FormId,
    /// Where somebody arrives. It counts in the space of the other door.
    pub to: Position,
    /// How he is turned then, in steps of which a whole turn has 65,536.
    pub turn: u16,
    /// Whether it has a lock that is closed.
    pub is_locked: bool,
}

/// A door, a marker or any other thing.
pub type Thing = Placed<{ u32::from_be_bytes(*b"REFR") }>;

/// A person whom a plugin puts into the world.
pub type Human = Placed<{ u32::from_be_bytes(*b"ACHR") }>;

/// A creature that a plugin puts into the world.
pub type Creature = Placed<{ u32::from_be_bytes(*b"ACRE") }>;

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Thing>();
    kinds.add::<Human>();
    kinds.add::<Creature>();
}

impl<const KIND: u32> Form for Placed<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let link = record.value(LINK)?;
        let link = link.map(|link| record.form_id(LINK, &link)).transpose()?;
        let door = record.value(TELEPORT)?;
        let door = door.map(|to| door_of(record, &to)).transpose()?;
        let wait = record.value(IDLE_TIME)?;
        let wait = wait.map(|seconds| wait_of(record, &seconds)).transpose()?;
        Ok(Self {
            link: link.flatten(),
            door: door.flatten().map(Box::new),
            wait: wait.flatten(),
        })
    }
}

/// The door of a record with this teleport. Nothing when it names no other door.
fn door_of(record: &FormRecord<'_>, teleport: &Value) -> Result<Option<Door>, FormError> {
    let other = teleport.field("door");
    let other = other.map(|other| record.form_id(TELEPORT, other));
    let Some(other) = other.transpose()?.flatten() else {
        return Ok(None);
    };
    let to = teleport.field("pos_rot");
    let lock = record.value(LOCK)?;
    let level = lock.as_ref().and_then(|lock| lock.field("level"));
    Ok(Some(Door {
        at: position(PLACE, Some(&record.need(PLACE)?))?,
        other,
        to: position(TELEPORT, to)?,
        turn: turned(number(to, "rotation_radians", "z")),
        is_locked: level.is_some_and(|level| *level != Value::Unsigned(0)),
    }))
}

/// How somebody waits at a marker with this idle time. Nothing when it is no time.
fn wait_of(record: &FormRecord<'_>, seconds: &Value) -> Result<Option<Wait>, FormError> {
    let Value::Float32(seconds) = seconds else {
        return Ok(None);
    };
    let ticks = (f64::from(*seconds) * 60.0).clamp(0.0, LONGEST_WAIT.into());
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is between the two, and what is no number is 0"
    )]
    let ticks = ticks as u32;
    let place = record.value(PLACE)?.filter(|_| ticks > 0);
    Ok(place.map(|place| Wait {
        ticks,
        turn: turned(number(Some(&place), "rotation_radians", "z")),
    }))
}

/// The position of a value that has one and the angles beside it.
fn position(name: [u8; 4], place: Option<&Value>) -> Result<Position, FormError> {
    let xyz = ["x", "y", "z"].map(|axis| number(place, "position", axis));
    Position::new(xyz).map_err(|error| FormError::Value {
        subrecord: name,
        reason: error.to_string(),
    })
}

/// A number of a place, which has a group of three for the position and one for the angles.
fn number(place: Option<&Value>, group: &str, axis: &str) -> f32 {
    let found = place.and_then(|place| place.field(group)?.field(axis));
    match found {
        Some(Value::Float32(number)) => *number,
        _ => f32::NAN,
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::{id, placed};

    use super::*;
    use crate::made::people::waits;
    use crate::made::teleport;
    use crate::testing::{problems, table};

    #[test]
    fn a_thing_names_the_next_marker_and_a_door_names_where_it_leads() {
        let link = |record: RecordSpec, to: u32| record.sub(b"XLKR", &to.to_le_bytes());
        let door = teleport(placed(0x33, 7, [1.0, 2.0, 3.0]), 0x34, [9.0, 8.0, 7.0], 1.5);
        let lock = |level| {
            door.clone()
                .sub(b"XLOC", &[&[level][..], &[0; 11]].concat())
        };
        let mut locked = [lock(0), lock(50)];
        locked[0].form_id = 0x35;
        locked[1].form_id = 0x36;
        let [open, closed] = locked;
        let records = [
            link(placed(0x31, 7, [0.0; 3]), 0x32),
            link(placed(0x32, 7, [0.0; 3]), 0),
            door.clone(),
            open,
            closed,
        ];
        let (table, problems) = table(&records);
        assert_eq!(problems, [""; 0]);
        let thing = |local| table.get::<Thing>(id(0, local)).unwrap();
        assert_eq!(
            [0x31, 0x32].map(|local| thing(local).link),
            [Some(id(0, 0x32)), None]
        );
        let expected = Door {
            at: Position::new([1.0, 2.0, 3.0]).unwrap(),
            other: id(0, 0x34),
            to: Position::new([9.0, 8.0, 7.0]).unwrap(),
            turn: 15_646,
            is_locked: false,
        };
        assert_eq!(thing(0x33).door, Some(Box::new(expected)));
        let is_locked = |local| thing(local).door.as_ref().unwrap().is_locked;
        assert_eq!([0x35, 0x36].map(is_locked), [false, true]);
        assert_eq!(thing(0x31).door, None);
    }

    #[test]
    fn a_door_to_no_door_is_none_and_one_that_leads_to_no_place_is_a_problem() {
        let nowhere = teleport(placed(0x33, 7, [0.0; 3]), 0, [0.0; 3], 0.0);
        let (table, said) = table(&[nowhere]);
        assert_eq!(said, [""; 0]);
        assert_eq!(table.get::<Thing>(id(0, 0x33)).unwrap().door, None);
        let odd = teleport(placed(0x33, 7, [0.0; 3]), 0x34, [f32::NAN, 0.0, 0.0], 0.0);
        let said = problems(&[odd]);
        assert!(said[0].contains("XTEL (NaN, 0, 0) is not"), "{said:?}");
    }

    #[test]
    fn a_marker_says_how_long_to_wait_and_which_way_to_look() {
        let marker = |local, seconds| waits(placed(local, 7, [0.0; 3]), seconds);
        let times = [2.5, 0.0, -3.0, f32::NAN, 1e9];
        let records: Vec<_> = (0x30..)
            .zip(times)
            .map(|(id, time)| marker(id, time))
            .collect();
        let (table, problems) = table(&records);
        assert_eq!(problems, [""; 0]);
        let wait = |local| table.get::<Thing>(id(0, local)).unwrap().wait;
        // The test kit turns everything by an eighth of a radian.
        let turn = 1304;
        assert_eq!(wait(0x30), Some(Wait { ticks: 150, turn }));
        assert_eq!([0x31, 0x32, 0x33].map(wait), [None; 3]);
        let ticks = LONGEST_WAIT;
        assert_eq!(wait(0x34), Some(Wait { ticks, turn }));
    }

    #[test]
    fn a_person_and_a_creature_name_a_marker_too() {
        let of = |sig, id| RecordSpec::new(sig, id).sub(b"XLKR", &[0x32, 0, 0, 0]);
        let (table, problems) = table(&[of(b"ACHR", 0x40), of(b"ACRE", 0x41)]);
        assert_eq!(problems, [""; 0]);
        let human = table.get::<Human>(id(0, 0x40)).unwrap().link;
        let creature = table.get::<Creature>(id(0, 0x41)).unwrap().link;
        assert_eq!([human, creature], [Some(id(0, 0x32)); 2]);
    }
}
