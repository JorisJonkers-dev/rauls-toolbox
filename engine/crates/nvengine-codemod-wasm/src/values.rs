// SPDX-License-Identifier: GPL-3.0-only

//! The types of the interface, as `mod.wit` has them, and the way there from those of the host.
//!
//! Wasmtime compares them with what a component asks for when it is loaded, so one that was built
//! for another interface is refused there. A test compares them with `mod.wit` itself.
//!
//! The versions of the interface that run here differ in what a value is, and in nothing else that
//! these types hold. So there is a [`Crosses`] for each version, and the others are written once.

use nvdata_resolve::FormId;
use nvengine_codemod::{
    BadValue, Changed, Delivery, EventKind, Interface, KeptValue, RowKind, Ticket, form,
};
use nvsim_core::Answer;
use nvsim_script::Value;
use wasmtime::component::{ComponentType, Lift, Lower};

/// `value` in one version of the interface.
pub trait Crosses: ComponentType + Lift + Lower + Clone + 'static {
    /// The version.
    const INTERFACE: Interface;

    /// The value of the host as the program gets it.
    fn from_host(value: Value) -> Self;

    /// The value that a program handed in, as the host has it. Whether a form is there is for the host
    /// to see.
    fn into_host(self) -> Result<Value, BadValue>;

    /// The text, when it is one.
    fn text(&self) -> Option<&str>;

    /// The bytes that it takes when it crosses.
    fn size(&self) -> u64 {
        VALUE_BYTES + self.text().map_or(0, |text| text.len() as u64)
    }
}

/// `value` of the interface.
#[derive(Debug, Clone, PartialEq, ComponentType, Lift, Lower)]
#[component(variant)]
pub enum WitValue {
    #[component(name = "nothing")]
    Nothing,
    #[component(name = "int")]
    Int(i64),
    #[component(name = "float")]
    Float(f64),
    #[component(name = "text")]
    Text(String),
    #[component(name = "form")]
    Form(u64),
}

/// `value` of version 0.4, which had no forms.
#[derive(Debug, Clone, PartialEq, ComponentType, Lift, Lower)]
#[component(variant)]
pub enum OldValue {
    #[component(name = "nothing")]
    Nothing,
    #[component(name = "int")]
    Int(i64),
    #[component(name = "float")]
    Float(f64),
    #[component(name = "text")]
    Text(String),
}

/// `answer` of the interface.
#[derive(Debug, Clone, PartialEq, ComponentType, Lower)]
#[component(variant)]
pub enum WitAnswer {
    #[component(name = "applied")]
    Applied(WitApplied),
    #[component(name = "refused")]
    Refused(String),
    #[component(name = "dropped")]
    Dropped,
}

/// `applied` of the interface.
#[derive(Debug, Clone, PartialEq, ComponentType, Lower)]
#[component(record)]
pub struct WitApplied {
    #[component(name = "tick")]
    tick: u64,
    #[component(name = "created")]
    created: Option<u64>,
}

/// `event` of the interface.
#[derive(Debug, Clone, PartialEq, ComponentType, Lower)]
#[component(record)]
pub struct WitEvent<V> {
    #[component(name = "kind")]
    kind: u32,
    #[component(name = "tick")]
    tick: u64,
    #[component(name = "about")]
    about: Option<u64>,
    #[component(name = "values")]
    values: Vec<V>,
}

/// `row-change` of the interface.
#[derive(Debug, Clone, PartialEq, ComponentType, Lower)]
#[component(record)]
pub struct WitRowChange<V> {
    #[component(name = "kind")]
    kind: u32,
    #[component(name = "form")]
    form: u64,
    #[component(name = "added")]
    added: bool,
    #[component(name = "values")]
    values: Option<Vec<V>>,
}

/// `kept` of the interface.
#[derive(Debug, Clone, ComponentType, Lift, Lower)]
#[component(record)]
pub struct WitKept<V> {
    #[component(name = "name")]
    pub name: String,
    #[component(name = "about")]
    pub about: Option<u32>,
    #[component(name = "value")]
    pub value: V,
}

