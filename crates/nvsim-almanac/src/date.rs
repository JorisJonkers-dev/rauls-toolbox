// SPDX-License-Identifier: GPL-3.0-only

//! Dates, places, and the moment that both give.

use std::fmt;
use std::ops::RangeInclusive;

use crate::maths::polynomial;

/// The years that a [`Civil`] takes. The formulas are checked from 1900 to 2400 and slowly lose digits after that; the
/// elements of the planets end in the year 3000.
pub const YEARS: RangeInclusive<i32> = 1900..=3000;

const SECONDS_OF_A_DAY: f64 = 86_400.0;

/// A date of the Gregorian calendar and the seconds since midnight, in the standard time of a place. There is no summer
/// time in it.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Civil {
    year: i32,
    month: u8,
    day: u8,
    seconds: f64,
}

/// Why a date was refused: this part of it does not exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotADate {
    /// The year is outside of [`YEARS`].
    Year,
    /// The month is not one of the twelve.
    Month,
    /// The month has no such day in that year.
    Day,
    /// The time is not within the day.
    Time,
}

impl fmt::Display for NotADate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Year => write!(
                f,
                "the year has to be from {} to {}",
                YEARS.start(),
                YEARS.end()
            ),
            Self::Month => f.write_str("there is no such month"),
            Self::Day => f.write_str("the month has no such day in that year"),
            Self::Time => f.write_str("the time is not within the day"),
        }
    }
}

impl std::error::Error for NotADate {}

/// The days of a month (1 to 12) of the Gregorian calendar.
fn days_of(year: i32, month: u8) -> u8 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 31,
    }
}

impl Civil {
    /// A date with the month from 1 to 12 and the seconds since midnight, from 0 to just below 86,400.
    ///
    /// # Errors
    ///
    /// [`NotADate`] names the part that does not exist.
    pub fn new(year: i32, month: u8, day: u8, seconds: f64) -> Result<Self, NotADate> {
        if !YEARS.contains(&year) {
            return Err(NotADate::Year);
        }
        if !(1..=12).contains(&month) {
            return Err(NotADate::Month);
        }
        if !(1..=days_of(year, month)).contains(&day) {
            return Err(NotADate::Day);
        }
        if !(0.0..SECONDS_OF_A_DAY).contains(&seconds) {
            return Err(NotADate::Time);
        }
        Ok(Self {
            year,
            month,
            day,
            seconds,
        })
    }

    /// The date of the real calendar for one of the game: the same year, month and day.
    ///
    /// The game counts its months from 0 to 11 `[documented]` (claim C2 of `specs/world/time-and-cell-reset.md`). It has no
    /// 29 February `[hypothesis]`, so every fourth year the sky moves on by two days in one night at the end of February.
    /// Should the game show a day that the real month does not have, this is the day after its last one, and an hour of 24
    /// or more goes on into the next days, because the hour and the day of the game do not change at the same instant
    /// `[documented]` (C3).
    ///
    /// # Errors
    ///
    /// [`NotADate`] when the month is not from 0 to 11, the day not from 1 to 31, the hour below 0 or beyond 31 days, or the
    /// year outside of [`YEARS`].
    pub fn from_game(year: i32, month: u8, day: u8, hour: f64) -> Result<Self, NotADate> {
        let first = Self::new(year, month.saturating_add(1), 1, 0.0)?;
        if !(1..=31).contains(&day) {
            return Err(NotADate::Day);
        }
        if !(0.0..=31.0 * 24.0).contains(&hour) {
            return Err(NotADate::Time);
        }
        let mut date = first;
        let mut later = day - 1;
        let mut hour = hour;
        while hour >= 24.0 {
            hour -= 24.0;
            later += 1;
        }
        for _ in 0..later {
            date = date.next_day()?;
        }
        Self::new(date.year, date.month, date.day, hour * 3600.0)
    }

    /// The first instant of the day after this one.
    fn next_day(self) -> Result<Self, NotADate> {
        if self.day < days_of(self.year, self.month) {
            Self::new(self.year, self.month, self.day + 1, 0.0)
        } else if self.month < 12 {
            Self::new(self.year, self.month + 1, 1, 0.0)
        } else {
            Self::new(self.year + 1, 1, 1, 0.0)
        }
    }

