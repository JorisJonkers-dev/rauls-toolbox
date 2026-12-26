// SPDX-License-Identifier: GPL-3.0-only

//! The weather that is on where each player is.

use nvdata_resolve::FormId;
use nvsim_core::{HashState, Start, StateHash, StoreKey};

use crate::Source;

/// The weather of one player. While they are in a room without a sky it goes on for the last place under the sky, so it is
/// what a script hears in there: claim C13 of `specs/weather/weather-climate-and-day.md`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    /// The worldspace whose weather it is, or the room that behaves like the outside.
    pub space: FormId,
    /// The cell whose regions and climate count, when a plugin has one there.
    pub cell: Option<FormId>,
    /// Whether the player is under that sky now.
    pub is_outside: bool,
    /// What gives the weather.
    pub source: Option<Source>,
    /// The climate that says when it is day and which moon there is.
    pub climate: Option<FormId>,
    /// The weather that is on, or that comes while a change goes on.
    pub on: Option<FormId>,
    /// The weather that goes while a change goes on.
    pub from: Option<FormId>,
    /// How many ticks of the change have passed.
    pub passed: u32,
    /// How many ticks the change takes, and 0 while none goes on.
    pub lasts: u32,
    /// Where the wind blows to, in degrees: 0 is north, 90 east and -90 west.
    pub wind: f32,
    /// A script wants to see at once what the climate gives now.
    pub(crate) at_once: bool,
}

impl Shown {
    /// How much of the weather that is on is there: 1 while no change goes on.
    #[must_use]
    pub fn share(&self) -> f32 {
        if self.lasts == 0 {
            return 1.0;
        }
        #[allow(clippy::cast_precision_loss, reason = "a share of a change")]
        let part = |ticks: u32| ticks as f32;
        part(self.passed) / part(self.lasts)
    }
}

impl HashState for Shown {
    fn hash_state(&self, hash: &mut StateHash) {
        let Self {
            space,
            cell,
            is_outside,
            source,
            climate,
            on,
            from,
            passed,
            lasts,
            wind,
            at_once,
        } = self;
        hash.put(space);
        hash.put(cell);
        hash.put(is_outside);
        hash.put(source);
        for form in [climate, on, from] {
            hash.put(form);
        }
        hash.put(passed);
        hash.put(lasts);
        hash.put(wind);
        hash.put(at_once);
    }
}

/// The weather of each player, under the reference of their body.
pub const SHOWN: StoreKey<Shown> = StoreKey::new("weather.shown");

/// Adds the store of this file. The build calls it. The first tick fills it.
pub fn register(start: &mut Start<'_>) {
    start.store(SHOWN, []);
}
