// SPDX-License-Identifier: GPL-3.0-only

//! Reading a run: `observe read` takes the files the game printed, one per start of the
//! request, and answers the request's question with them. Each file holds one start: exactly
//! one `done <request id> start=<name>` line, which names the start, and only the rows of that
//! start. Every line that begins with the prefix of the tool must belong to one row of that
//! start, with all of the row's keys and a value that parses, in front of the end marker;
//! anything else is not decided, with the line in the reason. The reader checks that every
//! start of the request is named by exactly one file, compares each row with the request's
//! "Expected" table and prints a "Recorded values" table and a verdict: *as expected*,
//! *refuted by which row*, or *not decided and why*. A row whose calibration did not come back
//! exactly is left out of the answer with the rows that share its name keys, and the verdict
//! says which.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::observe::printout::{Line, Parsed, Value, Verdict, parse_line};
use crate::observe::request::{CheckKind, Request, RowSpec};

/// The answer of one read: the recorded values and the verdict.
#[derive(Debug)]
pub struct ReadOutput {
    /// The request id.
    pub request: String,
    /// The recorded values, as a markdown table per step.
    pub tables: String,
    /// The verdict.
    pub verdict: Verdict,
    /// The rows left out of the answer: their calibration did not come back exactly, so they
    /// are not decided. Empty when nothing was left out.
    pub left_out: Vec<String>,
}

impl std::fmt::Display for ReadOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = writeln!(f, "Request: {}", self.request);
        f.write_str(&self.tables)?;
        let _ = writeln!(f, "\nVerdict: {}", self.verdict);
        if !self.left_out.is_empty() {
            let _ = writeln!(
                f,
                "Left out of the answer (their calibration did not come back exactly, so they are not decided):"
            );
            for entry in &self.left_out {
                let _ = writeln!(f, "  {entry}");
            }
        }
        Ok(())
    }
}

/// One parsed file: its lines, the start its end marker names, and the faults found in it.
struct FileParse {
    /// The start the end marker names, when the marker reads and names a start of the request.
    start: Option<String>,
    /// The lines of the print-out before the end marker, with their raw text, in file order.
    lines: Vec<(String, Line)>,
    /// The faults found in the file, in file order, each with the line in the reason.
    faults: Vec<String>,
}

/// Parses one file: its lines, its end marker and the faults of both.
fn parse_file(request: &Request, label: &str, text: &str) -> FileParse {
    let mut lines: Vec<(String, Line)> = Vec::new();
    let mut faults: Vec<String> = Vec::new();
    let mut start: Option<String> = None;
    let mut done_count = 0_usize;
    let mut done_seen = false;
    for raw in text.lines() {
        let raw = raw.trim();
        match parse_line(request, raw) {
            Parsed::Line(line) => {
                if done_seen {
                    faults.push(format!("the line `{raw}` stands after the end marker"));
                } else {
                    lines.push((raw.to_owned(), line));
                }
            }
            Parsed::Done { id, start: name } => {
                done_seen = true;
                done_count += 1;
                if done_count > 1 {
                    faults.push(format!("the file holds a second end marker: `{raw}`"));
                    continue;
                }
                if id != request.id {
                    faults.push(format!(
                        "the end marker `{raw}` names the request `{id}`, not `{}`",
                        request.id
                    ));
                } else if let Some(name) = name {
                    if request.starts.iter().any(|s| s.name == name) {
                        start = Some(name);
                    } else {
                        faults.push(format!(
                            "the end marker `{raw}` names the start `{name}`, which the request {} does not have",
                            request.id
                        ));
                    }
                } else {
                    faults.push(format!(
                        "the end marker `{raw}` does not read as `done {} start=<name>`",
                        request.id
                    ));
                }
            }
            Parsed::Fault(reason) => faults.push(reason),
            Parsed::Other => {}
        }
    }
    if done_count == 0 {
        faults.push(format!(
            "the file {label} has no `done {} start=<name>` line: the run ended before the script finished, so the file may be incomplete",
            request.id
        ));
    }
    FileParse {
        start,
        lines,
        faults,
    }
}

/// Whether a printed line is the line of a row: same step and same name keys.
fn row_matches(row: &RowSpec, line: &Line) -> bool {
    line.step == row.step
        && row
            .name
            .iter()
            .all(|(key, value)| line.get(key) == Some(*value))
}

