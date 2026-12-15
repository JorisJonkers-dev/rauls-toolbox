// SPDX-License-Identifier: GPL-3.0-only

//! The marks of third-party ports against the register, checked by `cargo xtask lint`
//! (ADR 0048, decision 8 and "Still to build").
//!
//! A function ported from third-party source carries, in a comment,
//! `Port of <name> <version> (<commit>), <file>: <function>`: the name of the third party as the
//! register writes it, or its source id; the version; the full 40-character commit; the file and
//! the function in the third party's source. The rule:
//!
//! 1. every such mark parses, names a row of the register table in `docs/third-party.md`
//!    (by its `Third party` cell or by one of its `Source id` cells), and that row has at least
//!    one backticked source id, each of which has an entry in `ports/sources.toml`;
//! 2. every register row whose `Status` cell says `taken` has at least one mark naming it, or a
//!    ledger entry whose `source` is one of its source ids, or the path of an existing ledger
//!    entry given as `taken via <path>` (for code that arrived with a seed from another
//!    repository of the owner, whose ledger entry names that repository).
//!
//! The register is read by the names of its header cells (`Third party`, `Source id`, `Status`),
//! not by position. A `Status` cell is `none yet`, `taken`, or ``taken via `<ledger path>` ``.
//!
//! Marks are read in comment lines of tracked files, except documents (`*.md`, `docs/`),
//! `ports/`, `notices/` and `xtask/` (whose tests spell made-up marks). A comment that starts
//! with `Port of ` and does not parse is refused too: it is a mark written wrongly.

use std::collections::BTreeSet;
use std::path::Path;

use crate::ledger;
use crate::upstream::sources::Sources;

/// The register.
const REGISTER_FILE: &str = "docs/third-party.md";
/// The table of sources.
const SOURCES_FILE: &str = "ports/sources.toml";

/// A comment that starts with this is a mark.
const MARK: &str = "Port of ";

/// One row of the register table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The line of the row in the register, counted from 1.
    pub line: usize,
    /// The `Third party` cell.
    pub name: String,
    /// The backticked ids of the `Source id` cell.
    pub ids: Vec<String>,
    /// The `Status` cell.
    pub status: String,
}

/// A mark found in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// The line, counted from 1.
    pub line: usize,
    /// The name or source id.
    pub name: String,
}

fn cells(line: &str) -> Vec<&str> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

fn backticked(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// Reads the register table by its header names. A missing table or column is a problem.
pub fn parse_register(text: &str) -> Result<Vec<Row>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let Some(header_at) = lines.iter().position(|line| {
        let header = cells(line);
        line.trim_start().starts_with('|') && header.contains(&"Third party")
    }) else {
        return Err(format!(
            "{REGISTER_FILE}: no table with a `Third party` column"
        ));
    };
    let header = cells(lines[header_at]);
    let column = |name: &str| header.iter().position(|cell| *cell == name);
    let (Some(name_at), Some(id_at), Some(status_at)) =
        (column("Third party"), column("Source id"), column("Status"))
    else {
        return Err(format!(
            "{REGISTER_FILE}:{}: the register needs the columns `Third party`, `Source id` and `Status`",
            header_at + 1
        ));
    };
    let mut rows = Vec::new();
    for (offset, line) in lines[header_at + 1..].iter().enumerate() {
        if !line.trim_start().starts_with('|') {
            break;
        }
        let row = cells(line);
        if row
            .iter()
            .all(|cell| cell.chars().all(|c| matches!(c, '-' | ':' | ' ')))
        {
            continue;
        }
        let number = header_at + offset + 2;
        let (Some(name), Some(ids), Some(status)) =
            (row.get(name_at), row.get(id_at), row.get(status_at))
        else {
            return Err(format!(
                "{REGISTER_FILE}:{number}: the row has fewer cells than the header"
            ));
        };
        rows.push(Row {
            line: number,
            name: (*name).to_owned(),
            ids: backticked(ids),
            status: (*status).to_owned(),
        });
    }
    Ok(rows)
}

/// The text of a comment line without its leader, or `None` when the line is not a comment.
#[must_use]
pub fn comment_text(line: &str) -> Option<&str> {
    let line = line.trim_start();
    ["///", "//!", "//", "/**", "/*", "#", "--", "*"]
        .iter()
        .find_map(|leader| line.strip_prefix(leader))
        .map(str::trim)
}