/// `delivery` of the interface.
#[derive(Debug, Clone, PartialEq, ComponentType, Lower)]
#[component(record)]
pub struct WitDelivery<V> {
    #[component(name = "tick")]
    tick: u64,
    #[component(name = "answers")]
    answers: Vec<(u64, WitAnswer)>,
    #[component(name = "events")]
    events: Vec<WitEvent<V>>,
    #[component(name = "changes")]
    changes: Vec<WitRowChange<V>>,
    #[component(name = "missing")]
    missing: bool,
    #[component(name = "more")]
    more: bool,
}

/// `reply` of the interface.
#[derive(Debug, Clone, ComponentType, Lower)]
#[component(variant)]
pub enum WitReply<V> {
    #[component(name = "value")]
    Value(V),
    #[component(name = "ticket")]
    Ticket(u64),
}

impl Crosses for WitValue {
    const INTERFACE: Interface = Interface::V0_5;

    fn from_host(value: Value) -> Self {
        match value {
            Value::Form(None) | Value::Nothing => Self::Nothing,
            Value::Int(int) => Self::Int(int),
            Value::Float(float) => Self::Float(float),
            Value::Text(text) => Self::Text(text),
            Value::Form(Some(form)) => Self::Form(form.as_u64()),
        }
    }

    fn into_host(self) -> Result<Value, BadValue> {
        Ok(match self {
            Self::Nothing => Value::Nothing,
            Self::Int(int) => Value::Int(int),
            Self::Float(float) => Value::Float(float),
            Self::Text(text) => Value::Text(text),
            Self::Form(number) => Value::Form(Some(form(number)?)),
        })
    }

    fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }
}

impl Crosses for OldValue {
    const INTERFACE: Interface = Interface::V0_4;

    fn from_host(value: Value) -> Self {
        match value {
            // That version has no forms, so a mod gets nothing in the place of one.
            Value::Form(_) | Value::Nothing => Self::Nothing,
            Value::Int(int) => Self::Int(int),
            Value::Float(float) => Self::Float(float),
            Value::Text(text) => Self::Text(text),
        }
    }

    fn into_host(self) -> Result<Value, BadValue> {
        Ok(match self {
            Self::Nothing => Value::Nothing,
            Self::Int(int) => Value::Int(int),
            Self::Float(float) => Value::Float(float),
            Self::Text(text) => Value::Text(text),
        })
    }

    fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }
}

impl<V: Crosses> From<&KeptValue> for WitKept<V> {
    fn from(kept: &KeptValue) -> Self {
        Self {
            name: kept.name.clone(),
            about: kept.about,
            value: V::from_host(kept.value.clone()),
        }
    }
}

impl<V: Crosses> TryFrom<WitKept<V>> for KeptValue {
    type Error = BadValue;

    fn try_from(kept: WitKept<V>) -> Result<Self, BadValue> {
        Ok(Self {
            name: kept.name,
            about: kept.about,
            value: kept.value.into_host()?,
        })
    }
}

/// The bytes that a value takes without its text.
const VALUE_BYTES: u64 = 16;

/// The bytes that a value with a name, an event, a row or an answer takes without its texts and
/// its values.
const ROW_BYTES: u64 = 32;

/// What values take when they cross.
pub fn size<V: Crosses>(values: &[V]) -> u64 {
    values.iter().map(V::size).sum()
}

impl<V: Crosses> WitKept<V> {
    pub fn size(&self) -> u64 {
        ROW_BYTES + self.name.len() as u64 + self.value.size()
    }
}

impl<V: Crosses> WitDelivery<V> {
    pub fn size(&self) -> u64 {
        let answers = self.answers.iter().map(|(_, became)| match became {
            WitAnswer::Refused(why) => why.len() as u64,
            _ => 0,
        });
        let events = self.events.iter().map(|event| size(&event.values));
        let changes = self.changes.iter();
        let changes = changes.map(|row| row.values.as_deref().map_or(0, size::<V>));
        let rows = answers.chain(events).chain(changes);
        rows.map(|bytes| ROW_BYTES + bytes).sum()
    }
}

/// Values for the other side.
pub fn across<V: Crosses>(values: &[Value]) -> Vec<V> {
    values.iter().cloned().map(V::from_host).collect()
}

fn answer(answer: &Answer) -> WitAnswer {
    match answer {
        Answer::Applied { tick, created } => WitAnswer::Applied(WitApplied {
            tick: tick.0,
            created: created.map(FormId::as_u64),
        }),
        Answer::Refused(refusal) => WitAnswer::Refused(refusal.to_string()),
        Answer::Dropped => WitAnswer::Dropped,
    }
}

