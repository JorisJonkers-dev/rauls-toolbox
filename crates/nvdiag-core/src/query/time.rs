// SPDX-License-Identifier: GPL-3.0-only

//! Points in time as a log writes them.

use std::time::Duration;

/// A point in time, compared by when it is and not by how it was written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment {
    /// Seconds since 1970-01-01 in UTC.
    seconds: i64,
    /// The rest, in nanoseconds.
    nanos: u32,
}

/// The days before each month in a year without a leap day, and in the whole year.
const BEFORE: [i64; 13] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365];

fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The days from 1970-01-01 to a day, or `None` when there is no such day. The year has four digits.
fn days_since_1970(year: i64, month: i64, day: i64) -> Option<i64> {
    let index = usize::try_from(month - 1).ok()?;
    let (before, after) = (*BEFORE.get(index)?, *BEFORE.get(index + 1)?);
    let leap = i64::from(is_leap(year));
    if !(1..=after - before + if month == 2 { leap } else { 0 }).contains(&day) {
        return None;
    }
    // The leap days up to the end of a year, counted from the year 0.
    let leaps = |year: i64| year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
    let years = (year - 1970) * 365 + leaps(year - 1) - leaps(1969);
    Some(years + before + if month > 2 { leap } else { 0 } + day - 1)
}

/// Takes `len` digits from the front of `text`.
fn digits(text: &mut &str, len: usize) -> Option<i64> {
    let (head, tail) = text.split_at_checked(len)?;
    if !head.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    *text = tail;
    head.parse().ok()
}

fn skip(text: &mut &str, wanted: char) -> Option<()> {
    *text = text.strip_prefix(wanted)?;
    Some(())
}

impl Moment {
    /// The moment `seconds` after 1970-01-01 in UTC.
    #[must_use]
    pub const fn from_unix(seconds: i64) -> Self {
        Self { seconds, nanos: 0 }
    }

    /// The moment `by` earlier, in whole seconds.
    #[must_use]
    pub fn earlier(self, by: Duration) -> Self {
        Self {
            seconds: self
                .seconds
                .saturating_sub(i64::try_from(by.as_secs()).unwrap_or(i64::MAX)),
            nanos: self.nanos,
        }
    }

    /// Reads a time such as `2026-12-23T14:02:11.482Z` or `2026-12-23T15:02:11+01:00`.
    ///
    /// Returns `None` when the text has another form, has no zone, or names a day or an hour
    /// that does not exist.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut rest = text;
        let year = digits(&mut rest, 4)?;
        skip(&mut rest, '-')?;
        let month = digits(&mut rest, 2)?;
        skip(&mut rest, '-')?;
        let day = digits(&mut rest, 2)?;
        rest = rest.strip_prefix(['T', 't'])?;
        let hour = digits(&mut rest, 2)?;
        skip(&mut rest, ':')?;
        let minute = digits(&mut rest, 2)?;
        skip(&mut rest, ':')?;
        let second = digits(&mut rest, 2)?;
        let days = days_since_1970(year, month, day)?;
        if hour > 23 || minute > 59 || second > 60 {
            return None;
        }
        let mut nanos = 0;
        if let Some(fraction) = rest.strip_prefix('.') {
            let len = fraction.bytes().take_while(u8::is_ascii_digit).count();
            if len == 0 {
                return None;
            }
            // Digits beyond the nanosecond are left out.
            let padded = format!("{:0<9}", &fraction[..len.min(9)]);
            nanos = padded.parse().ok()?;
            rest = &fraction[len..];
        }
        let offset = if rest.eq_ignore_ascii_case("z") {
            0
        } else {
            let sign = if rest.starts_with('-') { -1 } else { 1 };
            rest = rest.strip_prefix(['+', '-'])?;
            let hours = digits(&mut rest, 2)?;
            skip(&mut rest, ':')?;
            let minutes = digits(&mut rest, 2)?;
            if hours > 23 || minutes > 59 || !rest.is_empty() {
                return None;
            }
            sign * (hours * 3600 + minutes * 60)
        };
        let seconds = days * 86_400 + hour * 3600 + minute * 60 + second - offset;
        if second == 60 {
            // A leap second exists only at the end of a day in UTC. It counts as the last moment of that day.
            return (seconds.rem_euclid(86_400) == 0).then_some(Self {
                seconds: seconds - 1,
                nanos: 999_999_999,
            });
        }
        Some(Self { seconds, nanos })
    }
}

