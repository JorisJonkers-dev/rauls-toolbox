// SPDX-License-Identifier: GPL-3.0-only

//! A moment of the game, and the date that it falls on.

use nvsim_core::{HashState, StateHash};

/// How many units a second of the game has.
pub(crate) const SECOND: u64 = 1 << 16;
const HOUR: u64 = 3600 * SECOND;
const DAY: u64 = 24 * HOUR;

/// How many days a game can last. It is a limit of this engine. The units of so many days are fewer than 2^53, so a
/// moment as an `f64` is exact.
const LAST_DAY: u64 = 1_000_000;

/// The year of the first day.
const FIRST_YEAR: u64 = 2281;
/// How many days of its year came before the first day, which is 13 October.
const BEFORE: u64 = 285;
/// The days of the months. `[hypothesis]`: no page that was read says how many days a month has in the game or whether
/// there are leap years, so these are the usual ones without a leap year (claim C32 of
/// `specs/world/time-and-cell-reset.md`). Nothing else in the crate knows a month.
const MONTHS: [u64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const YEAR: u64 = 365;

/// A moment of the game, counted from the first hour of 13 October 2281 in parts of a second.
///
/// The game counts its days passed from that date too: `[documented]`, claim C2 of
/// `specs/world/time-and-cell-reset.md`. It is a whole number, so adding many small steps loses nothing and gives the
/// same on every machine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment(u64);

/// A date, with the numbers of the globals of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    /// The year, such as 2281.
    pub year: u32,
    /// The month from 0 to 11, so October is 9: `[documented]`, claim C2 of `specs/world/time-and-cell-reset.md`.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
}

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

    /// The date.
    #[must_use]
    pub fn date(self) -> Date {
        let days = BEFORE + self.0 / DAY;
        let (year, mut day, mut month) = (FIRST_YEAR + days / YEAR, days % YEAR, 0);
        while day >= MONTHS[month] {
            day -= MONTHS[month];
            month += 1;
        }
        // All three are small: a year ends after 365 days, and `LAST_DAY` bounds the years.
        #[allow(clippy::cast_possible_truncation)]
        Date {
            year: year as u32,
            month: month as u8,
            day: day as u8 + 1,
        }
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

    fn date(year: u32, month: u8, day: u8) -> Date {
        Date { year, month, day }
    }

    #[test]
    fn a_game_begins_on_13_october_and_the_date_goes_through_the_year() {
        let cases = [
            (0, date(2281, 9, 13)),
            (18, date(2281, 9, 31)),
            (19, date(2281, 10, 1)),
            (79, date(2281, 11, 31)),
            (80, date(2282, 0, 1)),
            (138, date(2282, 1, 28)),
            (139, date(2282, 2, 1)),
            (365, date(2282, 9, 13)),
        ];
        for (days, date) in cases {
            assert_eq!(at(days, 0.0).date(), date);
            assert_eq!(at(days, 23.75).date(), date);
        }
        assert_eq!(Moment::LAST.date().year, 5021);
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
        assert_eq!(late.date(), Moment(999 * DAY).date());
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
