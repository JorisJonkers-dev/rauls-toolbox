// SPDX-License-Identifier: GPL-3.0-only

//! The retry and quarantine rules of `docs/testing.md` and ADR 0051, checked by
//! `cargo xtask lint`.
//!
//! 1. `.config/nextest.toml` holds a `retries` other than `0` only in a table whose comments
//!    carry a line `Retries: YYYY-MM-DD <reason>` and either that date is at most 14 days old or
//!    the comments name a record: a tracked file under `docs/adr/` or an issue as `#<number>`.
//!    The comments are the block directly above the table header and the comment lines inside
//!    the table. A later nextest syntax for retries that is not a plain number is read the same
//!    way: only the literal `0` is free.
//! 2. Every `#[ignore]` in a Rust file of `crates/` and `engine/crates/` has a reason string:
//!    `#[ignore = "..."]`. Only lines that start with the attribute are read, so an attribute
//!    inside a string literal that starts the line with a quotation mark is not seen; one in a
//!    raw string, at the start of a line, is.
//!
//! What no program can check: that a quarantined test is gone after 14 days (the reason carries
//! the issue), and that a test checks one behaviour.

use std::path::Path;

use crate::provenance_rows::is_iso_date;

/// The nextest configuration.
const NEXTEST_FILE: &str = ".config/nextest.toml";
/// How old a retry date may be without a record, in days.
const MAX_AGE_DAYS: i64 = 14;

/// Days since 1970-01-01 of an ISO date, or `None` when the text is not one.
#[must_use]
pub fn days_since_epoch(date: &str) -> Option<i64> {
    if !is_iso_date(date) {
        return None;
    }
    let mut parts = date.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    // The civil-from-days algorithm of Howard Hinnant, inverted.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

/// The number of the issue in a `#<number>` word of a comment, if there is one.
fn names_issue(comment: &str) -> bool {
    comment.split_whitespace().any(|word| {
        let word = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '#');
        word.strip_prefix('#')
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    })
}

/// Whether a comment names a tracked decision record under `docs/adr/`.
fn names_record(comment: &str, tracked: &[String]) -> bool {
    comment.split_whitespace().any(|word| {
        let word = word.trim_matches(|c: char| c == ',' || c == ';' || c == '(' || c == ')');
        word.starts_with("docs/adr/") && tracked.iter().any(|path| path == word)
    })
}

/// Checks the text of the nextest configuration. `today` is in days since the epoch;
/// `tracked` holds the tracked paths.
#[must_use]
pub fn check_nextest(text: &str, today: i64, tracked: &[String]) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut problems = Vec::new();
    let mut header_lines: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim_start().starts_with('['))
        .map(|(index, _)| index)
        .collect();
    header_lines.push(lines.len());
    for pair in header_lines.windows(2) {
        let (header, end) = (pair[0], pair[1]);
        let mut comments: Vec<&str> = Vec::new();
        let mut above = header;
        while above > 0 && lines[above - 1].trim_start().starts_with('#') {
            above -= 1;
            comments.push(lines[above]);
        }
        let mut retry_line = None;
        for (offset, line) in lines[header + 1..end].iter().enumerate() {
            let line = line.trim();
            if line.starts_with('#') {
                comments.push(line);
            } else if let Some(value) = line.strip_prefix("retries")
                && let Some(value) = value.trim_start().strip_prefix('=')
                && value.split('#').next().unwrap_or("").trim() != "0"
            {
                retry_line = Some(header + 1 + offset + 1);
            }
        }
        let Some(at) = retry_line else { continue };
        let stated = comments
            .iter()
            .find_map(|comment| {
                comment
                    .trim_start_matches('#')
                    .trim()
                    .strip_prefix("Retries:")
            })
            .map(str::trim);
        let date = stated.and_then(|rest| rest.split_whitespace().next());
        let age = date.and_then(days_since_epoch).map(|days| today - days);
        let reason = stated.is_some_and(|rest| rest.split_whitespace().count() > 1);
        let recorded = comments
            .iter()
            .any(|comment| names_record(comment, tracked) || names_issue(comment));
        if age.is_none() || !reason {
            problems.push(format!(
                "{NEXTEST_FILE}:{at}: `retries` needs a comment `# Retries: YYYY-MM-DD <reason>` above the \
                 table (ADR 0051)"
            ));
        } else if age.is_some_and(|age| age > MAX_AGE_DAYS) && !recorded {
            problems.push(format!(
                "{NEXTEST_FILE}:{at}: the retry was dated {} days ago and names no record; fix the test, \
                 or name an issue (`#<number>`) or a record under docs/adr/",
                age.unwrap_or_default()
            ));
        }
    }
    problems
}

