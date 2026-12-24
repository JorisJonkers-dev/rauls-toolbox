// SPDX-License-Identifier: GPL-3.0-only
//! A calendar day, as the history stores it (`2026-12-24`) and as a reader sees it (`24 December 2026`).

use serde::{Deserialize, Serialize};
use std::fmt;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A day that exists. Days compare by time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

fn leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

fn days_in(year: u16, month: u8) -> u8 {
    match month {
        2 if leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// Parses `YYYY-MM-DD`.
    ///
    /// # Errors
    /// When the text has another form, or there is no such day.
    pub fn parse(text: &str) -> Result<Self, String> {
        let wrong = || format!("`{text}` is not a day; write YYYY-MM-DD");
        let form = text.len() == 10
            && text.bytes().enumerate().all(|(i, b)| match i {
                4 | 7 => b == b'-',
                _ => b.is_ascii_digit(),
            });
        if !form {
            return Err(wrong());
        }
        let year = text[..4].parse().map_err(|_| wrong())?;
        let month = text[5..7].parse().map_err(|_| wrong())?;
        let day = text[8..].parse().map_err(|_| wrong())?;
        if (1..=12).contains(&month) && (1..=days_in(year, month)).contains(&day) {
            Ok(Date { year, month, day })
        } else {
            Err(wrong())
        }
    }

    /// The number of the day since the start of the year 0, so that the difference of two days is the time between
    /// them.
    #[must_use]
    pub fn number(self) -> usize {
        let years = usize::from(self.year);
        // The years before this one that had a 29 February; the year 0 is one.
        let leaps = years.div_ceil(4) - years.div_ceil(100) + years.div_ceil(400);
        let months: usize = (1..self.month)
            .map(|m| usize::from(days_in(self.year, m)))
            .sum();
        years * 365 + leaps + months + usize::from(self.day) - 1
    }

    /// The day as a reader sees it.
    #[must_use]
    pub fn words(self) -> String {
        let month = MONTHS[usize::from(self.month) - 1];
        format!("{} {month} {}", self.day, self.year)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl TryFrom<String> for Date {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        Date::parse(&text)
    }
}

impl From<Date> for String {
    fn from(d: Date) -> String {
        d.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};

    #[test]
    fn a_day_that_does_not_exist_or_has_another_form_is_refused() {
        covers(&[ids::history::series::DATE]);
        for good in ["2026-12-24", "2024-02-29", "2000-02-29", "0001-01-01"] {
            assert_eq!(Date::parse(good).unwrap().to_string(), good);
        }
        for bad in [
            "2026-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-13-01",
            "2026-00-10",
            "2026-01-00",
            "2026-1-01",
            "24-12-2026",
            "2026-12-24T",
            "2026/12/24",
            " 026-12-24",
            "+026-12-24",
            "٢٠٢٦-",
            "",
        ] {
            let e = Date::parse(bad).unwrap_err();
            assert!(e.contains("write YYYY-MM-DD"), "{bad}: {e}");
        }
    }

    #[test]
    fn the_number_of_a_day_counts_every_day_between() {
        covers(&[ids::history::series::DATE]);
        let n = |d: &str| Date::parse(d).unwrap().number();
        for (from, to, days) in [
            ("2026-12-24", "2026-12-25", 1),
            ("2026-12-31", "2027-01-01", 1),
            ("2024-02-28", "2024-03-01", 2),
            ("2026-02-28", "2026-03-01", 1),
            ("1900-02-28", "1900-03-01", 1),
            ("2000-01-01", "2001-01-01", 366),
            ("1970-01-01", "2026-12-24", 20_811),
        ] {
            assert_eq!(n(to) - n(from), days, "{from} to {to}");
        }
    }

    #[test]
    fn a_reader_sees_the_month_in_words() {
        covers(&[ids::history::series::DATE]);
        let words = |d: &str| Date::parse(d).unwrap().words();
        assert_eq!(words("2026-12-04"), "4 December 2026");
        assert_eq!(words("2027-01-31"), "31 January 2027");
    }
}