impl<V: Crosses> From<&Delivery> for WitDelivery<V> {
    fn from(delivery: &Delivery) -> Self {
        let answers = delivery.answers.iter();
        let answers = answers.map(|(Ticket(ticket), became)| (*ticket, answer(became)));
        let events = delivery.events.iter().map(|record| {
            let EventKind(kind) = record.event.kind;
            WitEvent {
                kind,
                tick: record.tick.0,
                about: record.event.about.map(FormId::as_u64),
                values: across(&record.event.values),
            }
        });
        let changes = delivery.changes.iter().map(|row| {
            let RowKind(kind) = row.kind;
            WitRowChange {
                kind,
                form: row.form.as_u64(),
                added: matches!(row.change, Changed::Added(_)),
                values: match &row.change {
                    Changed::Added(values) | Changed::Changed(values) => Some(across(values)),
                    Changed::Removed => None,
                },
            }
        });
        Self {
            tick: delivery.tick.0,
            answers: answers.collect(),
            events: events.collect(),
            changes: changes.collect(),
            missing: delivery.missing,
            more: delivery.more,
        }
    }
}

#[cfg(test)]
mod tests {
    use nvengine_codemod::{Happened, RowChange};
    use nvsim_core::{EventRecord, EventSeq, Origin, Refusal, SystemId, Tick};

    use super::*;

    /// Two fields of one type are easy to mix up, and Wasmtime would not see it.
    #[test]
    fn a_delivery_has_everything_in_its_place() {
        let form = |number| FormId::from_u64(number).unwrap();
        let row = |kind, number, change| RowChange {
            kind: RowKind(kind),
            form: form(number),
            change,
        };
        let applied = Answer::Applied {
            tick: Tick(8),
            created: Some(form(21)),
        };
        let reason = "no room".to_owned();
        let refused = Refusal::Impossible { reason };
        let said = refused.to_string();
        let news = Delivery {
            tick: Tick(9),
            answers: vec![
                (Ticket(4), applied),
                (Ticket(5), Answer::Refused(refused)),
                (Ticket(6), Answer::Dropped),
            ],
            events: vec![EventRecord {
                tick: Tick(7),
                seq: EventSeq(70),
                cause: None,
                origin: Origin::System(SystemId("made-up")),
                event: Happened {
                    kind: EventKind(3),
                    about: Some(form(22)),
                    values: vec![Value::Int(1), Value::Form(Some(form(26)))],
                },
            }],
            changes: vec![
                row(1, 23, Changed::Added(vec![Value::Int(2)])),
                row(2, 24, Changed::Changed(vec![Value::Int(3)])),
                row(3, 25, Changed::Removed),
            ],
            missing: true,
            more: false,
        };
        let row = |kind, form, added, values| WitRowChange {
            kind,
            form,
            added,
            values,
        };
        let there = WitDelivery::from(&news);
        let applied = WitApplied {
            tick: 8,
            created: Some(21),
        };
        let expected = WitDelivery {
            tick: 9,
            answers: vec![
                (4, WitAnswer::Applied(applied)),
                (5, WitAnswer::Refused(said.clone())),
                (6, WitAnswer::Dropped),
            ],
            events: vec![WitEvent {
                kind: 3,
                tick: 7,
                about: Some(22),
                values: vec![WitValue::Int(1), WitValue::Form(26)],
            }],
            changes: vec![
                row(1, 23, true, Some(vec![WitValue::Int(2)])),
                row(2, 24, false, Some(vec![WitValue::Int(3)])),
                row(3, 25, false, None),
            ],
            missing: true,
            more: false,
        };
        assert_eq!(there, expected);
        let texts = said.len() as u64;
        // Next to the numbers of the forms a mod of the version before got nothing in their place.
        let before = WitDelivery::<OldValue>::from(&news);
        assert_eq!(before.events[0].about, Some(22));
        assert_eq!(
            before.events[0].values,
            [OldValue::Int(1), OldValue::Nothing]
        );
        assert_eq!(there.size(), 7 * ROW_BYTES + 4 * VALUE_BYTES + texts);
    }
}
