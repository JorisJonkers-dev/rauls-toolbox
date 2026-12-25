// SPDX-License-Identifier: GPL-3.0-only

//! From wall time to ticks.

use std::num::NonZeroU32;
use std::time::Duration;

const SECOND: u128 = 1_000_000_000;

/// Counts how many ticks are due. The length of a tick never changes with the speed of the machine; a slow machine
/// makes several ticks in one frame, and a very slow one runs behind real time instead of skipping what happens in
/// the game.
#[derive(Debug, Clone)]
pub struct TickClock {
    per_second: NonZeroU32,
    most_at_once: NonZeroU32,
    /// The time that is not a whole tick yet, in nanoseconds times the rate. In this unit a tick is exactly
    /// [`SECOND`], so nothing is lost by rounding, however long the game runs.
    rest: u128,
}

/// What a piece of wall time amounts to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Advance {
    /// How many ticks to make now.
    pub ticks: u32,
    /// How many ticks were due but are not made, because the machine cannot keep up.
    pub skipped: u64,
    /// How far the time is between the last tick and the next, from 0 up to 1. Drawing uses it; the simulation never
    /// sees it.
    pub fraction: f32,
}

/// 60 ticks in a second, and at most 5 of them in one call. Both numbers are a choice of this engine, not a fact about
/// any game. The rate belongs to the save: a new rate counts from the next load.
impl Default for TickClock {
    fn default() -> Self {
        Self::new(
            NonZeroU32::MIN.saturating_add(59),
            NonZeroU32::MIN.saturating_add(4),
        )
    }
}

impl TickClock {
    /// How many ticks a second has. A save keeps this number.
    #[must_use]
    pub const fn per_second(&self) -> NonZeroU32 {
        self.per_second
    }

    /// How many ticks it asks for at most in one call.
    #[must_use]
    pub const fn most_at_once(&self) -> NonZeroU32 {
        self.most_at_once
    }

    /// Asks for at most this many ticks from the next call on. The time that is not a whole tick yet is not lost.
    pub(crate) const fn set_most_at_once(&mut self, most_at_once: NonZeroU32) {
        self.most_at_once = most_at_once;
    }

    /// A clock with `per_second` ticks in a second that asks for at most `most_at_once` in one call.
    #[must_use]
    pub const fn new(per_second: NonZeroU32, most_at_once: NonZeroU32) -> Self {
        Self {
            per_second,
            most_at_once,
            rest: 0,
        }
    }

    /// A clock with another rate that asks for as many ticks in one call as this one.
    #[must_use]
    pub(crate) const fn with_rate(&self, per_second: NonZeroU32) -> Self {
        Self::new(per_second, self.most_at_once)
    }

    /// Adds the wall time since the last call.
    pub fn advance(&mut self, wall: Duration) -> Advance {
        self.rest += wall.as_nanos() * u128::from(self.per_second.get());
        let due = self.rest / SECOND;
        self.rest %= SECOND;
        let ticks = u32::try_from(due)
            .unwrap_or(u32::MAX)
            .min(self.most_at_once.get());
        Advance {
            ticks,
            skipped: u64::try_from(due - u128::from(ticks)).unwrap_or(u64::MAX),
            fraction: self.fraction(),
        }
    }

    fn fraction(&self) -> f32 {
        // In steps of a 65,536th, which a float holds exactly, so the result stays below 1.
        let steps = u16::try_from(self.rest * 65_536 / SECOND).unwrap_or(u16::MAX);
        f32::from(steps) / 65_536.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn clock(per_second: u32, most: u32) -> TickClock {
        TickClock::new(
            NonZeroU32::new(per_second).unwrap(),
            NonZeroU32::new(most).unwrap(),
        )
    }

    #[test]
    fn a_tick_is_due_when_its_time_is_full() {
        let mut clock = clock(30, 10);
        let first = clock.advance(Duration::from_millis(25));
        assert_eq!((first.ticks, first.fraction), (0, 0.75));
        let second = clock.advance(Duration::from_millis(25));
        assert_eq!((second.ticks, second.fraction), (1, 0.5));
    }

    #[test]
    fn a_machine_that_cannot_keep_up_runs_behind() {
        let mut clock = clock(60, 4);
        let late = clock.advance(Duration::from_secs(2));
        assert_eq!((late.ticks, late.skipped), (4, 116));
        assert_eq!(clock.advance(Duration::ZERO).ticks, 0);
        let longest = clock.advance(Duration::MAX);
        assert_eq!((longest.ticks, longest.skipped), (4, u64::MAX));
    }

    #[test]
    fn another_limit_keeps_the_time_that_is_not_a_tick_yet() {
        let mut clock = clock(30, 10);
        assert_eq!(clock.advance(Duration::from_millis(25)).ticks, 0);
        clock.set_most_at_once(NonZeroU32::new(2).unwrap());
        assert_eq!(clock.most_at_once().get(), 2);
        let after = clock.advance(Duration::from_millis(25));
        assert_eq!((after.ticks, after.fraction), (1, 0.5));
        let late = clock.advance(Duration::from_secs(1));
        assert_eq!((late.ticks, late.skipped), (2, 28));
    }

    #[test]
    fn a_clock_of_its_own_choice_makes_60_ticks_a_second_and_at_most_5_at_once() {
        let mut clock = TickClock::default();
        assert_eq!(clock.per_second().get(), 60);
        assert_eq!(clock.advance(Duration::from_millis(50)).ticks, 3);
        let late = clock.advance(Duration::from_secs(1));
        assert_eq!((late.ticks, late.skipped), (5, 55));
    }

    proptest! {
        #[test]
        fn the_same_time_gives_the_same_ticks_however_it_is_cut(
            rate in 1_u32..500,
            pieces in proptest::collection::vec(0_u64..50_000_000, 0..200),
        ) {
            let mut cut = clock(rate, u32::MAX);
            let ticks: u64 = pieces
                .iter()
                .map(|&nanos| u64::from(cut.advance(Duration::from_nanos(nanos)).ticks))
                .sum();
            let whole = clock(rate, u32::MAX).advance(Duration::from_nanos(pieces.iter().sum()));
            prop_assert_eq!(ticks, u64::from(whole.ticks));
            prop_assert!((0.0..1.0).contains(&whole.fraction));
        }
    }
}