/// The name keys of a row, as text.
fn name_text(row: &RowSpec) -> String {
    row.name
        .iter()
        .map(|(key, value)| format!("`{key}={}`", value.table()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The faults of the lines of one file against the rows of its start: every line must belong
/// to exactly one row of that start, with exactly the row's keys.
fn validate_lines(request: &Request, file: &FileParse) -> Vec<String> {
    let mut faults = Vec::new();
    let Some(start) = file.start.as_deref() else {
        return faults;
    };
    for (raw, line) in &file.lines {
        let matching: Vec<&RowSpec> = request
            .rows
            .iter()
            .filter(|row| row.start == start && row_matches(row, line))
            .collect();
        match matching.len() {
            0 => {
                let elsewhere = request.rows.iter().any(|row| {
                    row.start != start && row_matches(row, line)
                });
                if elsewhere {
                    faults.push(format!(
                        "the line `{raw}` belongs to a row of another start, not to the start `{start}` of this file"
                    ));
                } else {
                    faults.push(format!(
                        "the line `{raw}` belongs to no row of the start `{start}`"
                    ));
                }
            }
            1 => {
                let row = matching[0];
                let line_keys: BTreeSet<&str> =
                    line.values.iter().map(|(key, _)| key.as_str()).collect();
                let row_keys: BTreeSet<&str> = row.keys.iter().map(|(key, _)| *key).collect();
                if line_keys.len() != line.values.len() {
                    // A key twice: the set would hide it and `Line::get` would read the
                    // first value only. `parse_line` refuses such a line already; this
                    // keeps the comparison itself honest.
                    faults.push(format!(
                        "the line `{raw}` holds a key twice, which no row of the step `{}` declares",
                        row.step
                    ));
                } else if line_keys != row_keys {
                    faults.push(format!(
                        "the line `{raw}` holds the keys {} but the row of step `{}` with {} declares {}",
                        keys_text(&line_keys),
                        row.step,
                        name_text(row),
                        keys_text(&row_keys)
                    ));
                }
            }
            _ => faults.push(format!(
                "the line `{raw}` belongs to more than one row of the start `{start}`: a fault of the request, not of the run"
            )),
        }
    }
    faults
}

/// A set of keys, as text.
fn keys_text(keys: &BTreeSet<&str>) -> String {
    keys.iter()
        .map(|key| format!("`{key}`"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Reads the printed files of one request and answers its question. `files` holds one pair of
/// the file's label and its text per start of the request.
#[must_use]
pub fn read(request: &Request, files: &[(String, String)]) -> ReadOutput {
    let parsed: Vec<FileParse> = files
        .iter()
        .map(|(label, text)| parse_file(request, label, text))
        .collect();
    let mut faults: Vec<String> = Vec::new();
    for file in &parsed {
        faults.extend(file.faults.iter().cloned());
        faults.extend(validate_lines(request, file));
    }
    if faults.is_empty() {
        for start in &request.starts {
            let count = parsed
                .iter()
                .filter(|file| file.start.as_deref() == Some(start.name))
                .count();
            match count {
                0 => faults.push(format!(
                    "the start `{}` is missing: no file prints `done {} start={}`",
                    start.name, request.id, start.name
                )),
                1 => {}
                n => faults.push(format!(
                    "the start `{}` is named by {n} files; exactly one is expected",
                    start.name
                )),
            }
        }
    }
    let tables = record_tables(request, &parsed);
    let (verdict, left_out) = match faults.first() {
        Some(why) => (Verdict::NotDecided { why: why.clone() }, Vec::new()),
        None => judge(request, &parsed),
    };
    ReadOutput {
        request: request.id.to_string(),
        tables,
        verdict,
        left_out,
    }
}

/// The lines of the start, from the file that names it.
fn lines_of<'a>(files: &'a [FileParse], start: &str) -> Vec<&'a Line> {
    files
        .iter()
        .filter(|file| file.start.as_deref() == Some(start))
        .flat_map(|file| file.lines.iter().map(|(_, line)| line))
        .collect()
}

/// The verdict over the rows, and the rows left out of the answer.
#[allow(clippy::too_many_lines)] // two passes over the rows: the left-out ones, then the verdict
fn judge(request: &Request, files: &[FileParse]) -> (Verdict, Vec<String>) {
    // The calibration rows first: a row whose calibration check fails is left out of the
    // answer, and so is every row that shares one of its name keys.
    let mut left_out_keys: Vec<(String, Value)> = Vec::new();
    let mut left_out: Vec<String> = Vec::new();
    for row in &request.rows {
        if !row
            .checks
            .iter()
            .any(|(_, _, kind)| *kind == CheckKind::Calibration)
        {
            continue;
        }
        let matching: Vec<&Line> = lines_of(files, row.start)
            .into_iter()
            .filter(|line| row_matches(row, line))
            .collect();
        if matching.len() != 1 {
            continue;
        }
        let line = matching[0];
        for (key, check, kind) in &row.checks {
            if *kind != CheckKind::Calibration {
                continue;
            }
            let Some(value) = line.get(key) else {
                continue;
            };
            if !check.passes(value, line) {
                for (name_key, name_value) in &row.name {
                    left_out_keys.push(((*name_key).to_owned(), *name_value));
                }
                left_out.push(format!(
                    "step `{}` with {}: expected {}, recorded {}",
                    row.step,
                    name_text(row),
                    check.text(),
                    value.table()
                ));
            }
        }
    }
    let is_left_out = |row: &RowSpec| {
        row.name.iter().any(|(key, value)| {
            left_out_keys
                .iter()
                .any(|(other_key, other_value)| other_key == key && other_value == value)
        })
    };
    for row in &request.rows {
        if is_left_out(row) {
            continue;
        }
        let matching: Vec<&Line> = lines_of(files, row.start)
            .into_iter()
            .filter(|line| row_matches(row, line))
            .collect();
        match matching.len() {
            0 => {
                return (
                    Verdict::NotDecided {
                        why: format!(
                            "the row of step `{}` with {} of the start `{}` is missing",
                            row.step,
                            name_text(row),
                            row.start
                        ),
                    },
                    left_out,
                );
            }
            1 => {}
            n => {
                return (
                    Verdict::NotDecided {
                        why: format!(
                            "the row of step `{}` with {} of the start `{}` appears {n} times; exactly one is expected",
                            row.step,
                            name_text(row),
                            row.start
                        ),
                    },
                    left_out,
                );
            }
        }
        let line = matching[0];
        for (key, check, kind) in &row.checks {
            if *kind == CheckKind::Calibration {
                continue;
            }
            let Some(value) = line.get(key) else {
                return (
                    Verdict::NotDecided {
                        why: format!(
                            "the row of step `{}` with {} of the start `{}` has no value for `{key}`",
                            row.step,
                            name_text(row),
                            row.start
                        ),
                    },
                    left_out,
                );
            };
            if !check.passes(value, line) {
                return match kind {
                    CheckKind::Guard | CheckKind::Calibration => (
                        Verdict::NotDecided {
                            why: format!(
                                "the guard `{key}` failed on the row of step `{}` with {} of the start `{}`: expected {}, recorded {}",
                                row.step,
                                name_text(row),
                                row.start,
                                check.text(),
                                value.table()
                            ),
                        },
                        left_out,
                    ),
                    CheckKind::Hypothesis => (
                        Verdict::Refuted {
                            row: format!(
                                "{} ({}) of the start `{}`",
                                row.step,
                                name_text(row),
                                row.start
                            ),
                            detail: format!(
                                "`{key}`: expected {}, recorded {}",
                                check.text(),
                                value.table()
                            ),
                        },
                        left_out,
                    ),
                };
            }
        }
    }
    (Verdict::AsExpected, left_out)
}

/// The "Recorded values" tables: one table per step, a column for the start beside the union
/// of the keys of the lines of that step, rows in the order the lines were printed.
fn record_tables(request: &Request, files: &[FileParse]) -> String {
    let mut text = String::from("\nRecorded values\n");
    for step in request.steps() {
        let mut rows: Vec<(&str, &Line)> = Vec::new();
        for file in files {
            let label = file.start.as_deref().unwrap_or("(no start)");
            for (_, line) in &file.lines {
                if line.step == step {
                    rows.push((label, line));
                }
            }
        }
        if rows.is_empty() {
            continue;
        }
        let _ = writeln!(text, "\nStep `{step}`\n");
        let mut keys: Vec<&str> = Vec::new();
        for (_, line) in &rows {
            for (key, _) in &line.values {
                if !keys.contains(&key.as_str()) {
                    keys.push(key.as_str());
                }
            }
        }
        let _ = writeln!(text, "| start | {} |", keys.join(" | "));
        let _ = writeln!(
            text,
            "|---|{}|",
            keys.iter().map(|_| "---").collect::<Vec<_>>().join("|")
        );
        for (label, line) in rows {
            let cells: Vec<String> = keys
                .iter()
                .map(|key| line.get(key).map_or_else(|| "—".to_string(), Value::table))
                .collect();
            let _ = writeln!(text, "| {label} | {} |", cells.join(" | "));
        }
    }
    text
}
