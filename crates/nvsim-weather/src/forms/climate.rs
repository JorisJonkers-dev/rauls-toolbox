// SPDX-License-Identifier: GPL-3.0-only

//! A climate: which weathers it has, when the sun rises and sets, and its moons.

use std::sync::Arc;

use nvsim_core::{
    ChangeableForm, Form, FormError, FormKind, FormKinds, FormRecord, HashState, StateHash,
};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::Chance;
use crate::record::{byte, path};
use crate::walk::{self, Walk, Walker, maybe_text};

/// What a plugin says about a climate, or a script that changed it. The claims are C6 to C9 of
/// `specs/weather/weather-climate-and-day.md`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Climate {
    /// Its weathers.
    pub weathers: Vec<Chance>,
    /// The path of the picture of the sun, as the record has it.
    pub sun: Option<Arc<str>>,
    /// The path of the picture of its glare.
    pub glare: Option<Arc<str>>,
    /// The path of the model of the night sky.
    pub night_sky: Option<Arc<str>>,
    /// When the sun begins to rise, has risen, begins to set and has set, each in minutes since midnight.
    pub sun_times: [u32; 4],
    /// How often its weather changes. See [`Climate::hours_of_a_weather`].
    pub volatility: u8,
    /// Which moons there are: 1 for Masser and 2 for Secunda.
    pub moons: u8,
    /// How many days a phase of the moons lasts.
    pub days_of_a_phase: u8,
}

impl Climate {
    /// How many minutes one step of a time in the record is: claim C8 there, a `[hypothesis]`.
    const STEP: u32 = 10;

    /// After how many whole hours a new weather is drawn: 24 for the volatility 0, 1 for 255, and evenly between them.
    /// `[hypothesis]`: claim C16 there.
    #[must_use]
    pub fn hours_of_a_weather(&self) -> u64 {
        24 - (u64::from(self.volatility) * 23 + 127) / 255
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add_changeable::<Climate>();
}

const TIMES: [u8; 4] = *b"TNAM";

impl Form for Climate {
    const KIND: FormKind = FormKind::new(*b"CLMT");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let times = record.need(TIMES)?;
        let number = |field| byte(TIMES, &times, field);
        let time = |field| number(field).map(|steps| u32::from(steps) * Self::STEP);
        // The two highest bits are the moons and the others the days: claim C9.
        let moons = number("moons_phase_length")?;
        Ok(Self {
            weathers: Chance::list_of(record, *b"WLST")?,
            sun: path(record, *b"FNAM")?,
            glare: path(record, *b"GNAM")?,
            night_sky: path(record, *b"MODL")?,
            sun_times: [
                time("sunrise_begin")?,
                time("sunrise_end")?,
                time("sunset_begin")?,
                time("sunset_end")?,
            ],
            volatility: number("volatility")?,
            moons: moons >> 6,
            days_of_a_phase: moons & 0x3F,
        })
    }
}

impl Walk for Climate {
    fn walk(&mut self, by: &mut dyn Walker) {
        Chance::walk(by, &mut self.weathers);
        for path in [&mut self.sun, &mut self.glare, &mut self.night_sky] {
            maybe_text(by, path);
        }
        for time in &mut self.sun_times {
            by.number(time);
        }
        for number in [
            &mut self.volatility,
            &mut self.moons,
            &mut self.days_of_a_phase,
        ] {
            by.byte(number);
        }
    }
}

impl HashState for Climate {
    fn hash_state(&self, hash: &mut StateHash) {
        walk::hash(self, hash);
    }
}

impl ChangeableForm for Climate {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        walk::write(self, *keys, out)
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        walk::read(input, *keys)
    }
}
