// SPDX-License-Identifier: GPL-3.0-only

//! The calendar: the day on which a game begins, and the dates that follow from it.

use nvsim_core::{HashState, StateHash};

/// The days of the months. `[hypothesis]`: no page that was read says how many days a month has in the game or whether
/// there are leap years, so these are the usual ones without a leap year (claim C32 of
/// `specs/world/time-and-cell-reset.md`). Nothing else in the crate knows how long a month is.
const MONTHS: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const YEAR: i64 = 365;

/// A date, with the numbers of the globals of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    /// The year, such as 2150.
    pub year: u32,
    /// The month from 0 to 11, so October is 9: `[documented]`, claim C2 of `specs/world/time-and-cell-reset.md`.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
}

/// The day on which a game begins. Its first hour is the first [`Moment`](crate::Moment).
///
/// Each game has its own, and this crate knows none of them: whoever starts a game says it, and it is part of the state
/// from then on. A world to which nobody gave a day begins on 1 January 2000, in which no game is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstDay {
    year: u16,
    /// From 1, unlike that of a [`Date`].
    month: u8,
    day: u8,
}

impl FirstDay {
    /// The last year in which a game can begin. It is a limit of this engine.
    pub const LAST_YEAR: u16 = 9999;

    /// The day with this year, this month and this day of the month. **January is 1**, as everybody writes it, and not 0
    /// as in the globals of the game.
    ///
    /// There is none when the month has no such day, and none in the year 0 or after [`FirstDay::LAST_YEAR`]. No year of
    /// the game has a 29 February.
    #[must_use]
    pub const fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        if year == 0 || year > Self::LAST_YEAR || month == 0 || month > 12 {
            return None;
        }
        if day == 0 || day > MONTHS[month as usize - 1] {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// The year, the month from 1 and the day of the month.
    pub(crate) const fn parts(self) -> (u16, u8, u8) {
        (self.year, self.month, self.day)
    }

    /// The date so many days later, or earlier when the number is negative.
    #[must_use]
    pub fn after(self, days: i64) -> Date {
        let before = MONTHS.iter().take(usize::from(self.month) - 1);
        let before = before.map(|days| i64::from(*days)).sum::<i64>() + i64::from(self.day) - 1;
        let days = days.saturating_add(before);
        let year = i64::from(self.year) + days.div_euclid(YEAR);
        let (mut day, mut month) = (days.rem_euclid(YEAR) + 1, 0);
        for length in MONTHS.map(i64::from) {
            if day <= length {
                break;
            }
            day -= length;
            month += 1;
        }
        Date {
            year: u32::try_from(year.max(0)).unwrap_or(u32::MAX),
            month,
            // Never more than the length of a month.
            day: u8::try_from(day).unwrap_or(u8::MAX),
        }
    }

    /// The day of the week so many days later, or earlier when the number is negative: from 0 for Sunday to 6 for
    /// Saturday.
    ///
    /// The first day has the one of the usual calendar, and none is left out after it. Both are a `[hypothesis]`: no page
    /// says on which day of the week a game begins. The request is `actor-task-schedule`.
    #[must_use]
    pub fn weekday_after(self, days: i64) -> u8 {
        // What each month moves the day of the week by, in years that begin in March: so the day that a leap year has
        // more is the last one.
        const SHIFT: [i64; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let year = i64::from(self.year) - i64::from(self.month < 3);
        let leaps = year / 4 - year / 100 + year / 400;
        let first = year + leaps + SHIFT[usize::from(self.month) - 1] + i64::from(self.day);
        let day = (first.rem_euclid(7) + days.rem_euclid(7)) % 7;
        // Never more than 6.
        u8::try_from(day).unwrap_or(u8::MAX)
    }
}

impl Default for FirstDay {
    fn default() -> Self {
        Self {
            year: 2000,
            month: 1,
            day: 1,
        }
    }
}

impl HashState for FirstDay {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&u32::from(self.year));
        hash.put(&self.month);
        hash.put(&self.day);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn date(year: u32, month: u8, day: u8) -> Date {
        Date { year, month, day }
    }

    fn first(year: u16, month: u8, day: u8) -> FirstDay {
        FirstDay::new(year, month, day).unwrap()
    }

    #[test]
    fn the_date_goes_through_the_year_from_the_first_day_on() {
        let october = first(2150, 10, 13);
        let cases = [
            (-1, date(2150, 9, 12)),
            (0, date(2150, 9, 13)),
            (18, date(2150, 9, 31)),
            (19, date(2150, 10, 1)),
            (79, date(2150, 11, 31)),
            (80, date(2151, 0, 1)),
            (138, date(2151, 1, 28)),
            (139, date(2151, 2, 1)),
            (365, date(2151, 9, 13)),
            (-285, date(2150, 0, 1)),
            (-286, date(2149, 11, 31)),
        ];
        for (days, date) in cases {
            assert_eq!(october.after(days), date, "{days}");
        }
        assert_eq!(first(2150, 8, 17).after(14), date(2150, 7, 31));
        assert_eq!(first(2150, 1, 1).after(0), date(2150, 0, 1));
        assert_eq!(first(2150, 12, 31).after(1), date(2151, 0, 1));
    }

    #[test]
    fn a_number_of_days_that_no_game_lasts_gives_a_date_all_the_same() {
        let first = first(1, 1, 1);
        assert_eq!(first.after(i64::MIN).year, 0);
        assert_eq!(first.after(i64::MAX).year, u32::MAX);
    }

    #[test]
    fn the_day_of_the_week_is_that_of_the_usual_calendar_and_none_is_left_out_after_it() {
        assert_eq!(FirstDay::default().weekday_after(0), 6);
        // 29 February 2000 was a Tuesday.
        assert_eq!(first(2000, 2, 28).weekday_after(0), 1);
        assert_eq!(first(2000, 3, 1).weekday_after(0), 3);
        assert_eq!(first(1900, 1, 1).weekday_after(0), 1);
        let days = [-8, -1, 0, 1, 7, 8];
        let weekdays = days.map(|days| first(2026, 12, 26).weekday_after(days));
        assert_eq!(weekdays, [5, 5, 6, 0, 6, 0]);
    }

    #[test]
    fn a_day_that_no_month_has_is_no_first_day() {
        for (year, month, day) in [
            (0, 1, 1),
            (10_000, 1, 1),
            (2150, 0, 1),
            (2150, 13, 1),
            (2150, 1, 0),
            (2150, 4, 31),
            (2152, 2, 29),
        ] {
            assert_eq!(FirstDay::new(year, month, day), None);
        }
        assert!(FirstDay::new(FirstDay::LAST_YEAR, 12, 31).is_some());
    }
}
