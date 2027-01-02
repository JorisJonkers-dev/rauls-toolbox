// SPDX-License-Identifier: GPL-3.0-only

//! Something that a person does, as a plugin has it.

use nvdata_records::Value;
use nvsim_conditions::Condition;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::named::form;
use crate::schedule::Schedule;
use crate::task::{Kind, Near, Place, Task};

const GENERAL: [u8; 4] = *b"PKDT";
const SCHEDULE: [u8; 4] = *b"PSDT";
const PLACE: [u8; 4] = *b"PLDT";

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Task>();
}

/// The claims are C8 to C14 of `specs/actors/tasks-of-a-person.md`, and the fields those of the layout of `PACK` in
/// `nvdata-records`.
///
/// Read and not used yet are the marks of a task (C15 to C18), its targets (C12), its second place, and the mark for a
/// patrol that repeats (C26). A task to eat, to sleep or to use something is done only at a piece of furniture, as
/// claims C32 and C33 of the spec say; the decision is in `decide`.
impl Form for Task {
    const KIND: FormKind = FormKind::new(*b"PACK");

    /// A task without a schedule is for any time, and one without a place is done where the person is. Neither is known of
    /// the game.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let kind = number(record.need(GENERAL)?.field("type"));
        let schedule = record.value(SCHEDULE)?;
        Ok(Self {
            kind: match kind {
                3 => Kind::Eat,
                4 => Kind::Sleep,
                5 => Kind::Wander,
                6 => Kind::Travel,
                8 => Kind::UseItemAt,
                13 => Kind::Patrol,
                other => Kind::Other(u8::try_from(other).unwrap_or(u8::MAX)),
            },
            schedule: schedule.map_or(Schedule::ALWAYS, |value| schedule_of(&value)),
            conditions: Condition::all(record)?,
            place: place(record)?,
        })
    }
}

fn schedule_of(value: &Value) -> Schedule {
    // The layout says that each of them has 8 bits.
    let small = |name| i8::try_from(number(value.field(name))).unwrap_or(-1);
    let hours = number(value.field("duration_hours"));
    Schedule {
        month: small("month"),
        weekday: small("day_of_week"),
        date: small("date"),
        hour: small("time"),
        hours: u32::try_from(hours).unwrap_or(u32::MAX),
    }
}

fn place(record: &FormRecord<'_>) -> Result<Place, FormError> {
    let Some(value) = record.value(PLACE)? else {
        let (near, radius) = (Near::Here, 0.0);
        return Ok(Place { near, radius });
    };
    let kind = number(value.field("type"));
    let named = || {
        let raw = u32::try_from(number(value.field("location_raw"))).unwrap_or_default();
        form(record, PLACE, raw.to_le_bytes())
    };
    let near = match kind {
        0 => named()?.map(Near::Reference),
        1 => named()?.map(Near::Cell),
        2 => Some(Near::Here),
        3 => Some(Near::Home),
        6 => Some(Near::Linked),
        _ => None,
    };
    // Nobody wanders further than an `i16` says, and every one of them is an `f32`.
    let radius = number(value.field("radius")).clamp(0, i16::MAX.into());
    Ok(Place {
        near: near.unwrap_or(Near::Other(kind)),
        radius: i16::try_from(radius).unwrap_or_default().into(),
    })
}

/// A field that is a whole number. One that is not there is 0.
fn number(field: Option<&Value>) -> i64 {
    match field {
        Some(Value::Unsigned(number)) => i64::try_from(*number).unwrap_or(i64::MAX),
        Some(Value::Signed(raw) | Value::Enum { raw, .. }) => *raw,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use nvsim_testkit::id;

    use super::*;
    use crate::made::people::{TaskSpec, condition};
    use crate::testing::{problems, table};

    #[test]
    fn a_record_says_what_to_do_when_and_where() {
        let spec = TaskSpec {
            kind: 13,
            schedule: [-1, 9, 0, 22],
            hours: 8,
            place: Some((6, 0, 300)),
        };
        let record = spec.record(0x20).sub(b"CTDA", &condition(7, 1.0));
        let (table, problems) = table(&[record]);
        assert_eq!(problems, [""; 0]);
        let task = table.get::<Task>(id(0, 0x20)).unwrap();
        assert_eq!(task.kind, Kind::Patrol);
        let schedule = Schedule {
            month: -1,
            weekday: 9,
            date: 0,
            hour: 22,
            hours: 8,
        };
        assert_eq!(task.schedule, schedule);
        let (near, radius) = (Near::Linked, 300.0);
        assert_eq!(task.place, Place { near, radius });
        assert_eq!(task.conditions[0].function, 7);
    }

    #[test]
    fn every_kind_of_task_and_of_place_is_told_apart() {
        let task = |kind, place| {
            let spec = TaskSpec {
                kind,
                place,
                ..TaskSpec::default()
            };
            let (table, _) = table(&[spec.record(0x20)]);
            table.get::<Task>(id(0, 0x20)).unwrap().clone()
        };
        let kinds = [3, 4, 5, 6, 8, 13, 12, 0].map(|kind| task(kind, None).kind);
        let expected = [
            Kind::Eat,
            Kind::Sleep,
            Kind::Wander,
            Kind::Travel,
            Kind::UseItemAt,
            Kind::Patrol,
        ];
        assert_eq!(kinds[..6], expected);
        assert_eq!(kinds[6..], [Kind::Other(12), Kind::Other(0)]);
        let near = |kind| task(6, Some((kind, 0x77, 0))).place.near;
        assert_eq!(
            [0, 1, 2, 3, 6].map(near),
            [
                Near::Reference(id(0, 0x77)),
                Near::Cell(id(0, 0x77)),
                Near::Here,
                Near::Home,
                Near::Linked,
            ]
        );
        assert_eq!([4, 5, 7, -1].map(near), [4, 5, 7, -1].map(Near::Other));
        let radius = |radius| task(6, Some((2, 0, radius))).place.radius;
        assert_eq!(
            [-5, 0, 256, i32::MAX].map(radius),
            [0.0, 0.0, 256.0, 32_767.0]
        );
        // A place that names nothing cannot be found.
        assert_eq!(task(6, Some((0, 0, 0))).place.near, Near::Other(0));
    }

    #[test]
    fn a_task_without_a_schedule_and_a_place_is_always_and_here() {
        let mut record = TaskSpec::default().record(0x20);
        record.subs.retain(|sub| sub.sig == GENERAL);
        let (table, _) = table(&[record.clone()]);
        let task = table.get::<Task>(id(0, 0x20)).unwrap();
        assert_eq!(
            (task.schedule, task.place.near),
            (Schedule::ALWAYS, Near::Here)
        );
        record.subs.clear();
        let said = problems(&[record]);
        assert!(said[0].contains("it has no PKDT"), "{said:?}");
    }

    #[test]
    fn a_task_at_a_place_of_a_plugin_that_is_not_there_is_left_out() {
        let spec = TaskSpec {
            place: Some((0, 0x0700_0001, 0)),
            ..TaskSpec::default()
        };
        let said = problems(&[spec.record(0x20)]);
        assert!(said[0].contains("PLDT"), "{said:?}");
    }
}