/// The `#[ignore]` attributes of a Rust file: `(line, has a reason)`.
#[must_use]
pub fn ignores(text: &str) -> Vec<(usize, bool)> {
    text.lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let rest = line.trim_start().strip_prefix("#[ignore")?;
            let rest = rest.trim_start();
            let reasoned = rest.strip_prefix('=').is_some_and(|value| {
                let value = value.trim_start();
                ["\"", "'"].iter().any(|quote| {
                    value
                        .strip_prefix(quote)
                        .is_some_and(|v| !v.starts_with(quote))
                })
            });
            // `#[ignore_me]` and the like are other attributes.
            (rest.starts_with(']') || rest.starts_with('=')).then_some((index + 1, reasoned))
        })
        .collect()
}

/// Whether a path is a Rust file of the two crate folders.
fn is_crate_source(path: &str) -> bool {
    (path.starts_with("crates/") || path.starts_with("engine/crates/"))
        && Path::new(path).extension().is_some_and(|e| e == "rs")
}

/// Checks the `#[ignore]` attributes of `(path, text)` pairs; returns the problems and the
/// number of attributes read.
#[must_use]
pub fn check_ignores(files: &[(String, String)]) -> (Vec<String>, usize) {
    let (mut problems, mut count) = (Vec::new(), 0);
    for (path, text) in files.iter().filter(|(path, _)| is_crate_source(path)) {
        for (line, reasoned) in ignores(text) {
            count += 1;
            if !reasoned {
                problems.push(format!(
                    "{path}:{line}: `#[ignore]` has no reason; write `#[ignore = \"<why, and the issue>\"]` \
                     (docs/testing.md)"
                ));
            }
        }
    }
    (problems, count)
}

