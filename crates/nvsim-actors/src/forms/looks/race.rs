// SPDX-License-Identifier: GPL-3.0-only

//! The files that a race gives to everybody of it.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormRecord};

use super::Face;
use super::read::{marks, model_of, number, texture_of};

const DATA: [u8; 4] = *b"DATA";
const HEADS: [u8; 4] = *b"NAM0";
const BODIES: [u8; 4] = *b"NAM1";
const MEN: [u8; 4] = *b"MNAM";
const WOMEN: [u8; 4] = *b"FNAM";
const PART: [u8; 4] = *b"INDX";
const MODEL: [u8; 4] = *b"MODL";
const TEXTURE: [u8; 4] = *b"ICON";

/// The mark of a race of children.
const CHILD: u64 = 4;

/// The number of the part of a body that is no part but the file that shades the skin.
const SHADES: usize = 3;

/// The parts of a head, in the order of the numbers that a race gives them `[documented]`: claim C3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)]
pub enum HeadSlot {
    Head,
    Ears,
    Mouth,
    LowerTeeth,
    UpperTeeth,
    Tongue,
    LeftEye,
    RightEye,
}

impl HeadSlot {
    const ALL: [Self; 8] = [
        Self::Head,
        Self::Ears,
        Self::Mouth,
        Self::LowerTeeth,
        Self::UpperTeeth,
        Self::Tongue,
        Self::LeftEye,
        Self::RightEye,
    ];

    /// Whether it is one of the two that show the texture of somebody's eyes.
    #[must_use]
    pub const fn is_eye(self) -> bool {
        matches!(self, Self::LeftEye | Self::RightEye)
    }
}

/// The files of one part of a body or a head.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PartFiles {
    /// The model.
    pub model: Option<Arc<str>>,
    /// The texture that it has instead of the one in the model.
    pub texture: Option<Arc<str>>,
}

/// The body and the head of one sex of a race.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RaceParts {
    /// The parts of the head.
    pub head: BTreeMap<HeadSlot, PartFiles>,
    /// The body without its hands.
    pub body: PartFiles,
    /// The left and the right hand.
    pub hands: [PartFiles; 2],
    /// The file that shades the skin of the body as the face is shaded. `[hypothesis]`, claim C9.
    pub shades: Option<Arc<str>>,
    /// The usual face.
    pub face: Face,
    /// How tall they are, where 1 is usual.
    pub height: f32,
}

/// What the record of a race (`RACE`) says of the look of its people.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RaceLook {
    /// Men and women.
    parts: [RaceParts; 2],
    /// Its people are children: claim C3.
    pub is_child: bool,
}

impl RaceLook {
    /// The files of one sex.
    #[must_use]
    pub fn of(&self, is_female: bool) -> &RaceParts {
        &self.parts[usize::from(is_female)]
    }
}

/// What the parts are of that the reader comes by. The record has few names for its subrecords, and what one means depends
/// on the markers before it.
#[derive(Clone, Copy, PartialEq)]
enum Among {
    Nothing,
    Heads,
    Bodies,
}

impl Form for RaceLook {
    const KIND: FormKind = FormKind::new(*b"RACE");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let mut both = <[RaceParts; 2]>::default();
        let data = record.value(DATA)?;
        for (parts, name) in both.iter_mut().zip(["male_height", "female_height"]) {
            let height = number(data.as_ref().and_then(|data| data.field(name)));
            parts.height = height.filter(|height| *height > 0.0).unwrap_or(1.0);
        }
        let is_child = marks(data.as_ref().and_then(|data| data.field("flags"))) & CHILD != 0;
        let (mut among, mut sex, mut part) = (Among::Nothing, 0, None);
        for subrecord in record.subrecords() {
            let parts = &mut both[sex];
            match subrecord.sig {
                HEADS => (among, sex, part) = (Among::Heads, 0, None),
                BODIES => (among, sex, part) = (Among::Bodies, 0, None),
                MEN => (sex, part) = (0, None),
                WOMEN => (sex, part) = (1, None),
                PART => {
                    part = match record.decode(subrecord)? {
                        Value::Unsigned(number) => usize::try_from(number).ok(),
                        _ => None,
                    }
                }
                MODEL => {
                    let model = model_of(Some(&record.decode(subrecord)?));
                    if among == Among::Bodies && part == Some(SHADES) {
                        parts.shades = model;
                    } else if let Some(files) = parts.part(among, part) {
                        files.model = model;
                    }
                }
                TEXTURE => {
                    let texture = texture_of(Some(&record.decode(subrecord)?));
                    if let Some(files) = parts.part(among, part) {
                        files.texture = texture;
                    }
                }
                name if Face::has(name) => parts.face.take(name, &record.decode(subrecord)?),
                _ => {}
            }
        }
        Ok(Self {
            parts: both,
            is_child,
        })
    }
}

impl RaceParts {
    /// The files of the part with this number.
    fn part(&mut self, among: Among, number: Option<usize>) -> Option<&mut PartFiles> {
        let number = number?;
        match (among, number) {
            (Among::Heads, _) => Some(self.head.entry(*HeadSlot::ALL.get(number)?).or_default()),
            (Among::Bodies, 0) => Some(&mut self.body),
            (Among::Bodies, 1 | 2) => Some(&mut self.hands[number - 1]),
            _ => None,
        }
    }
}
