// SPDX-License-Identifier: GPL-3.0-only

//! A region: which weathers it has, and what is heard in them.

use nvdata_resolve::FormId;
use nvsim_core::{
    ChangeableForm, Form, FormError, FormKind, FormKinds, FormRecord, HashState, StateHash,
};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::Chance;
use crate::record::{byte, form_in, fraction, items, whole};
use crate::walk::{self, Walk, Walker, list, mark, maybe};

/// The weathers of a region: claim C10 of `specs/weather/weather-climate-and-day.md`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegionWeathers {
    /// Of several regions the one with the highest priority counts.
    pub priority: u8,
    /// Whether it overrides. What that means is a `[hypothesis]`: claim C12 there.
    pub overrides: bool,
    /// The weathers.
    pub all: Vec<Chance>,
}

/// A sound that is heard in a region.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionSound {
    /// The sound.
    pub sound: FormId,
    /// In weathers of which class it is heard, as the bits of [`Class`](super::weather::Class).
    pub classes: u8,
    /// How often it is heard, as the record has it.
    pub chance: f32,
}

impl Default for RegionSound {
    fn default() -> Self {
        Self {
            sound: FormId::MAX,
            classes: 0,
            chance: 0.0,
        }
    }
}

/// What a plugin says about a region, or a script that changed it. What it says of grass, music and the map is not here.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Region {
    /// Its weathers. A region without this part says nothing about the weather.
    pub weathers: Option<RegionWeathers>,
    /// Its sounds.
    pub sounds: Vec<RegionSound>,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add_changeable::<Region>();
}

/// The head of a part of a region: what the part is about, whether it overrides, and its priority.
const HEAD: [u8; 4] = *b"RDAT";
/// The number of the part for weathers.
const ABOUT_WEATHER: i64 = 3;
const SOUNDS: [u8; 4] = *b"RDSD";
/// The bit of a part that overrides.
const OVERRIDES: u8 = 1;

impl Form for Region {
    const KIND: FormKind = FormKind::new(*b"REGN");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let mut weathers = None;
        for part in record.subrecords().iter().filter(|part| part.sig == HEAD) {
            let head = record.decode(part)?;
            if whole(HEAD, &head, "type")? == ABOUT_WEATHER && weathers.is_none() {
                weathers = Some(RegionWeathers {
                    priority: byte(HEAD, &head, "priority")?,
                    overrides: byte(HEAD, &head, "flags")? & OVERRIDES != 0,
                    all: Chance::list_of(record, *b"RDWT")?,
                });
            }
        }
        let mut sounds = Vec::new();
        for value in items(record.value(SOUNDS)?) {
            if let Some(sound) = form_in(record, SOUNDS, &value, "sound")? {
                let classes = whole(SOUNDS, &value, "flags")? & 0xF;
                sounds.push(RegionSound {
                    sound,
                    classes: u8::try_from(classes).unwrap_or_default(),
                    chance: fraction(SOUNDS, &value, "chance")?,
                });
            }
        }
        Ok(Self { weathers, sounds })
    }
}

impl Walk for Region {
    fn walk(&mut self, by: &mut dyn Walker) {
        maybe(
            by,
            &mut self.weathers,
            RegionWeathers::default,
            |by, part| {
                by.byte(&mut part.priority);
                mark(by, &mut part.overrides);
                Chance::walk(by, &mut part.all);
            },
        );
        list(by, &mut self.sounds, |by, one| {
            by.form(&mut one.sound);
            by.byte(&mut one.classes);
            by.fraction(&mut one.chance);
        });
    }
}

impl HashState for Region {
    fn hash_state(&self, hash: &mut StateHash) {
        walk::hash(self, hash);
    }
}

impl ChangeableForm for Region {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        walk::write(self, *keys, out)
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        walk::read(input, *keys)
    }
}