    /// The year.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// The month, from 1 to 12.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, from 1.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// The seconds since midnight.
    #[must_use]
    pub const fn seconds(self) -> f64 {
        self.seconds
    }

    /// The days from noon of 1 January 2000 to this date and time, without regard to a time zone.
    ///
    /// Meeus, Astronomical Algorithms, 2nd edition, chapter 7.
    fn days(self) -> f64 {
        let (year, month) = if self.month > 2 {
            (self.year, self.month)
        } else {
            (self.year - 1, self.month + 12)
        };
        let century = year.div_euclid(100);
        let whole = (1461 * (year + 4716)).div_euclid(4)
            + 306_001 * (i32::from(month) + 1) / 10_000
            + i32::from(self.day)
            + 2
            - century
            + century.div_euclid(4);
        // 1524.5 is the formula's, 2,451,545 the Julian day of noon of 1 January 2000.
        f64::from(whole - 2_453_069) - 0.5 + self.seconds / SECONDS_OF_A_DAY
    }
}

/// A place on Earth and its time zone.
///
/// The numbers are not checked. A sky for a latitude beyond 90 degrees, or for a number that is not finite, has no meaning,
/// but nothing stops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Degrees north of the equator; south is negative.
    pub latitude: f64,
    /// Degrees east of Greenwich; west is negative.
    pub longitude: f64,
    /// What the clocks of the place are ahead of UTC, in hours; west of Greenwich they are behind.
    pub hours_from_utc: f64,
}

impl Place {
    /// Washington, D.C., where Fallout 3 plays.
    pub const WASHINGTON: Self = Self {
        latitude: 38.90,
        longitude: -77.04,
        hours_from_utc: -5.0,
    };

    /// Las Vegas, where New Vegas plays.
    pub const LAS_VEGAS: Self = Self {
        latitude: 36.17,
        longitude: -115.14,
        hours_from_utc: -8.0,
    };

    /// The places that have a name, each with the word that a setting and the table of the games
    /// (`nvplay-contract`) write for it.
    pub const NAMED: [(&'static str, Self); 2] = [
        ("las-vegas", Self::LAS_VEGAS),
        ("washington", Self::WASHINGTON),
    ];

    /// The place with this word.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        let mut all = Self::NAMED.into_iter();
        all.find_map(|(name, place)| (name == word).then_some(place))
    }
}

/// A moment, as the turning of the Earth (Universal Time) and as the even time by which the planets move (Terrestrial
/// Time).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Moment {
    days: f64,
    delta_t: f64,
}

impl Moment {
    /// The moment at which the clocks of a place that is `hours_from_utc` ahead show this date.
    #[must_use]
    pub fn new(date: Civil, hours_from_utc: f64) -> Self {
        Self {
            days: date.days() - hours_from_utc / 24.0,
            delta_t: delta_t(f64::from(date.year) + (f64::from(date.month) - 0.5) / 12.0),
        }
    }

    /// The same moment with another difference between Terrestrial and Universal Time, in seconds. This is for a
    /// comparison with a table that was made with another one.
    #[must_use]
    pub const fn with_delta_t(self, seconds: f64) -> Self {
        Self {
            delta_t: seconds,
            ..self
        }
    }

    /// Terrestrial Time minus Universal Time, in seconds.
    #[must_use]
    pub const fn delta_t(self) -> f64 {
        self.delta_t
    }

    /// The moment this many days later, or earlier when it is negative.
    #[must_use]
    pub fn later(self, days: f64) -> Self {
        Self {
            days: self.days + days,
            ..self
        }
    }

    /// Days of Universal Time since noon of 1 January 2000.
    pub(crate) const fn universal_days(self) -> f64 {
        self.days
    }

    /// Julian centuries of Terrestrial Time since noon of 1 January 2000, the unit of every formula here.
    pub(crate) fn centuries(self) -> f64 {
        (self.days + self.delta_t / SECONDS_OF_A_DAY) / 36_525.0
    }
}

