// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-backup
//! Civil dates and the compact UTC id form, as pure functions of whole seconds since the Unix epoch: the snapshot id
//! format and the day arithmetic that pruning needs.

const DAY: i64 = 86_400;

/// Days since 1970-01-01 of the date `y`-`m`-`d` (proleptic Gregorian calendar; `m` 1 to 12).
#[must_use]
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The date `(year, month, day)` of `z` days since 1970-01-01.
#[must_use]
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Whether `year` has a 29th of February.
#[must_use]
pub fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The days of month `month` (1 to 12) of `year`; 0 for any other month.
#[must_use]
pub fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// `secs` since the epoch as `YYYYMMDDTHHMMSSZ`.
#[must_use]
pub fn format_utc(secs: i64) -> String {
    let (y, m, d) = civil_from_days(secs.div_euclid(DAY));
    let rest = secs.rem_euclid(DAY);
    format!(
        "{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

fn field(text: &str, from: usize, len: usize) -> Option<i64> {
    let part = text.get(from..from + len)?;
    part.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| part.parse().ok())?
}

/// The seconds since the epoch of a `YYYYMMDDTHHMMSSZ` id (anything after the `Z` is ignored), or `None` when the
/// text is not such an id or names a date or time that does not exist.
#[must_use]
pub fn parse_utc(text: &str) -> Option<i64> {
    if text.len() < 16 || text.as_bytes()[8] != b'T' || text.as_bytes()[15] != b'Z' {
        return None;
    }
    let (y, mo, d) = (field(text, 0, 4)?, field(text, 4, 2)?, field(text, 6, 2)?);
    let (h, mi, s) = (field(text, 9, 2)?, field(text, 11, 2)?, field(text, 13, 2)?);
    if !(1..=12).contains(&mo) || !(1..=days_in_month(y, mo)).contains(&d) {
        return None;
    }
    if h > 23 || mi > 59 || s > 59 {
        return None;
    }
    Some(days_from_civil(y, mo, d) * DAY + h * 3600 + mi * 60 + s)
}

/// The day number (days since the epoch, rounded down) of `secs`.
#[must_use]
pub fn day_of(secs: i64) -> i64 {
    secs.div_euclid(DAY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// The slow, plain way: count years and months from 1970 one at a time.
    fn reference_days(y: i64, m: i64, d: i64) -> i64 {
        let mut days = 0;
        if y >= 1970 {
            for year in 1970..y {
                days += if is_leap(year) { 366 } else { 365 };
            }
        } else {
            for year in y..1970 {
                days -= if is_leap(year) { 366 } else { 365 };
            }
        }
        for month in 1..m {
            days += days_in_month(y, month);
        }
        days + d - 1
    }

    /// The slow, plain way back: walk day by day from the epoch.
    fn reference_civil(days: i64) -> (i64, i64, i64) {
        let (mut y, mut m, mut d) = (1970, 1, 1);
        let step = if days >= 0 { 1 } else { -1 };
        for _ in 0..days.abs() {
            if step == 1 {
                d += 1;
                if d > days_in_month(y, m) {
                    d = 1;
                    m += 1;
                    if m > 12 {
                        m = 1;
                        y += 1;
                    }
                }
            } else {
                d -= 1;
                if d < 1 {
                    m -= 1;
                    if m < 1 {
                        m = 12;
                        y -= 1;
                    }
                    d = days_in_month(y, m);
                }
            }
        }
        (y, m, d)
    }

    #[test]
    fn the_epoch_is_the_first_of_january_1970() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
    }

    #[test]
    fn known_dates_have_known_day_numbers() {
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(days_from_civil(2024, 2, 29), 19_782);
        assert_eq!(civil_from_days(19_783), (2024, 3, 1));
        assert_eq!(days_from_civil(1969, 12, 31), -1);
    }

    #[test]
    fn leap_years_follow_the_four_hundred_year_rule() {
        assert!(is_leap(2000) && is_leap(2024) && is_leap(1600));
        assert!(!is_leap(1900) && !is_leap(2023) && !is_leap(2100));
    }

    #[test]
    fn months_have_their_days_and_february_follows_the_leap_rule() {
        let lengths: Vec<i64> = (1..=12).map(|m| days_in_month(2023, m)).collect();
        assert_eq!(lengths, [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2024, 0), 0);
        assert_eq!(days_in_month(2024, 13), 0);
    }

    #[test]
    fn a_time_is_written_as_year_month_day_t_hour_minute_second_z() {
        assert_eq!(format_utc(0), "19700101T000000Z");
        assert_eq!(format_utc(1_700_000_000), "20231114T221320Z");
        assert_eq!(format_utc(86_399), "19700101T235959Z");
        assert_eq!(format_utc(-1), "19691231T235959Z");
    }

    #[test]
    fn a_written_time_is_read_back_and_anything_after_the_z_is_ignored() {
        assert_eq!(parse_utc("20231114T221320Z"), Some(1_700_000_000));
        assert_eq!(parse_utc("20240229T235959Z-02"), Some(1_709_251_199));
    }

    #[test]
    fn text_that_is_not_an_id_is_refused() {
        for bad in [
            "",
            "2023",
            "20231114T22132",
            "20231114X221320Z",
            "20231114T221320X",
            "2023111aT221320Z",
            "20231114T22a320Z",
            "+0231114T221320Z",
        ] {
            assert_eq!(parse_utc(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_date_or_time_that_does_not_exist_is_refused() {
        for bad in [
            "20231314T221320Z",
            "20230014T221320Z",
            "20231100T221320Z",
            "20231132T221320Z",
            "20230229T000000Z",
            "20230431T000000Z",
            "19000229T000000Z",
            "20231114T240000Z",
            "20231114T251320Z",
            "20231114T226020Z",
            "20231114T221360Z",
        ] {
            assert_eq!(parse_utc(bad), None, "{bad}");
        }
        assert!(parse_utc("20240229T000000Z").is_some());
        assert!(parse_utc("20000229T000000Z").is_some());
    }

    #[test]
    fn a_text_with_a_multibyte_character_in_a_field_is_refused_and_does_not_panic() {
        assert_eq!(parse_utc("2023111\u{e9}T221320Z"), None);
        assert_eq!(parse_utc("20231114T2213\u{e9}0Z"), None);
    }

    #[test]
    fn the_day_number_rounds_down_also_before_the_epoch() {
        assert_eq!(day_of(0), 0);
        assert_eq!(day_of(86_399), 0);
        assert_eq!(day_of(86_400), 1);
        assert_eq!(day_of(-1), -1);
        assert_eq!(day_of(-86_400), -1);
        assert_eq!(day_of(-86_401), -2);
    }

    proptest! {
        #[test]
        fn the_day_count_agrees_with_counting_years_and_months_one_at_a_time(
            y in 1600_i64..2500, m in 1_i64..=12, d in 1_i64..=28
        ) {
            prop_assert_eq!(days_from_civil(y, m, d), reference_days(y, m, d));
        }

        #[test]
        fn the_date_of_a_day_agrees_with_walking_day_by_day_from_the_epoch(days in -60_000_i64..60_000) {
            prop_assert_eq!(civil_from_days(days), reference_civil(days));
        }

        #[test]
        fn a_day_number_survives_the_trip_through_a_date(days in -2_000_000_i64..2_000_000) {
            let (y, m, d) = civil_from_days(days);
            prop_assert!((1..=days_in_month(y, m)).contains(&d));
            prop_assert_eq!(days_from_civil(y, m, d), days);
        }

        #[test]
        fn a_time_survives_the_trip_through_its_id(secs in -62_000_000_000_i64..250_000_000_000) {
            // Years 0001 to 9999 only: the id has four digits for the year.
            prop_assert_eq!(parse_utc(&format_utc(secs)), Some(secs));
        }

        #[test]
        fn ids_of_later_times_sort_after_ids_of_earlier_times(
            a in 0_i64..250_000_000_000, b in 0_i64..250_000_000_000
        ) {
            prop_assert_eq!(a.cmp(&b), format_utc(a).cmp(&format_utc(b)));
        }

        #[test]
        fn the_parser_never_panics_on_any_text(text in "\\PC{0,24}") {
            let _ = parse_utc(&text);
        }

        #[test]
        fn the_day_of_a_time_is_its_date_at_midnight(secs in -1_000_000_000_000_i64..1_000_000_000_000) {
            let day = day_of(secs);
            prop_assert!(day * DAY <= secs && secs < (day + 1) * DAY);
        }
    }
}