/// Reads the tracked tree and checks both rules; prints the count of ignored tests.
#[must_use]
pub fn check_tracked(root: &Path, tracked: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    if let Ok(text) = std::fs::read_to_string(root.join(NEXTEST_FILE)) {
        let today = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| {
                i64::try_from(since.as_secs() / 86_400).unwrap_or(0)
            });
        problems.extend(check_nextest(&text, today, tracked));
    }
    let files: Vec<(String, String)> = tracked
        .iter()
        .filter(|path| is_crate_source(path))
        .filter_map(|path| Some((path.clone(), std::fs::read_to_string(root.join(path)).ok()?)))
        .collect();
    let (found, count) = check_ignores(&files);
    eprintln!("ignored tests: {count}, {} without a reason", found.len());
    problems.extend(found);
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days(date: &str) -> i64 {
        days_since_epoch(date).expect("a date")
    }

    fn record() -> Vec<String> {
        vec!["docs/adr/0051-made-up.md".to_owned()]
    }

    const TODAY: &str = "2026-12-14";

    #[test]
    fn dates_count_days() {
        assert_eq!(days("1970-01-01"), 0);
        assert_eq!(days("1970-03-01"), 59);
        assert_eq!(days("2000-03-01"), 11_017);
        assert_eq!(days("2026-12-14") - days("2026-11-30"), 14);
        assert_eq!(days_since_epoch("2026-13-01"), None);
        assert_eq!(days_since_epoch("soon"), None);
    }

    #[test]
    fn no_retries_and_zero_retries_need_nothing() {
        let text = "[profile.ci]\nretries = 0\nfail-fast = false\n";
        assert_eq!(check_nextest(text, days(TODAY), &[]), Vec::<String>::new());
    }

    #[test]
    fn a_retry_with_a_fresh_dated_reason_passes() {
        let text = "# Retries: 2026-12-10 the listing bound under load\n[[profile.default.overrides]]\nfilter = \"test(=a)\"\nretries = 1\n";
        assert_eq!(check_nextest(text, days(TODAY), &[]), Vec::<String>::new());
    }

    #[test]
    fn a_retry_with_no_comment_is_refused_with_its_line() {
        let text = "[[profile.default.overrides]]\nfilter = \"test(=a)\"\nretries = 1\n";
        let problems = check_nextest(text, days(TODAY), &[]);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains(".config/nextest.toml:3"));
    }

    #[test]
    fn an_old_retry_needs_an_issue_or_a_record() {
        let old = "# Retries: 2026-10-01 slow disk\n[[profile.default.overrides]]\nretries = 2\n";
        assert_eq!(check_nextest(old, days(TODAY), &[]).len(), 1);
        let issue =
            "# Retries: 2026-10-01 slow disk, #123\n[[profile.default.overrides]]\nretries = 2\n";
        assert_eq!(check_nextest(issue, days(TODAY), &[]), Vec::<String>::new());
        let adr = "# Retries: 2026-10-01 slow disk\n# docs/adr/0051-made-up.md\n[[profile.default.overrides]]\nretries = 2\n";
        assert_eq!(
            check_nextest(adr, days(TODAY), &record()),
            Vec::<String>::new()
        );
        // A record that is not tracked does not count.
        assert_eq!(check_nextest(adr, days(TODAY), &[]).len(), 1);
    }

    #[test]
    fn a_comment_inside_the_table_counts_and_one_for_another_table_does_not() {
        let inside = "[[profile.default.overrides]]\n# Retries: 2026-12-13 load\nretries = 1\n";
        assert_eq!(
            check_nextest(inside, days(TODAY), &[]),
            Vec::<String>::new()
        );
        let other = "# Retries: 2026-12-13 load\n[profile.a]\nfail-fast = true\n\n[profile.b]\nretries = 1\n";
        assert_eq!(check_nextest(other, days(TODAY), &[]).len(), 1);
    }

    #[test]
    fn a_date_without_a_reason_or_a_broken_date_is_refused() {
        let bare = "# Retries: 2026-12-13\n[profile.a]\nretries = 1\n";
        assert_eq!(check_nextest(bare, days(TODAY), &[]).len(), 1);
        let broken = "# Retries: yesterday because\n[profile.a]\nretries = 1\n";
        assert_eq!(check_nextest(broken, days(TODAY), &[]).len(), 1);
    }

    #[test]
    fn a_retry_table_form_is_not_free() {
        let text = "[profile.a]\nretries = { backoff = \"fixed\", count = 2 }\n";
        assert_eq!(check_nextest(text, days(TODAY), &[]).len(), 1);
    }

    #[test]
    fn an_ignore_needs_a_reason_string() {
        let text = "#[test]\n#[ignore]\nfn a() {}\n    #[ignore = \"slow, #4\"]\n    fn b() {}\n#[ignore = \"\"]\nfn c() {}\n#[ignore_me]\n";
        assert_eq!(ignores(text), vec![(2, false), (4, true), (6, false)]);
    }

    #[test]
    fn ignores_are_read_in_the_crate_folders_only_and_counted() {
        let files = [
            (
                "crates/made-up/tests/a.rs".to_owned(),
                "#[ignore]\nfn a() {}\n".to_owned(),
            ),
            (
                "engine/crates/made-up/src/lib.rs".to_owned(),
                "#[ignore = \"why\"]\nfn b() {}\n".to_owned(),
            ),
            ("xtask/src/x.rs".to_owned(), "#[ignore]\n".to_owned()),
            (
                "crates/made-up/README.md".to_owned(),
                "#[ignore]\n".to_owned(),
            ),
        ];
        let (problems, count) = check_ignores(&files);
        assert_eq!(count, 2);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("crates/made-up/tests/a.rs:1"));
    }

    #[test]
    fn an_ignore_in_a_string_that_starts_with_a_quote_is_not_seen() {
        assert_eq!(ignores("\"#[test]\\n#[ignore]\\n\"\n"), vec![]);
    }
}
