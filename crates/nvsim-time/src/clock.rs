// SPDX-License-Identifier: GPL-3.0-only

//! What the clock shows, and how fast it goes.

use std::fmt;

use nvsim_core::{HashState, StateHash, TickClock};

use crate::Moment;
use crate::moment::SECOND;

/// The time scale: how many minutes of the game pass in one real minute. `[documented]`, claim C1 of
/// `specs/world/time-and-cell-reset.md`, with the 30 that a game has unless something changed it. With 0 the clock
/// stands still.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale(f32);

impl Scale {
    /// The largest one, a limit of this engine. The clock then makes a day in little more than a second.
    pub const MOST: f32 = 65_536.0;

    /// A time scale.
    ///
    /// # Errors
    ///
    /// Returns [`NotAScale`] when the number is negative, larger than [`Scale::MOST`] or not a number.
    pub fn new(number: f32) -> Result<Self, NotAScale> {
        if (0.0..=Self::MOST).contains(&number) {
            // The two zeros are one number, so that equal scales have equal hashes.
            Ok(Self(if number == 0.0 { 0.0 } else { number }))
        } else {
            Err(NotAScale(number))
        }
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> f32 {
        self.0
    }

    /// How far the clock goes in one real second, in the units of a [`Moment`]. A part of a unit does not count.
    fn units(self) -> u64 {
        // Both are small, and none is negative.
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )]
        let units = (f64::from(self.0) * SECOND as f64) as u64;
        units
    }
}

impl Default for Scale {
    fn default() -> Self {
        Self(30.0)
    }
}

/// A number that is no [`Scale`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NotAScale(pub f32);

impl fmt::Display for NotAScale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (number, most) = (self.0, Scale::MOST);
        write!(
            f,
            "{number} is no time scale, which is a number from 0 to {most}"
        )
    }
}

impl std::error::Error for NotAScale {}

/// The clock of the game.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Clock {
    pub(crate) now: Moment,
    /// What is less than one unit of `now`, times the number of ticks in a second.
    pub(crate) rest: u32,
    pub(crate) scale: Scale,
}

impl Clock {
    /// What time it is.
    #[must_use]
    pub const fn now(&self) -> Moment {
        self.now
    }

    /// How fast it goes.
    #[must_use]
    pub const fn scale(&self) -> Scale {
        self.scale
    }

    /// The clock one tick later.
    pub(crate) fn next(self) -> Self {
        let rate = u64::from(ticks_per_second());
        let units = u64::from(self.rest) + self.scale.units();
        Self {
            now: self.now.later(units / rate),
            rest: u32::try_from(units % rate).expect("less than the rate"),
            scale: self.scale,
        }
    }
}

/// How many ticks a real second has. The rate belongs to the save, and a system is not told it, so this is the one with
/// which every game starts. A game with another rate has a clock that goes wrong by that much, until `nvsim-core` tells
/// a system the rate.
pub(crate) fn ticks_per_second() -> u32 {
    TickClock::default().per_second().get()
}

impl HashState for Clock {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.now);
        hash.put(&self.rest);
        hash.put(&self.scale.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(mut clock: Clock, ticks: u32) -> Clock {
        for _ in 0..ticks {
            clock = clock.next();
        }
        clock
    }

    #[test]
    fn ten_real_minutes_are_five_hours() {
        let clock = after(Clock::default(), 10 * 60 * ticks_per_second());
        assert_eq!((clock.now.hour(), clock.rest), (5.0, 0));
    }

    #[test]
    fn a_scale_whose_tick_is_no_whole_unit_loses_nothing() {
        for (scale, hour) in [(0.0, 0.0), (0.1, 0.1), (1.0, 1.0), (7.3, 7.3)] {
            let scale = Scale::new(scale).unwrap();
            let clock = Clock {
                scale,
                ..Clock::default()
            };
            let clock = after(clock, 3600 * ticks_per_second());
            assert!((clock.now.hour() - hour).abs() < 0.0001, "{clock:?}");
        }
    }

    #[test]
    fn the_clock_stops_at_the_end() {
        let clock = Clock {
            now: Moment::LAST,
            ..Clock::default()
        };
        assert_eq!(after(clock, 100).now, Moment::LAST);
    }

    #[test]
    fn a_number_that_is_no_scale_is_told() {
        for number in [-0.5, 65_537.0, f32::NAN, f32::INFINITY] {
            let error = Scale::new(number).unwrap_err().to_string();
            assert!(error.starts_with(&format!("{number} is no time scale")));
        }
        assert_eq!(Scale::new(-0.0).unwrap().get().to_bits(), 0);
    }
}