/// Terrestrial minus Universal Time in seconds, for a year with its fraction.
///
/// F. Espenak and J. Meeus, Polynomial Expressions for Delta T, in Five Millennium Canon of Solar Eclipses (NASA
/// TP-2006-214141). Before 1900, where no [`Civil`] goes, this takes their parabola for all years. After 2050 it is a
/// forecast: nobody can know how the Earth will turn, and in 2281 it may be minutes wrong.
fn delta_t(year: f64) -> f64 {
    let since = |start: f64| year - start;
    let parabola = -20.0 + 32.0 * ((year - 1820.0) / 100.0) * ((year - 1820.0) / 100.0);
    if !(1900.0..2150.0).contains(&year) {
        parabola
    } else if year < 1920.0 {
        polynomial(
            since(1900.0),
            &[-2.79, 1.494_119, -0.059_893_9, 0.006_196_6, -0.000_197],
        )
    } else if year < 1941.0 {
        polynomial(since(1920.0), &[21.20, 0.844_93, -0.076_1, 0.002_093_6])
    } else if year < 1961.0 {
        polynomial(since(1950.0), &[29.07, 0.407, -1.0 / 233.0, 1.0 / 2547.0])
    } else if year < 1986.0 {
        polynomial(since(1975.0), &[45.45, 1.067, -1.0 / 260.0, -1.0 / 718.0])
    } else if year < 2005.0 {
        polynomial(
            since(2000.0),
            &[
                63.86,
                0.3345,
                -0.060_374,
                0.001_727_5,
                0.000_651_814,
                0.000_023_735_99,
            ],
        )
    } else if year < 2050.0 {
        polynomial(since(2000.0), &[62.92, 0.322_17, 0.005_589])
    } else {
        parabola - 0.5628 * (2150.0 - year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days(year: i32, month: u8, day: u8, hours: f64) -> f64 {
        Civil::new(year, month, day, hours * 3600.0)
            .expect("the date exists")
            .days()
    }

    #[test]
    fn the_days_are_counted_from_noon_of_the_first_day_of_2000() {
        // From the table of Julian days in Meeus, chapter 7, minus 2,451,545.
        for (found, table) in [
            (days(2000, 1, 1, 12.0), 0.0),
            (days(1999, 1, 1, 0.0), 2_451_179.5 - 2_451_545.0),
            (days(1987, 1, 27, 0.0), 2_446_822.5 - 2_451_545.0),
            (days(1988, 6, 19, 12.0), 2_447_332.0 - 2_451_545.0),
            (days(1900, 1, 1, 0.0), 2_415_020.5 - 2_451_545.0),
        ] {
            assert!((found - table).abs() < 1e-9, "{found} {table}");
        }
    }

    #[test]
    fn every_day_follows_the_one_before_it() {
        let mut before = days(2270, 12, 31, 0.0);
        for year in 2271..2305 {
            for month in 1..=12 {
                for day in 1..=days_of(year, month) {
                    let now = days(year, month, day, 0.0);
                    assert!((now - before - 1.0).abs() < 1e-9, "{year} {month} {day}");
                    before = now;
                }
            }
        }
    }

    #[test]
    fn a_date_that_does_not_exist_is_refused_by_its_part() {
        for (date, part) in [
            (Civil::new(999, 1, 1, 0.0), NotADate::Year),
            (Civil::new(3001, 1, 1, 0.0), NotADate::Year),
            (Civil::new(2281, 0, 1, 0.0), NotADate::Month),
            (Civil::new(2281, 13, 1, 0.0), NotADate::Month),
            (Civil::new(2281, 2, 29, 0.0), NotADate::Day),
            (Civil::new(2300, 2, 29, 0.0), NotADate::Day),
            (Civil::new(2281, 4, 31, 0.0), NotADate::Day),
            (Civil::new(2281, 4, 0, 0.0), NotADate::Day),
            (Civil::new(2281, 4, 1, -1.0), NotADate::Time),
            (Civil::new(2281, 4, 1, 86_400.0), NotADate::Time),
            (Civil::new(2281, 4, 1, f64::NAN), NotADate::Time),
        ] {
            assert_eq!(date, Err(part));
            assert!(part.to_string().contains(' '));
        }
        assert!(Civil::new(2284, 2, 29, 86_399.999).is_ok());
    }

    #[test]
    fn a_date_of_the_game_is_the_same_date_and_counts_its_months_from_0() {
        let of = |year, month, day, hour| Civil::from_game(year, month, day, hour);
        assert_eq!(of(2281, 9, 19, 21.5), Civil::new(2281, 10, 19, 77_400.0));
        // No such day in the real month: the day after the last one.
        assert_eq!(of(2281, 1, 30, 1.0), Civil::new(2281, 3, 2, 3_600.0));
        assert_eq!(of(2284, 1, 29, 1.0), Civil::new(2284, 2, 29, 3_600.0));
        // The hour runs over midnight, also at the end of a year.
        assert_eq!(of(2281, 11, 31, 24.5), Civil::new(2282, 1, 1, 1_800.0));
        assert_eq!(of(2281, 9, 19, 104.0), Civil::new(2281, 10, 23, 28_800.0));
    }

    #[test]
    fn a_date_that_the_game_cannot_have_is_refused() {
        for (date, part) in [
            (Civil::from_game(12, 0, 1, 0.0), NotADate::Year),
            (Civil::from_game(2281, 12, 1, 0.0), NotADate::Month),
            (Civil::from_game(2281, 255, 1, 0.0), NotADate::Month),
            (Civil::from_game(2281, 0, 0, 0.0), NotADate::Day),
            (Civil::from_game(2281, 0, 32, 0.0), NotADate::Day),
            (Civil::from_game(2281, 0, 1, -0.1), NotADate::Time),
            (Civil::from_game(2281, 0, 1, f64::INFINITY), NotADate::Time),
            (Civil::from_game(3000, 11, 31, 24.0), NotADate::Year),
        ] {
            assert_eq!(date, Err(part));
        }
    }

    #[test]
    fn the_clocks_of_a_place_in_the_west_are_behind() {
        let evening = Civil::new(2281, 10, 19, 18.0 * 3600.0).expect("the date exists");
        let next = Civil::new(2281, 10, 20, 2.0 * 3600.0).expect("the date exists");
        let there = Moment::new(evening, Place::LAS_VEGAS.hours_from_utc);
        assert!((there.universal_days() - Moment::new(next, 0.0).universal_days()).abs() < 1e-9);
    }

    #[test]
    fn the_two_times_differ_as_the_tables_say() {
        // Observed values from the page of the source, table 2; for 2021 from the Earth orientation centre (IERS).
        for (year, seconds, by) in [
            (1900.0, -3.0, 0.5),
            (1910.0, 10.0, 0.6),
            (1930.0, 24.0, 0.3),
            (1950.0, 29.0, 0.2),
            (1970.0, 40.2, 0.2),
            (1990.0, 56.9, 0.2),
            (2000.0, 63.8, 0.1),
            (2021.5, 69.4, 3.1),
        ] {
            assert!(
                (delta_t(year) - seconds).abs() < by,
                "{year}: {}",
                delta_t(year)
            );
        }
        // No step where one formula ends and the next begins.
        for border in [1920.0, 1941.0, 1961.0, 1986.0, 2005.0, 2050.0, 2150.0] {
            let step = delta_t(border) - delta_t(border - 1e-6);
            assert!(step.abs() < 1.0, "{border}: {step}");
        }
        assert!((delta_t(2281.8) - 662.6).abs() < 0.5);
    }

    #[test]
    fn a_year_on_a_border_takes_the_row_that_begins_there() {
        // Every row of the table begins at its border year, so the border year itself takes the new row and not the
        // one before it. The expected values are the rows themselves, after the same polynomial.
        let row =
            |year: f64, start: f64, coefficients: &[f64]| polynomial(year - start, coefficients);
        assert_eq!(
            delta_t(1920.0),
            row(1920.0, 1920.0, &[21.20, 0.844_93, -0.076_1, 0.002_093_6])
        );
        assert_eq!(
            delta_t(1941.0),
            row(1941.0, 1950.0, &[29.07, 0.407, -1.0 / 233.0, 1.0 / 2547.0])
        );
        assert_eq!(
            delta_t(1961.0),
            row(1961.0, 1975.0, &[45.45, 1.067, -1.0 / 260.0, -1.0 / 718.0])
        );
        assert_eq!(
            delta_t(1986.0),
            row(
                1986.0,
                2000.0,
                &[
                    63.86,
                    0.3345,
                    -0.060_374,
                    0.001_727_5,
                    0.000_651_814,
                    0.000_023_735_99
                ],
            )
        );
        assert_eq!(
            delta_t(2005.0),
            row(2005.0, 2000.0, &[62.92, 0.322_17, 0.005_589])
        );
        let centuries = (2050.0 - 1820.0) / 100.0;
        assert_eq!(
            delta_t(2050.0),
            -20.0 + 32.0 * centuries * centuries - 0.5628 * (2150.0 - 2050.0)
        );
    }
}
