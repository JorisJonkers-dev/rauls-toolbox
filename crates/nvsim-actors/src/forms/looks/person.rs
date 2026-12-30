// SPDX-License-Identifier: GPL-3.0-only

//! The look in the record of a person.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormRecord};

use super::Face;
use super::read::{form, forms, found, marks, model, number};

const MARKS: [u8; 4] = *b"ACBS";
const MODEL: [u8; 4] = *b"MODL";
const TEMPLATE: [u8; 4] = *b"TPLT";
const RACE: [u8; 4] = *b"RNAM";
const HAIR: [u8; 4] = *b"HNAM";
const HAIR_COLOUR: [u8; 4] = *b"HCLR";
const EYES: [u8; 4] = *b"ENAM";
const HEAD_PART: [u8; 4] = *b"PNAM";
const THING: [u8; 4] = *b"CNTO";
const HEIGHT: [u8; 4] = *b"NAM6";

/// The first mark of a person: a woman.
const FEMALE: u64 = 1;

/// What the record of a person (`NPC_`) says of their look. Which subrecord holds what is `[documented]`: claim C1.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PersonLook {
    /// A woman has the second set of files of a race and of a garment.
    pub is_female: bool,
    /// The skeleton. That the model of the record is one is a `[hypothesis]`, claim C2.
    pub skeleton: Option<Arc<str>>,
    /// Where the body and the head come from.
    pub race: Option<FormId>,
    /// The hair. Somebody without one is bald.
    pub hair: Option<FormId>,
    /// Red, green and blue, as a texture stores them.
    pub hair_colour: Option<[u8; 3]>,
    /// The eyes.
    pub eyes: Option<FormId>,
    /// A beard, brows and the like, in the order of the record.
    pub head_parts: Vec<FormId>,
    /// The face, beside that of the race.
    pub face: Face,
    /// How tall they are, where 1 is usual.
    pub height: Option<f32>,
    /// What they start with, which can be levelled lists.
    pub(super) things: Vec<FormId>,
    /// Whose look they have instead, by the marks beside it.
    pub(super) template: Option<FormId>,
    pub(super) takes: u64,
}

impl Form for PersonLook {
    const KIND: FormKind = FormKind::new(*b"NPC_");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let configuration = record.value(MARKS)?;
        let field = |name| marks(configuration.as_ref().and_then(|value| value.field(name)));
        let (mut face, mut things) = (Face::default(), Vec::new());
        for subrecord in record.subrecords() {
            match subrecord.sig {
                THING => {
                    let entry = record.decode(subrecord)?;
                    let thing = entry.field("item");
                    things.extend(thing.and_then(|thing| found(record, THING, thing)));
                }
                name if Face::has(name) => face.take(name, &record.decode(subrecord)?),
                _ => {}
            }
        }
        Ok(Self {
            is_female: field("flags") & FEMALE != 0,
            skeleton: model(record, MODEL)?,
            race: form(record, RACE)?,
            hair: form(record, HAIR)?,
            hair_colour: record.value(HAIR_COLOUR)?.as_ref().and_then(colour),
            eyes: form(record, EYES)?,
            head_parts: forms(record, HEAD_PART)?,
            face,
            height: number(record.value(HEIGHT)?.as_ref()).filter(|height| *height > 0.0),
            things,
            template: form(record, TEMPLATE)?,
            takes: field("template_flags"),
        })
    }
}

fn colour(value: &Value) -> Option<[u8; 3]> {
    let part = |name| match value.field(name) {
        Some(Value::Unsigned(part)) => u8::try_from(*part).ok(),
        _ => None,
    };
    Some([part("red")?, part("green")?, part("blue")?])
}
