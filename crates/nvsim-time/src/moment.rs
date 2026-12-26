// SPDX-License-Identifier: GPL-3.0-only

//! A moment of the game. The date that it falls on depends on the day on which the game began: see
//! [`FirstDay`](crate::FirstDay).

use nvsim_core::{HashState, StateHash};

/// How many units a second of the game has.
pub(crate) const SECOND: u64 = 1 << 16;
const HOUR: u64 = 3600 * SECOND;
const DAY: u64 = 24 * HOUR;

/// How many days a game can last. It is a limit of this engine. The units of so many days are fewer than 2^53, so a
/// moment as an `f64` is exact.
const LAST_DAY: u64 = 1_000_000;

/// A moment of the game, counted from the first hour of its first day in parts of a second.
///
/// The game counts its days passed from that day too, which is `[documented]` for New Vegas: claim C2 of
/// `specs/world/time-and-cell-reset.md`. It is a whole number, so adding many small steps loses nothing and gives the
/// same on every machine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment(u64);

impl Moment {
    /// The last one. The clock stops there.
    pub const LAST: Self = Self(LAST_DAY * DAY - 1);

    pub(crate) const fn from_units(units: u64) -> Option<Self> {
        if units <= Self::LAST.0 {
            Some(Self(units))
        } else {
            None
        }
    }

    pub(crate) const fn units(self) -> u64 {
        self.0
    }

    /// This much later, and never later than [`Moment::LAST`].
    pub(crate) fn later(self, units: u64) -> Self {
        Self(self.0.saturating_add(units)).min(Self::LAST)
    }

    /// The moment so many hours after this one, or nothing when the number is negative or no number, or when it leads
    /// past [`Moment::LAST`].
    #[must_use]
    pub fn after_hours(self, hours: f32) -> Option<Self> {
        if !hours.is_finite() || hours < 0.0 {
            return None;
        }
        // The number of an hour has 28 bits and that of an `f32` 24, so the product is exact. A huge one becomes the
        // largest number and is refused below.
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )]
        let units = (f64::from(hours) * HOUR as f64) as u64;
        Self::from_units(self.0.checked_add(units)?)
    }

    /// The first moment of its day.
    #[must_use]
    pub const fn midnight(self) -> Self {
        Self(self.0 - self.0 % DAY)
    }

    /// How many whole hours the game has lasted.
    #[must_use]
    pub const fn whole_hours(self) -> u64 {
        self.0 / HOUR
    }

    /// The hour of the day with its fraction: at least 0, and less than 24.
    #[must_use]
    pub fn hour(self) -> f32 {
        part(self.0 % DAY, HOUR, 24.0)
    }

    /// How many days the game has lasted, with the fraction of the present one. It passes a whole number when the date
    /// changes. The game can be a few frames apart there (claim C3 of the same page), and this clock is not.
    #[must_use]
    pub fn days_passed(self) -> f32 {
        #[allow(clippy::cast_precision_loss)]
        let end = (self.0 / DAY + 1) as f32;
        part(self.0, DAY, end)
    }

    /// How many whole days the game has lasted.
    #[must_use]
    pub const fn whole_days(self) -> u64 {
        self.0 / DAY
    }
}

impl HashState for Moment {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.0);
    }
}

/// `units` in wholes of `size`, where rounding never reaches `end`.
fn part(units: u64, size: u64, end: f32) -> f32 {
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let part = (units as f64 / size as f64) as f32;
    if part < end { part } else { end.next_down() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(days: u64, hour: f32) -> Moment {
        Moment(days * DAY).after_hours(hour).unwrap()
    }

    #[test]
    fn the_hour_and_the_days_stay_on_one_side_of_midnight() {
        let before = Moment(DAY - 1);
        assert!(before.hour() < 24.0 && before.hour() > 23.99);
        assert!(before.days_passed() < 1.0 && before.days_passed() > 0.99);
        let after = before.later(1);
        assert_eq!((after.hour(), after.days_passed()), (0.0, 1.0));
        assert_eq!(at(3, 12.0).days_passed(), 3.5);
        let late = Moment(999 * DAY + DAY - 1);
        assert_eq!(late.whole_days(), 999);
        assert!(late.days_passed() < 1000.0);
    }

    #[test]
    fn hours_that_cannot_pass_give_no_moment() {
        for hours in [-1.0, f32::NAN, f32::INFINITY, f32::MAX, 24_000_000.0] {
            assert_eq!(Moment::default().after_hours(hours), None, "{hours}");
        }
        assert_eq!(Moment::LAST.after_hours(1.0), None);
        assert_eq!(Moment::LAST.later(u64::MAX), Moment::LAST);
        assert_eq!(Moment::from_units(Moment::LAST.0 + 1), None);
        assert_eq!(at(2, 5.5).midnight(), Moment(2 * DAY));
        assert_eq!(at(2, 5.5).whole_hours(), 53);
    }
}
