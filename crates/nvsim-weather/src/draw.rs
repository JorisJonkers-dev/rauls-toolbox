// SPDX-License-Identifier: GPL-3.0-only

//! Which weather a climate or a region gives in a stretch of time.
//!
//! A draw is a pure function: the seed of the game, what it is for, and the number of the stretch give one number. So
//! nothing is kept of a place in which nobody is, and nothing has to be caught up with when somebody comes: the weather
//! there is the one that everybody else would have had. It is the same on every machine.

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_core::{Forms, HashState, StateHash, Store};

use crate::Chance;
use crate::forms::weather::Weather;

/// What gives the weather of a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// This climate.
    Climate(FormId),
    /// This region.
    Region(FormId),
    /// A script, for the whole worldspace.
    Script,
}

impl Source {
    /// Its number and its form, for the hash and for a save.
    pub(crate) const fn parts(self) -> (u8, Option<FormId>) {
        match self {
            Self::Climate(form) => (1, Some(form)),
            Self::Region(form) => (2, Some(form)),
            Self::Script => (3, None),
        }
    }

    /// The one with this number and this form.
    pub(crate) const fn of(kind: u8, form: Option<FormId>) -> Option<Self> {
        match (kind, form) {
            (1, Some(form)) => Some(Self::Climate(form)),
            (2, Some(form)) => Some(Self::Region(form)),
            (3, None) => Some(Self::Script),
            _ => None,
        }
    }
}

impl HashState for Source {
    fn hash_state(&self, hash: &mut StateHash) {
        let (kind, form) = self.parts();
        hash.put(&kind);
        hash.put(&form);
    }
}

/// The two numbers of one draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Draw {
    weather: u64,
    wind: u64,
}

impl Draw {
    /// The draw of `source` for the stretch with this number. Only the id that the form has in its own plugin counts, so
    /// another load order changes no weather. Two forms of two plugins with the same id there share a draw, each for its own
    /// list.
    pub(crate) fn of(seed: u64, source: Source, stretch: u64) -> Self {
        let (kind, form) = source.parts();
        let local = form.map_or(0, |form| form.local().get());
        let mut place = [0; 21];
        place[..8].copy_from_slice(&seed.to_le_bytes());
        place[8..16].copy_from_slice(&stretch.to_le_bytes());
        place[16..20].copy_from_slice(&local.to_le_bytes());
        place[20] = kind;
        let digest = Sha256::of(&place);
        let (numbers, _) = digest.as_bytes().as_chunks::<8>();
        Self {
            weather: u64::from_le_bytes(numbers[0]),
            wind: u64::from_le_bytes(numbers[1]),
        }
    }

    /// The weather of this list, or nothing when none of it can come. Each comes as often as its chance is a part of all
    /// of them: claim C15 of `specs/weather/weather-climate-and-day.md`. One that no plugin has, or whose record is
    /// damaged, does not count.
    pub(crate) fn weather(
        self,
        list: &[Chance],
        forms: Forms<'_>,
        globals: &Store<f32>,
    ) -> Option<FormId> {
        let can_come = |entry: &&Chance| {
            let is_on = |global| globals.get(global).is_none_or(|number| *number != 0.0);
            entry.global.is_none_or(is_on) && forms.get::<Weather>(entry.weather).is_some()
        };
        let sum = |all: u64, entry: &Chance| all + u64::from(entry.chance);
        let all = list.iter().filter(can_come).fold(0, sum);
        let mut place = below(self.weather, all);
        let mut entries = list.iter().filter(can_come);
        let found = entries.find(|entry| {
            let chance = u64::from(entry.chance);
            let is_it = place < chance;
            place = place.saturating_sub(chance);
            is_it
        });
        found.map(|entry| entry.weather)
    }

    /// Where the wind blows to, in whole degrees from -179 to 180: claims C28 and C29 there.
    pub(crate) fn wind(self) -> f32 {
        let degrees = below(self.wind, 360);
        let degrees = i16::try_from(degrees).unwrap_or_default() - 179;
        f32::from(degrees)
    }
}

/// The part of `end` that `number` is of all the numbers there are. What it favours is less than one in 2^32.
fn below(number: u64, end: u64) -> u64 {
    let part = (u128::from(number) * u128::from(end)) >> 64;
    u64::try_from(part).unwrap_or_default()
}
