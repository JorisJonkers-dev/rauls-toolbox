// SPDX-License-Identifier: GPL-3.0-only
//! The clock as a parameter, and the fakes for tests.

use std::fmt::Debug;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// The time now, in whole seconds since the Unix epoch (UTC).
pub trait Clock {
    /// Seconds since 1970-01-01T00:00:00Z.
    fn now_secs(&self) -> i64;

    /// Milliseconds since the epoch (0 before it). A clock that knows only whole seconds gives them times 1000,
    /// saturating.
    fn now_millis(&self) -> u64 {
        u64::try_from(self.now_secs())
            .unwrap_or(0)
            .saturating_mul(1000)
    }
}

impl<T: Clock + ?Sized> Clock for &T {
    fn now_secs(&self) -> i64 {
        (**self).now_secs()
    }

    fn now_millis(&self) -> u64 {
        (**self).now_millis()
    }
}

/// A clock that always says the same time: for tests of this and other crates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedClock(pub i64);

impl Clock for FixedClock {
    fn now_secs(&self) -> i64 {
        self.0
    }
}

/// A clock that only moves forward, for measuring how long something took or whether a limit has passed. Unlike
/// [`Clock`] it is not a date: its zero is arbitrary and a change of the system time does not move it.
pub trait Monotonic: Debug + Send + Sync {
    /// The time since this clock's own start.
    fn now(&self) -> Duration;
}

/// A [`Monotonic`] clock that stands still until the test moves it. It is moved through a shared reference, so the code under test and the
/// test can hold it at once. No real time passes in it.
#[derive(Debug, Default)]
pub struct ManualMonotonic(AtomicU64);

impl ManualMonotonic {
    /// A clock at zero.
    #[must_use]
    pub fn new() -> ManualMonotonic {
        ManualMonotonic::default()
    }

    /// Moves the clock forward by `by` (saturating at the largest time it can hold).
    pub fn advance(&self, by: Duration) {
        let nanos = u64::try_from(by.as_nanos()).unwrap_or(u64::MAX);
        let _ = self.0.try_update(Ordering::SeqCst, Ordering::SeqCst, |t| {
            Some(t.saturating_add(nanos))
        });
    }
}

impl Monotonic for ManualMonotonic {
    fn now(&self) -> Duration {
        Duration::from_nanos(self.0.load(Ordering::SeqCst))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fixed_clock_says_its_time_every_time() {
        let clock = FixedClock(1_700_000_000);
        assert_eq!(clock.now_secs(), 1_700_000_000);
        assert_eq!(clock.now_secs(), 1_700_000_000);
    }

    #[test]
    fn milliseconds_of_a_whole_second_clock_are_the_seconds_times_a_thousand() {
        assert_eq!(FixedClock(3).now_millis(), 3000);
        assert_eq!(FixedClock(0).now_millis(), 0);
    }

    #[test]
    fn milliseconds_before_the_epoch_are_zero_and_huge_times_saturate() {
        assert_eq!(FixedClock(-5).now_millis(), 0);
        assert_eq!(FixedClock(i64::MAX).now_millis(), u64::MAX);
    }

    #[test]
    fn a_reference_to_a_clock_is_a_clock_that_forwards_both_methods() {
        struct Odd;
        impl Clock for Odd {
            fn now_secs(&self) -> i64 {
                7
            }
            fn now_millis(&self) -> u64 {
                7_123
            }
        }
        let by_ref: &dyn Clock = &Odd;
        assert_eq!((&by_ref).now_secs(), 7);
        assert_eq!((&by_ref).now_millis(), 7_123);
        let fixed = FixedClock(9);
        assert_eq!((&&fixed).now_secs(), 9);
    }

    #[test]
    fn a_manual_clock_stands_still_until_it_is_advanced() {
        let clock = ManualMonotonic::new();
        assert_eq!(clock.now(), Duration::ZERO);
        assert_eq!(clock.now(), Duration::ZERO);
        clock.advance(Duration::from_millis(1500));
        clock.advance(Duration::from_millis(500));
        assert_eq!(clock.now(), Duration::from_secs(2));
    }

    #[test]
    fn a_manual_clock_saturates_instead_of_wrapping() {
        let clock = ManualMonotonic::new();
        clock.advance(Duration::MAX);
        let top = clock.now();
        clock.advance(Duration::from_secs(1));
        assert_eq!(clock.now(), top);
        assert!(top > Duration::from_secs(1_000_000));
    }
}
