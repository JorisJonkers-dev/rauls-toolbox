// SPDX-License-Identifier: GPL-3.0-only
//! The clocks that read the outside world: the system clock, and a variable that overrides it.

use crate::{Clock, Monotonic};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Whole seconds since the epoch of `time` (negative before it, saturating at the largest).
fn secs_of(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
        Err(before) => i64::try_from(before.duration().as_secs()).map_or(i64::MIN, |s| -s),
    }
}

/// Milliseconds since the epoch of `time` (0 before it, saturating at the largest).
fn millis_of(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The seconds a variable's text names (surrounding space ignored), or `None` when it is unset or not a whole number.
fn override_secs(value: Option<&str>) -> Option<i64> {
    value?.trim().parse().ok()
}

/// The system clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_secs(&self) -> i64 {
        secs_of(SystemTime::now())
    }

    fn now_millis(&self) -> u64 {
        millis_of(SystemTime::now())
    }
}

/// The monotonic clock of the system: the time since this value was made.
#[derive(Debug, Clone, Copy)]
pub struct SystemMonotonic(Instant);

impl SystemMonotonic {
    /// A clock that starts now.
    #[must_use]
    pub fn new() -> SystemMonotonic {
        SystemMonotonic(Instant::now())
    }
}

impl Default for SystemMonotonic {
    fn default() -> SystemMonotonic {
        SystemMonotonic::new()
    }
}

impl Monotonic for SystemMonotonic {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }
}

/// The time in the environment variable `var` (whole Unix seconds) when it is set to one, else the system clock:
/// the test seam of the programs (`NVMOD_NOW`).
#[derive(Debug, Clone, Copy)]
pub struct EnvClock {
    var: &'static str,
}

impl EnvClock {
    /// A clock that obeys the variable `var`.
    #[must_use]
    pub fn new(var: &'static str) -> EnvClock {
        EnvClock { var }
    }

    fn overridden(&self) -> Option<i64> {
        override_secs(std::env::var(self.var).ok().as_deref())
    }
}

impl Clock for EnvClock {
    fn now_secs(&self) -> i64 {
        self.overridden().unwrap_or_else(|| SystemClock.now_secs())
    }

    fn now_millis(&self) -> u64 {
        self.overridden()
            .map_or_else(|| SystemClock.now_millis(), |s| FixedSecs(s).now_millis())
    }
}

/// Whole seconds as a clock, for the millisecond rule of the trait.
struct FixedSecs(i64);

impl Clock for FixedSecs {
    fn now_secs(&self) -> i64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn seconds_count_from_the_epoch_and_are_negative_before_it() {
        assert_eq!(secs_of(UNIX_EPOCH), 0);
        assert_eq!(secs_of(UNIX_EPOCH + Duration::from_millis(2_999)), 2);
        assert_eq!(secs_of(UNIX_EPOCH - Duration::from_secs(5)), -5);
    }

    #[test]
    fn milliseconds_count_from_the_epoch_and_are_zero_before_it() {
        assert_eq!(millis_of(UNIX_EPOCH + Duration::from_millis(2_999)), 2_999);
        assert_eq!(millis_of(UNIX_EPOCH - Duration::from_secs(1)), 0);
    }

    #[test]
    fn a_variable_is_read_as_whole_seconds_with_space_around_it_ignored() {
        assert_eq!(override_secs(Some("1700000000")), Some(1_700_000_000));
        assert_eq!(override_secs(Some("  42\n")), Some(42));
        assert_eq!(override_secs(Some("-7")), Some(-7));
    }

    #[test]
    fn an_unset_or_unreadable_variable_overrides_nothing() {
        assert_eq!(override_secs(None), None);
        for bad in ["", "soon", "1.5", "12x", " "] {
            assert_eq!(override_secs(Some(bad)), None, "{bad:?}");
        }
    }

    #[test]
    fn the_system_clock_is_after_the_year_2020_and_its_two_units_agree() {
        let secs = SystemClock.now_secs();
        let millis = SystemClock.now_millis();
        assert!(secs > 1_577_836_800, "{secs}");
        assert!(i64::try_from(millis / 1000).unwrap() >= secs);
    }

    #[test]
    fn a_clock_whose_variable_is_not_set_is_the_system_clock() {
        let clock = EnvClock::new("NVBASE_TIME_TEST_VARIABLE_THAT_IS_NEVER_SET");
        assert!(clock.now_secs() > 1_577_836_800);
        assert!(clock.now_millis() > 1_577_836_800_000);
    }

    #[test]
    fn a_whole_second_clock_gives_milliseconds_by_the_rule_of_the_trait() {
        assert_eq!(FixedSecs(2).now_millis(), 2_000);
    }

    #[test]
    fn the_system_monotonic_clock_never_goes_back() {
        let clock = SystemMonotonic::new();
        let first = clock.now();
        let second = clock.now();
        assert!(second >= first);
    }
}
