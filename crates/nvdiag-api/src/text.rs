// SPDX-License-Identifier: GPL-3.0-only

//! The outcome of `logs` as text for a terminal.

use std::fmt::Write as _;

use nvdiag_contract::log::LogRecord;
use serde::Serialize;

use crate::logs::{LogsOutcome, Unreadable};

/// Adds `text` with every control character written out. A mod or a tool can put anything in a log, and a terminal
/// obeys what it is sent.
fn push(out: &mut String, text: &str) {
    for c in text.chars() {
        if c.is_control() {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
}

fn push_pair(out: &mut String, key: &str, value: &str) {
    out.push(' ');
    push(out, key);
    out.push('=');
    // A bare `-` stands for a key that is missing.
    let quote = value.is_empty() || value == "-" || value.contains(char::is_whitespace);
    if quote {
        out.push('"');
    }
    push(out, value);
    if quote {
        out.push('"');
    }
}

fn plain(value: &impl Serialize) -> Vec<(String, String)> {
    let Ok(serde_json::Value::Object(object)) = serde_json::to_value(value) else {
        return Vec::new();
    };
    object
        .into_iter()
        .map(|(key, value)| match value {
            serde_json::Value::String(text) => (key, text),
            other => (key, other.to_string()),
        })
        .collect()
}

/// One record on one line: when, how serious, where, what, and its values.
pub fn line(record: &LogRecord) -> String {
    let mut out = String::new();
    push(&mut out, &record.ts);
    let _ = write!(out, " {:5}", record.level.as_str());
    if !record.target.is_empty() {
        out.push(' ');
        push(&mut out, &record.target);
        out.push(':');
    }
    out.push(' ');
    push(&mut out, &record.msg);
    for (key, value) in plain(&record.common)
        .into_iter()
        .chain(plain(&record.fields))
    {
        push_pair(&mut out, &key, &value);
    }
    if let Some(repeated) = record.repeated {
        let _ = write!(out, " ({repeated} times)");
    }
    out
}

/// What could not be read, on one line.
pub fn fault(bad: &Unreadable) -> String {
    let (before, after) = match bad.lines {
        Some(1) => ("1 line of ".to_owned(), " was skipped: "),
        Some(lines) => (format!("{lines} lines of "), " were skipped: "),
        None => (String::new(), " could not be read: "),
    };
    let mut out = before;
    push(&mut out, &bad.file);
    out.push_str(after);
    push(&mut out, &bad.reason);
    out
}

/// The outcome as text: the records or the counts, one per line, then what was left out.
#[must_use]
pub fn text(outcome: &LogsOutcome) -> String {
    let mut lines: Vec<String> = Vec::new();
    if outcome.count_by.is_empty() {
        lines.extend(outcome.records.iter().map(line));
        let shown = u64::try_from(outcome.records.len()).unwrap_or(u64::MAX);
        if outcome.matched > shown {
            lines.push(format!(
                "{} older records are not shown",
                outcome.matched - shown
            ));
        }
    } else {
        for count in &outcome.counts {
            let mut out = count.count.to_string();
            for (key, value) in outcome.count_by.iter().zip(&count.values) {
                if let Some(value) = value {
                    push_pair(&mut out, key, value);
                } else {
                    out.push(' ');
                    push(&mut out, key);
                    out.push_str("=-");
                }
            }
            lines.push(out);
        }
        let shown = u64::try_from(outcome.counts.len()).unwrap_or(u64::MAX);
        if outcome.groups > shown {
            lines.push(format!(
                "{} lower counts are not shown",
                outcome.groups - shown
            ));
        }
    }
    if outcome.matched == 0 {
        lines.push("no record matches".to_owned());
    }
    lines.extend(outcome.unreadable.iter().map(fault));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use nvdiag_contract::log::{Level, LogRecord};
    use serde_json::json;

    use super::*;
    use crate::logs::{LogCount, Unreadable};

    #[test]
    fn a_record_is_one_line_and_cannot_steer_the_terminal() {
        let mut record = LogRecord::new("t", Level::Warn, "a::b", "over\u{1b}[2J\nbudget");
        record.common.mod_id = Some("doors".to_owned());
        record.fields.insert("hook".to_owned(), json!("big damage"));
        record.fields.insert("us".to_owned(), json!(412));
        record.repeated = Some(3);
        assert_eq!(
            line(&record),
            r#"t warn  a::b: over\u{1b}[2J\nbudget mod=doors hook="big damage" us=412 (3 times)"#
        );
    }

    #[test]
    fn what_is_left_out_is_said() {
        let outcome = LogsOutcome {
            matched: 5,
            records: vec![LogRecord::new("t", Level::Info, "", "m")],
            unreadable: vec![
                Unreadable {
                    file: "r".to_owned(),
                    lines: Some(2),
                    reason: "line 3: cut".to_owned(),
                },
                Unreadable {
                    file: "s\u{1b}".to_owned(),
                    lines: None,
                    reason: "gone".to_owned(),
                },
            ],
            ..LogsOutcome::default()
        };
        assert_eq!(
            text(&outcome),
            "t info  m\n4 older records are not shown\n2 lines of r were skipped: line 3: cut\n\
             s\\u{1b} could not be read: gone"
        );
        assert_eq!(text(&LogsOutcome::default()), "no record matches");
    }

    #[test]
    fn counts_name_their_keys() {
        let outcome = LogsOutcome {
            matched: 4,
            count_by: vec!["mod".to_owned(), "msg".to_owned()],
            counts: vec![LogCount {
                values: vec![None, Some("-".to_owned())],
                count: 4,
            }],
            groups: 3,
            ..LogsOutcome::default()
        };
        assert_eq!(
            text(&outcome),
            "4 mod=- msg=\"-\"\n2 lower counts are not shown"
        );
    }
}
