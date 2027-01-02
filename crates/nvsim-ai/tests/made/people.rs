// SPDX-License-Identifier: GPL-3.0-only

//! People with their tasks and markers, as records.

use nvdata_testkit::plugin_file::RecordSpec;

/// A task. Without anything it is a journey that is always due and leads nowhere.
#[derive(Debug, Clone, Copy)]
pub struct TaskSpec {
    pub kind: u8,
    /// The month, the day of the week, the date and the hour.
    pub schedule: [i8; 4],
    pub hours: u32,
    /// The kind of the place, what it names, and its radius.
    pub place: Option<(i32, u32, i32)>,
}

pub const EAT: u8 = 3;
pub const SLEEP: u8 = 4;
pub const WANDER: u8 = 5;
pub const TRAVEL: u8 = 6;
pub const USE_ITEM_AT: u8 = 8;
pub const PATROL: u8 = 13;

impl Default for TaskSpec {
    fn default() -> Self {
        Self {
            kind: TRAVEL,
            schedule: [-1, -1, 0, -1],
            hours: 0,
            place: None,
        }
    }
}

impl TaskSpec {
    pub fn new(kind: u8, place: (i32, u32, i32)) -> Self {
        Self {
            kind,
            place: Some(place),
            ..Self::default()
        }
    }

    /// The same from this hour, for so many hours.
    pub fn from(self, hour: i8, hours: u32) -> Self {
        let [month, weekday, date, _] = self.schedule;
        Self {
            schedule: [month, weekday, date, hour],
            hours,
            ..self
        }
    }

    pub fn record(&self, form_id: u32) -> RecordSpec {
        let schedule = self.schedule.map(i8::cast_unsigned);
        let schedule = [&schedule[..], &self.hours.to_le_bytes()].concat();
        let record = RecordSpec::new(b"PACK", form_id)
            .sub(b"PKDT", &[0, 0, 0, 0, self.kind, 0, 0, 0, 0, 0, 0, 0])
            .sub(b"PSDT", &schedule);
        match self.place {
            Some((kind, named, radius)) => {
                let place = [
                    kind.to_le_bytes(),
                    named.to_le_bytes(),
                    radius.to_le_bytes(),
                ];
                record.sub(b"PLDT", &place.concat())
            }
            None => record,
        }
    }
}

/// A condition that holds when this function gives that number.
pub fn condition(function: u16, number: f32) -> Vec<u8> {
    let mut bytes = vec![0; 28];
    bytes[4..8].copy_from_slice(&number.to_le_bytes());
    bytes[8..10].copy_from_slice(&function.to_le_bytes());
    bytes
}

/// The record of a piece of furniture. Bit 31 says that people lie on it, and the lowest ones switch its marks on.
pub fn furniture(form_id: u32, marks: u32) -> RecordSpec {
    RecordSpec::new(b"FURN", form_id).sub(b"MNAM", &marks.to_le_bytes())
}

/// An animation that somebody plays by himself, or a group of them: in which group it is, what comes before it there, and
/// its path.
pub fn idle(form_id: u32, parent: Option<u32>, previous: Option<u32>, path: &str) -> RecordSpec {
    let place = [parent, previous].map(|id| id.unwrap_or_default().to_le_bytes());
    RecordSpec::new(b"IDLE", form_id)
        .sub(b"MODL", &[path.as_bytes(), b"\0"].concat())
        .sub(b"ANAM", &place.concat())
}

/// The record of a person with these tasks.
pub fn person(form_id: u32, tasks: &[u32]) -> RecordSpec {
    let record = RecordSpec::new(b"NPC_", form_id);
    tasks
        .iter()
        .fold(record, |it, task| it.sub(b"PKID", &task.to_le_bytes()))
}

/// The person with a template and these marks of what he takes from it.
pub fn with_template(record: RecordSpec, template: u32, marks: u16) -> RecordSpec {
    let mut general = [0; 24];
    general[22..].copy_from_slice(&marks.to_le_bytes());
    let record = record.sub(b"ACBS", &general);
    record.sub(b"TPLT", &template.to_le_bytes())
}

/// The placed thing, linked to another one.
pub fn linked(record: RecordSpec, to: u32) -> RecordSpec {
    record.sub(b"XLKR", &to.to_le_bytes())
}

/// The placed marker, at which somebody waits for so many seconds.
pub fn waits(record: RecordSpec, seconds: f32) -> RecordSpec {
    record.sub(b"XPRD", &seconds.to_le_bytes())
}