#[cfg(test)]
mod tests {
    use super::{Moment, days_since_1970};

    #[test]
    fn days_follow_each_other_through_every_kind_of_year() {
        let mut next = -719_528;
        for year in 0..=2401 {
            for month in 1..=12 {
                let mut day = 1;
                while let Some(days) = days_since_1970(year, month, day) {
                    assert_eq!(days, next, "{year}-{month}-{day}");
                    next += 1;
                    day += 1;
                }
                let february = if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                    29
                } else {
                    28
                };
                let last = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
                assert_eq!(
                    Some(&(day - 1)),
                    last.get(usize::try_from(month - 1).unwrap())
                );
            }
        }
        assert_eq!(days_since_1970(1970, 1, 1), Some(0));
        assert_eq!(days_since_1970(2000, 3, 1), Some(11_017));
        assert_eq!(
            (
                days_since_1970(2026, 0, 1),
                days_since_1970(2026, 13, 1),
                days_since_1970(2026, 1, 0)
            ),
            (None, None, None)
        );
    }

    #[test]
    fn the_same_moment_in_two_zones_is_equal() {
        assert_eq!(
            Moment::parse("2026-12-23T14:02:11Z"),
            Moment::parse("2026-12-23T15:02:11+01:00")
        );
        assert_eq!(
            Moment::parse("2026-12-23T23:30:00-01:00"),
            Moment::parse("2026-12-24T00:30:00Z")
        );
    }

    #[test]
    fn a_moment_can_be_counted_back_from_the_clock() {
        let noon = Moment::parse("2026-12-23T12:00:00Z").unwrap();
        assert_eq!(Moment::from_unix(1_798_027_200), noon);
        assert_eq!(
            Some(noon.earlier(std::time::Duration::from_mins(10))),
            Moment::parse("2026-12-23T11:50:00Z")
        );
        assert_eq!(
            Moment::parse("2026-12-23T12:00:00.5Z")
                .map(|half| half.earlier(std::time::Duration::from_secs(1))),
            Moment::parse("2026-12-23T11:59:59.5Z")
        );
        assert!(noon.earlier(std::time::Duration::MAX) < noon);
    }

    #[test]
    fn a_fraction_orders_within_the_second() {
        let whole = Moment::parse("2026-12-23T14:02:11Z").unwrap();
        let short = Moment::parse("2026-12-23T14:02:11.5Z").unwrap();
        let long = Moment::parse("2026-12-23T14:02:11.500000001Z").unwrap();
        assert!(whole < short && short < long);
        assert_eq!(Some(short), Moment::parse("2026-12-23T14:02:11.500Z"));
    }

    #[test]
    fn a_time_that_does_not_exist_or_has_no_zone_is_refused() {
        for text in [
            "",
            "2026-12-23",
            "2026-12-23T14:02:11",
            "2026-02-29T00:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-12-23T24:00:00Z",
            "2026-12-23T14:02:11.Z",
            "2026-12-23T14:02:60Z",
            "2026-12-31T23:59:61Z",
            "2026-12-23T14:02:11+1:00",
            "2026-12-23T14:02:11Zulu",
            "\u{661}026-12-23T14:02:11Z",
        ] {
            assert_eq!(Moment::parse(text), None, "{text}");
        }
        assert!(Moment::parse("2028-02-29T00:00:00Z").is_some());
    }

    #[test]
    fn every_form_of_the_standard_is_read() {
        for (text, same) in [
            ("2026-12-23t14:02:11z", "2026-12-23T14:02:11Z"),
            ("2026-12-31T23:59:60.5Z", "2026-12-31T23:59:59.999999999Z"),
            (
                "2027-01-01T00:59:60+01:00",
                "2026-12-31T23:59:59.999999999Z",
            ),
            ("2026-12-23T14:02:11.5+01:00", "2026-12-23T13:02:11.5Z"),
            ("2026-12-23T19:32:11+05:30", "2026-12-23T14:02:11Z"),
            (
                "2026-12-23T14:02:11.1234567899Z",
                "2026-12-23T14:02:11.123456789Z",
            ),
        ] {
            assert!(Moment::parse(text).is_some(), "{text}");
            assert_eq!(Moment::parse(text), Moment::parse(same), "{text}");
        }
    }
}
