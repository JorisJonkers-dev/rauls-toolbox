// SPDX-License-Identifier: GPL-3.0-only

//! From the time that the caller hands in to ticks.

use std::num::NonZeroU32;
use std::time::Duration;

use nvsim_core::TickClock;

/// Says how many ticks are due since the last call.
#[derive(Debug)]
pub struct Pace {
    clock: TickClock,
    last: Option<Duration>,
}

impl Pace {
    pub const fn new(rate: NonZeroU32, most_at_once: NonZeroU32) -> Self {
        Self {
            clock: TickClock::new(rate, most_at_once),
            last: None,
        }
    }

    /// How many ticks are due at `now`. At the first call none is, and time that goes backwards stands still.
    pub fn due(&mut self, now: Duration) -> u32 {
        let last = self.last.replace(now).unwrap_or(now);
        self.clock.advance(now.saturating_sub(last)).ticks
    }

    /// How many ticks a time takes, the last one begun counting as whole.
    pub fn ticks(&self, time: Duration) -> u64 {
        let nanos = time.as_nanos() * u128::from(self.clock.per_second().get());
        u64::try_from(nanos.div_ceil(1_000_000_000)).unwrap_or(u64::MAX)
    }
}

/// How long this machine was awake, for everything that waits for another machine.
///
/// A program that slept for minutes with its machine finds the time gone on at its next call. Nobody could have said
/// anything to it meanwhile, so of a long time between two calls only a part counts.
#[derive(Debug, Default)]
pub struct Awake {
    last: Option<Duration>,
    time: Duration,
}

impl Awake {
    /// The time in which the machine was awake until `now`, when a pause of more than `longest` counts as that long.
    pub fn until(&mut self, now: Duration, longest: Duration) -> Duration {
        let last = self.last.replace(now).unwrap_or(now);
        self.time += now.saturating_sub(last).min(longest);
        self.time
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_due_as_time_passes() {
        let number = |number| NonZeroU32::new(number).unwrap();
        let mut pace = Pace::new(number(50), number(3));
        let mut due = |millis| pace.due(Duration::from_millis(millis));
        assert_eq!([due(1000), due(1019), due(1040), due(1500)], [0, 0, 2, 3]);
        assert_eq!([due(1400), due(1420)], [0, 1]);
        let ticks = |millis| pace.ticks(Duration::from_millis(millis));
        assert_eq!([ticks(0), ticks(1), ticks(20), ticks(21)], [0, 1, 1, 2]);
    }

    #[test]
    fn the_time_in_which_a_machine_slept_counts_as_a_short_one() {
        let mut awake = Awake::default();
        let mut until = |seconds| {
            let awake = awake.until(Duration::from_secs(seconds), Duration::from_secs(2));
            awake.as_secs()
        };
        assert_eq!([until(100), until(101), until(103)], [0, 1, 3]);
        assert_eq!([until(900), until(901), until(5)], [5, 6, 6]);
    }
}