/// Parses the text of a mark: `Port of <name> <version> (<commit>), <file>: <function>`.
/// Returns the name, or why it does not parse.
fn parse_mark(text: &str) -> Result<String, &'static str> {
    let rest = text.strip_prefix(MARK).ok_or("not a mark")?;
    let (head, tail) = rest
        .split_once(" (")
        .ok_or("no ` (<commit>)` after the version")?;
    let (name, version) = head
        .trim()
        .rsplit_once(' ')
        .ok_or("needs a name and a version")?;
    let (commit, after) = tail
        .split_once("), ")
        .ok_or("no `), <file>: <function>` after the commit")?;
    if commit.len() != 40 || !commit.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("the commit is not 40 hexadecimal characters");
    }
    let (file, function) = after.split_once(": ").ok_or("no `<file>: <function>`")?;
    if name.trim().is_empty()
        || version.is_empty()
        || file.trim().is_empty()
        || function.trim().is_empty()
    {
        return Err("an empty part");
    }
    Ok(name.trim().to_owned())
}

/// The marks of one file's text, and the comments that look like a mark and are not one.
#[must_use]
pub fn marks(text: &str) -> (Vec<Mark>, Vec<(usize, &'static str)>) {
    let (mut found, mut broken) = (Vec::new(), Vec::new());
    for (index, line) in text.lines().enumerate() {
        let Some(comment) = comment_text(line) else {
            continue;
        };
        if !comment.starts_with(MARK) {
            continue;
        }
        match parse_mark(comment) {
            Ok(name) => found.push(Mark {
                line: index + 1,
                name,
            }),
            Err(why) => broken.push((index + 1, why)),
        }
    }
    (found, broken)
}

/// Whether a file's marks are read.
#[must_use]
pub fn is_read(path: &str) -> bool {
    !(path.starts_with("docs/")
        || path.starts_with("ports/")
        || path.starts_with("notices/")
        || path.starts_with("xtask/")
        || Path::new(path)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md")))
}

/// Everything the rule reads.
#[derive(Debug, Default)]
pub struct Inputs<'a> {
    /// The text of the register.
    pub register: &'a str,
    /// The ids of `ports/sources.toml`.
    pub source_ids: BTreeSet<String>,
    /// The ledger: `(path of the entry file, source id)`.
    pub ledger: Vec<(String, String)>,
    /// The files whose comments are read: `(path, text)`.
    pub files: Vec<(String, String)>,
}

/// Checks the marks and the register.
#[must_use]
pub fn check(inputs: &Inputs<'_>) -> Vec<String> {
    let rows = match parse_register(inputs.register) {
        Ok(rows) => rows,
        Err(problem) => return vec![problem],
    };
    let mut out = Vec::new();
    let mut named: BTreeSet<usize> = BTreeSet::new();
    for (path, text) in inputs.files.iter().filter(|(path, _)| is_read(path)) {
        let (found, broken) = marks(text);
        for (line, why) in broken {
            out.push(format!(
                "{path}:{line}: a `Port of` mark must read `Port of <name> <version> (<commit>), \
                 <file>: <function>`: {why}"
            ));
        }
        for mark in found {
            let row = rows.iter().find(|row| {
                row.name.eq_ignore_ascii_case(&mark.name)
                    || row.ids.iter().any(|id| id.eq_ignore_ascii_case(&mark.name))
            });
            let Some(row) = row else {
                out.push(format!(
                    "{path}:{}: the mark names `{}`, which is no row of the register in {REGISTER_FILE}; \
                     add the row first",
                    mark.line, mark.name
                ));
                continue;
            };
            named.insert(row.line);
            if row.ids.is_empty() {
                out.push(format!(
                    "{path}:{}: the register row of `{}` ({REGISTER_FILE}:{}) has no source id; add \
                     the source to {SOURCES_FILE} and its id to the row",
                    mark.line, mark.name, row.line
                ));
            }
            for id in row.ids.iter().filter(|id| !inputs.source_ids.contains(*id)) {
                out.push(format!(
                    "{path}:{}: the source `{id}` of `{}` has no entry in {SOURCES_FILE}",
                    mark.line, mark.name
                ));
            }
        }
    }
    for row in &rows {
        let status = row.status.trim();
        if status == "none yet" {
            continue;
        }
        let via = status
            .strip_prefix("taken via")
            .map(|rest| backticked(rest).into_iter().next().unwrap_or_default());
        if status != "taken" && via.is_none() {
            out.push(format!(
                "{REGISTER_FILE}:{}: the status of `{}` is `{status}`; write `none yet`, `taken` or \
                 `taken via `<ledger entry>``",
                row.line, row.name
            ));
            continue;
        }
        let in_ledger = inputs.ledger.iter().any(|(path, source)| {
            row.ids.contains(source) || via.as_deref() == Some(path.as_str())
        });
        if !(named.contains(&row.line) || in_ledger) {
            out.push(format!(
                "{REGISTER_FILE}:{}: `{}` is marked as taken, and no `Port of` mark names it and no \
                 ledger entry of its sources exists; add the mark or the entry, or set the status to \
                 `none yet`",
                row.line, row.name
            ));
        }
    }
    out
}

/// Reads the register, the sources, the ledger and the tracked files, and checks them.
#[must_use]
pub fn check_tracked(root: &Path, tracked: &[String]) -> Vec<String> {
    let Ok(register) = std::fs::read_to_string(root.join(REGISTER_FILE)) else {
        return vec![format!("{REGISTER_FILE}: missing")];
    };
    let source_ids = match std::fs::read_to_string(root.join(SOURCES_FILE))
        .map_err(|error| error.to_string())
        .and_then(|text| Sources::parse(&text).map_err(|error| format!("{error:#}")))
    {
        Ok(sources) => sources.iter().map(|source| source.id.clone()).collect(),
        Err(error) => return vec![format!("{SOURCES_FILE}: {error}")],
    };
    let ledger = match ledger::load_entries(root) {
        Ok(entries) => entries
            .into_iter()
            .map(|(path, entry)| (path.to_string_lossy().replace('\\', "/"), entry.source))
            .collect(),
        Err(error) => return vec![format!("ports/ledger: {error:#}")],
    };
    let files = tracked
        .iter()
        .filter(|path| is_read(path))
        .filter_map(|path| Some((path.clone(), std::fs::read_to_string(root.join(path)).ok()?)))
        .collect();
    check(&Inputs {
        register: &register,
        source_ids,
        ledger,
        files,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn register(status_a: &str, status_b: &str) -> String {
        format!(
            "Intro text.\n\n| Third party | Source id | Licence | Path | Status | Note |\n\
             | --- | --- | --- | --- | --- | --- |\n\
             | Made Up Plugin | `made-up` | MIT | port | {status_a} | a |\n\
             | Other Plugin | none: DLL only | none | rebuild | {status_b} | b |\n\n\
             After the table.\n"
        )
    }

    fn inputs(register: &str, files: Vec<(String, String)>) -> Inputs<'_> {
        Inputs {
            register,
            source_ids: ["made-up".to_owned()].into(),
            ledger: Vec::new(),
            files,
        }
    }

    fn file(text: &str) -> Vec<(String, String)> {
        vec![("crates/x/src/lib.rs".to_owned(), text.to_owned())]
    }

    fn mark(name: &str) -> String {
        format!("// Port of {name} 1.2 ({COMMIT}), src/a.cpp: DoThing\nfn x() {{}}\n")
    }

    #[test]
    fn no_marks_and_nothing_taken_passes() {
        let text = register("none yet", "none yet");
        assert_eq!(
            check(&inputs(&text, file("fn x() {}\n"))),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_register_is_read_by_its_header_names() {
        let reordered = "| Status | Source id | Third party |\n| - | - | - |\n| none yet | `made-up` | Made Up |\n";
        let rows = parse_register(reordered).expect("a register");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Made Up");
        assert_eq!(rows[0].ids, ["made-up"]);
        assert_eq!(rows[0].line, 3);
        let no_status = "| Third party | Source id |\n| - | - |\n| A | `a` |\n";
        assert!(parse_register(no_status).unwrap_err().contains("`Status`"));
        assert!(parse_register("no table\n").is_err());
    }

    #[test]
    fn a_mark_that_names_a_row_with_a_source_passes_by_name_or_by_id() {
        let text = register("taken", "none yet");
        for name in ["Made Up Plugin", "made-up", "MADE-UP"] {
            assert_eq!(
                check(&inputs(&text, file(&mark(name)))),
                Vec::<String>::new(),
                "{name}"
            );
        }
    }

    #[test]
    fn a_mark_with_no_row_is_refused_with_file_and_line() {
        let text = register("none yet", "none yet");
        let problems = check(&inputs(&text, file(&mark("Unknown Thing"))));
        assert_eq!(problems.len(), 1);
        assert!(problems[0].starts_with("crates/x/src/lib.rs:1:"));
        assert!(problems[0].contains("no row of the register"));
    }

    #[test]
    fn a_mark_whose_row_has_no_source_or_a_source_missing_from_the_table_is_refused() {
        let text = register("none yet", "none yet");
        let no_id = check(&inputs(&text, file(&mark("Other Plugin"))));
        assert_eq!(no_id.len(), 1);
        assert!(no_id[0].contains("has no source id"));
        let mut missing = inputs(&text, file(&mark("made-up")));
        missing.source_ids.clear();
        let problems = check(&missing);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("no entry in ports/sources.toml"));
    }

    #[test]
    fn a_mark_that_does_not_parse_is_refused() {
        let text = register("none yet", "none yet");
        for broken in [
            "// Port of made-up 1.2, src/a.cpp: f\n",
            "// Port of made-up 1.2 (abc123), src/a.cpp: f\n",
            "// Port of made-up (0123456789abcdef0123456789abcdef01234567), a: f\n",
            "// Port of made-up 1.2 (0123456789abcdef0123456789abcdef01234567), a\n",
        ] {
            let problems = check(&inputs(&text, file(broken)));
            assert_eq!(problems.len(), 1, "{broken}");
            assert!(problems[0].contains("must read"), "{broken}");
        }
    }

    #[test]
    fn prose_and_unread_places_are_not_marks() {
        let text = register("none yet", "none yet");
        let prose = "// This is a port of made-up, with changes.\n// ported: Port of nothing here\nlet s = \"// Port of x\";\n";
        assert_eq!(check(&inputs(&text, file(prose))), Vec::<String>::new());
        let docs = vec![
            ("docs/a.rs".to_owned(), "// Port of x\n".to_owned()),
            ("README.md".to_owned(), "# Port of x\n".to_owned()),
            ("xtask/src/a.rs".to_owned(), "// Port of x\n".to_owned()),
        ];
        assert_eq!(check(&inputs(&text, docs)), Vec::<String>::new());
    }

    #[test]
    fn a_row_that_is_taken_needs_a_mark_or_a_ledger_entry() {
        let text = register("taken", "none yet");
        let bare = check(&inputs(&text, file("fn x() {}\n")));
        assert_eq!(bare.len(), 1);
        assert!(bare[0].starts_with("docs/third-party.md:5:"));
        let marked = check(&inputs(&text, file(&mark("made-up"))));
        assert_eq!(marked, Vec::<String>::new());
        let mut listed = inputs(&text, file("fn x() {}\n"));
        listed.ledger.push((
            "ports/ledger/made-up/a.toml".to_owned(),
            "made-up".to_owned(),
        ));
        assert_eq!(check(&listed), Vec::<String>::new());
    }

    #[test]
    fn taken_via_a_named_ledger_entry_needs_that_entry() {
        let text = register("none yet", "taken via `ports/ledger/seed/piece.toml`");
        let mut with = inputs(&text, file("fn x() {}\n"));
        with.ledger
            .push(("ports/ledger/seed/piece.toml".to_owned(), "seed".to_owned()));
        assert_eq!(check(&with), Vec::<String>::new());
        let without = check(&inputs(&text, file("fn x() {}\n")));
        assert_eq!(without.len(), 1);
        assert!(without[0].contains("marked as taken"));
    }

    #[test]
    fn an_unknown_status_is_refused() {
        let text = register("maybe", "none yet");
        let problems = check(&inputs(&text, file("fn x() {}\n")));
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("`maybe`"));
    }
}
