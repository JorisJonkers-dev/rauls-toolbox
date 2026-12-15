// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-provenance-check

//! The provenance rows of lodwright, and the `// source: <id>` comments that cite them.
//!
//! Carried from the `provenance` check of `xtask/src/guards.rs` of lodwright-rs (commit
//! 683044e217d8567779cf0bde7bb0c8a86f0a6468), whose rule text is the clean-room rule of lodwright:
//! a format fact comes only from an allowed input, and every use of one in code names its row.
//! Run by `cargo xtask lint`.
//!
//! The records are `notices/lodwright-rs/provenance/sources.toml` (a frozen table), one file per
//! row in `notices/lodwright-rs/provenance/rows/<id>.toml`, and the log `LOG.md`. The rules:
//!
//! 1. every `// source: <id>[, <id>]` comment (`# source:` in Python, shell, TOML and YAML) names a
//!    row, and names at least one;
//! 2. every row has the fields, a unique id, a dated and licensed `https://` or `oracle:` source,
//!    and no forbidden input; a row file is named after its id and holds exactly one row; the log
//!    mentions every row of the frozen table;
//! 3. a row that names the engine port cites one file at a 40-character commit, one licence from
//!    a short list, a second reader and the compatibility notes, and a row under another licence
//!    than GPL-3.0-or-later has its notice in `THIRD-PARTY-NOTICES.md`;
//! 4. every row is cited by at least one comment. This rule is new here: lodwright-rs did not
//!    check it. The rows that no comment cites today are listed, with the date and the count, in
//!    `notices/lodwright-rs/unused-rows.tsv`, and the rule accepts exactly that list.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::upstream::sources::{Sources, Tier};

/// The frozen table of rows.
const SOURCES_FILE: &str = "notices/lodwright-rs/provenance/sources.toml";
/// New rows live one per file here.
const ROWS_DIR: &str = "notices/lodwright-rs/provenance/rows";
/// The log that mentions each row of the frozen table.
const LOG_FILE: &str = "notices/lodwright-rs/provenance/LOG.md";
/// The notices of third-party code taken from the engine port.
const NOTICES_FILE: &str = "notices/lodwright-rs/THIRD-PARTY-NOTICES.md";
/// The table of sources, whose markers and tier C addresses are forbidden inputs.
const SOURCE_TABLE_FILE: &str = "ports/sources.toml";
/// The dated, counted list of rows that no comment cites.
const UNUSED_FILE: &str = "notices/lodwright-rs/unused-rows.tsv";

const REQUIRED_FIELDS: [&str; 7] = [
    "id",
    "fact",
    "url",
    "licence",
    "date",
    "recorded_by",
    "verified",
];
const URL_PREFIXES: [&str; 2] = ["https://", "oracle:"];
const BAD_LICENCES: [&str; 7] = [
    "",
    "unknown",
    "none",
    "unlicensed",
    "all rights reserved",
    "n/a",
    "tbd",
];
/// Inputs the clean-room rule forbids, matched case-insensitively against the url and the fact.
/// The rule adds the needles of `ports/sources.toml` at run time (see [`source_needles`]); no
/// name of a forbidden repository is written in this file.
const FORBIDDEN_SOURCES: [&str; 4] = [
    "github.com/tes5edit/xlodgen",
    "decompil",
    "disassembl",
    "leaked",
];
/// The engine port's name (lower case): a row whose url or fact names it follows the engine rule.
const ENGINE_NAME: &str = "nv-rs";
/// The only url form an engine-port row may use (lower case): the GitHub blob of one file at a commit.
const ENGINE_BLOB_PREFIXES: [&str; 2] = [
    "https://github.com/slaterain/nv-rs/blob/",
    "https://github.com/jorisjonkers-dev/nv-rs/blob/",
];
/// The SPDX identifiers an engine-port row may state, exactly (lower case); an expression such as
/// `A AND B` is refused.
const ENGINE_LICENCES: [&str; 8] = [
    "gpl-3.0-or-later",
    "gpl-3.0-only",
    "mit",
    "bsd-2-clause",
    "bsd-3-clause",
    "apache-2.0",
    "apache-2.0 with llvm-exception",
    "zlib",
];

/// Where comments are not read: the records themselves, the ledger, documents and this tool.
const SKIPPED_PREFIXES: [&str; 4] = ["notices/", "ports/", "docs/", "xtask/"];

/// Everything the rule reads, so that tests can hold it in memory.
#[derive(Debug, Default)]
pub struct Inputs {
    /// The frozen table, when it exists.
    pub sources: Option<String>,
    /// The row files, as `(path, text)`.
    pub rows: Vec<(String, String)>,
    /// The log, when it exists.
    pub log: Option<String>,
    /// The notices, when they exist.
    pub notices: Option<String>,
    /// The dated, counted list of unused rows, when it exists.
    pub unused: Option<String>,
    /// The text of `ports/sources.toml`, when it exists: its needles join the forbidden inputs.
    pub source_table: Option<String>,
    /// The files whose comments are read, as `(path, text)`.
    pub files: Vec<(String, String)>,
}

/// The extra forbidden inputs, lower case, read from the text of `ports/sources.toml`: every
/// marker string of every source, and the address of every source of tier C (reference only,
/// never an input). The sources parser refuses markers on a tier C source, so the markers come
/// from the sources that carry them; the parser is the one of `cargo xtask upstream`.
fn source_needles(text: &str) -> Result<Vec<String>, String> {
    let sources = Sources::parse(text).map_err(|error| format!("{error:#}"))?;
    let mut needles: BTreeSet<String> = sources
        .all_markers()
        .into_iter()
        .map(str::to_lowercase)
        .collect();
    for source in sources.iter().filter(|source| source.tier == Tier::C) {
        let address = source
            .url
            .trim_end_matches('/')
            .trim_end_matches(".git")
            .to_lowercase();
        let address = address
            .split_once("://")
            .map_or(address.as_str(), |(_, rest)| rest);
        if !address.is_empty() {
            needles.insert(address.to_owned());
        }
    }
    Ok(needles.into_iter().collect())
}

/// One row as far as the rule needs it.
struct Row {
    id: String,
    frozen: bool,
    notice_needed: bool,
}

fn is_id(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub(crate) fn is_iso_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [y, m, d] = parts.as_slice() else {
        return false;
    };
    let number = |s: &str, len: usize| s.len() == len && s.chars().all(|c| c.is_ascii_digit());
    if !(number(y, 4) && number(m, 2) && number(d, 2)) {
        return false;
    }
    let (year, month, day): (u32, u32, u32) = (
        y.parse().unwrap_or(0),
        m.parse().unwrap_or(0),
        d.parse().unwrap_or(0),
    );
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    year >= 1 && (1..=days).contains(&day)
}

fn parse_rows(label: &str, text: &str, out: &mut Vec<String>) -> Vec<toml::Value> {
    let table: toml::Table = match text.parse() {
        Ok(table) => table,
        Err(error) => {
            out.push(format!(
                "{label}: not valid TOML: {}",
                error.to_string().trim()
            ));
            return Vec::new();
        }
    };
    table
        .get("source")
        .and_then(toml::Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn value_text(value: &toml::Value) -> String {
    match value {
        toml::Value::String(s) => s.clone(),
        other => format!("{other:?}"),
    }
}

/// An engine-port row whose code is not the engine's own GPL-3.0-or-later work: its notice must
/// be kept.
fn needs_notice(row: &toml::Table) -> bool {
    let text = |key: &str| row.get(key).and_then(toml::Value::as_str).unwrap_or("");
    let haystack = format!("{} {}", text("url"), text("fact")).to_lowercase();
    haystack.contains(ENGINE_NAME) && text("licence").trim().to_lowercase() != "gpl-3.0-or-later"
}

/// A row naming the engine port: one file at a 40-character commit on GitHub, exactly one licence
/// the rule covers, the second reader, and a note that the engine's third-party list was checked.
fn check_engine_row(
    label: &str,
    row: &toml::Table,
    lower_url: &str,
    licence: &str,
    out: &mut Vec<String>,
) {
    let at_commit = ENGINE_BLOB_PREFIXES.iter().any(|prefix| {
        lower_url.strip_prefix(prefix).is_some_and(|rest| {
            let (commit, path) = rest.split_at(rest.len().min(40));
            commit.len() == 40
                && commit.chars().all(|c| c.is_ascii_hexdigit())
                && path.len() > 1
                && path.starts_with('/')
                && !path.ends_with('/')
                && !path.contains(['?', '#'])
                && !path.chars().any(char::is_whitespace)
                && !path.split('/').any(|part| part == "..")
        })
    });
    if !at_commit {
        out.push(format!(
            "{label}: an engine-port row cites one file at a 40-character commit \
             (https://github.com/<owner>/nv-rs/blob/<commit>/<path>)"
        ));
    }
    let licence = licence.trim().to_lowercase();
    if !ENGINE_LICENCES.contains(&licence.as_str()) {
        out.push(format!(
            "{label}: an engine-port row states the SPDX identifier of the code it relies on, \
             exactly one of: {}",
            ENGINE_LICENCES.join(", ")
        ));
    }
    let mut fields = vec![
        (
            "second_reader",
            "the reader, who is not the implementer of the format",
        ),
        (
            "engine_notes",
            "the GPL-3.0 compatibility reasoning and what was checked in the engine's LEGAL.md",
        ),
    ];
    if needs_notice(row) {
        fields.push((
            "licence_notice",
            "the copyright line and licence notice kept, and where",
        ));
    }
    for (field, why) in fields {
        if row
            .get(field)
            .and_then(toml::Value::as_str)
            .is_none_or(|text| text.trim().is_empty())
        {
            out.push(format!("{label}: an engine-port row names {field}: {why}"));
        }
    }
}

fn check_row(label: &str, row: &toml::Table, extra: &[String], out: &mut Vec<String>) {
    for field in ["fact", "url", "licence", "recorded_by"] {
        if row[field].as_str().is_none_or(|s| s.trim().is_empty()) {
            out.push(format!("{label}: {field} must be a non-empty string"));
        }
    }
    if !row["verified"].is_bool() {
        out.push(format!("{label}: verified must be true or false"));
    }
    match &row["date"] {
        toml::Value::String(stamp) if !is_iso_date(stamp) => {
            out.push(format!("{label}: date '{stamp}' is not YYYY-MM-DD"));
        }
        toml::Value::String(_) => {}
        toml::Value::Datetime(stamp) if stamp.date.is_some() && stamp.time.is_none() => {}
        _ => out.push(format!("{label}: date must be YYYY-MM-DD")),
    }
    let url = value_text(&row["url"]);
    if !URL_PREFIXES.iter().any(|prefix| url.starts_with(prefix)) {
        out.push(format!(
            "{label}: url must start with https:// or oracle: (the owner's own tool output, by role)"
        ));
    }
    let licence = value_text(&row["licence"]);
    if BAD_LICENCES.contains(&licence.trim().to_lowercase().as_str()) {
        out.push(format!(
            "{label}: the licence of the source must be stated; an unknown licence is a forbidden input"
        ));
    }
    let haystack = format!("{url} {}", value_text(&row["fact"])).to_lowercase();
    for needle in FORBIDDEN_SOURCES
        .iter()
        .copied()
        .chain(extra.iter().map(String::as_str))
    {
        if haystack.contains(needle) {
            out.push(format!("{label}: names a forbidden input ({needle})"));
        }
    }
    if haystack.contains(ENGINE_NAME) {
        check_engine_row(label, row, &url.to_lowercase(), &licence, out);
    }
}

/// Every row: the frozen table first, then one file per row in name order.
fn load_rows(inputs: &Inputs, extra: &[String], out: &mut Vec<String>) -> Vec<Row> {
    let mut batches: Vec<(String, Vec<toml::Value>, bool)> = Vec::new();
    match &inputs.sources {
        None => out.push(format!("{SOURCES_FILE}: missing")),
        Some(text) => batches.push((
            SOURCES_FILE.to_owned(),
            parse_rows(SOURCES_FILE, text, out),
            true,
        )),
    }
    let mut files: Vec<&(String, String)> = inputs.rows.iter().collect();
    files.sort();
    for (path, text) in files {
        let rows = parse_rows(path, text, out);
        if rows.len() != 1 {
            out.push(format!("{path}: must hold exactly one [[source]] row"));
        }
        batches.push((path.clone(), rows, false));
    }
    let mut found: Vec<Row> = Vec::new();
    let mut seen = BTreeSet::new();
    for (file, rows, frozen) in &batches {
        for (index, row) in rows.iter().enumerate() {
            let label = format!("{file} row {}", index + 1);
            let Some(row) = row.as_table() else {
                out.push(format!("{label}: is not a table"));
                continue;
            };
            let missing: Vec<&str> = REQUIRED_FIELDS
                .iter()
                .copied()
                .filter(|field| !row.contains_key(*field))
                .collect();
            if !missing.is_empty() {
                out.push(format!("{label}: missing field(s): {}", missing.join(", ")));
                continue;
            }
            let id = row["id"].as_str().unwrap_or("");
            if !is_id(id) {
                out.push(format!(
                    "{label}: id {} must be lowercase letters, digits and hyphens",
                    value_text(&row["id"])
                ));
                continue;
            }
            let label = format!("{file} row {id}");
            if !*frozen && *file != format!("{ROWS_DIR}/{id}.toml") {
                out.push(format!(
                    "{label}: a row file is named after its id (<id>.toml)"
                ));
            }
            if !seen.insert(id.to_owned()) {
                out.push(format!("{label}: duplicate id"));
                continue;
            }
            check_row(&label, row, extra, out);
            found.push(Row {
                id: id.to_owned(),
                frozen: *frozen,
                notice_needed: needs_notice(row),
            });
        }
    }
    found
}

/// `THIRD-PARTY-NOTICES.md` holds one section headed with the row id in backticks, with text, for
/// each engine-port row that needs a notice, and no section for anything else.
fn check_notices(text: Option<&str>, needed: &BTreeSet<&str>, out: &mut Vec<String>) {
    let Some(text) = text else {
        for id in needed {
            out.push(format!(
                "{NOTICES_FILE}: missing: row `{id}` relies on third-party code whose notice must be kept here"
            ));
        }
        return;
    };
    let mut sections: BTreeMap<String, usize> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let heading = line
            .trim_end()
            .strip_prefix("## `")
            .and_then(|rest| rest.strip_suffix('`'))
            .filter(|id| !id.contains('`'));
        if let Some(id) = heading {
            sections.insert(id.to_owned(), 0);
            current = Some(id.to_owned());
        } else if let Some(count) = current
            .as_ref()
            .and_then(|id| sections.get_mut(id))
            .filter(|_| !line.trim().is_empty())
        {
            *count += 1;
        }
    }
    for id in needed.iter().filter(|id| !sections.contains_key(**id)) {
        out.push(format!(
            "{NOTICES_FILE}: has no section `## `{id}`` for the row that relies on third-party code"
        ));
    }
    for (id, count) in &sections {
        if !needed.contains(id.as_str()) {
            out.push(format!(
                "{NOTICES_FILE}: section `{id}` is not an engine-port row that needs a notice"
            ));
        } else if *count == 0 {
            out.push(format!(
                "{NOTICES_FILE}: section `{id}` has no notice text (copyright line and licence)"
            ));
        }
    }
}

/// The comment leader of a file kind, or `None` when its comments are not read.
fn comment_marker(path: &str) -> Option<&'static str> {
    match Path::new(path).extension().and_then(|e| e.to_str())? {
        "rs" => Some("//"),
        "py" | "sh" | "toml" | "yml" | "yaml" => Some("#"),
        _ => None,
    }
}

/// The ids of a `source:` comment line, or `None` when the line is not one.
fn reference(line: &str, marker: &str) -> Option<Vec<String>> {
    let rest = line
        .trim_start()
        .strip_prefix(marker)?
        .trim_start()
        .strip_prefix("source:")?;
    Some(
        rest.split(|c: char| c == ',' || c.is_whitespace())
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// Reads the dated, counted list. Returns the ids, and pushes a problem for a broken header.
fn read_unused(text: Option<&str>, out: &mut Vec<String>) -> BTreeSet<String> {
    let Some(text) = text else {
        return BTreeSet::new();
    };
    let (mut ids, mut date, mut count) = (BTreeSet::new(), None, None);
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some(comment) = line.strip_prefix('#') {
            let comment = comment.trim();
            if let Some(value) = comment.strip_prefix("Dated:") {
                date = Some(value.trim().to_owned());
            } else if let Some(value) = comment.strip_prefix("Count:") {
                count = value.trim().parse::<usize>().ok();
            }
        } else if !ids.insert(line.to_owned()) {
            out.push(format!("{UNUSED_FILE}: `{line}` is listed twice"));
        }
    }
    if !date.as_deref().is_some_and(is_iso_date) {
        out.push(format!("{UNUSED_FILE}: needs a `# Dated: YYYY-MM-DD` line"));
    }
    if count != Some(ids.len()) {
        out.push(format!(
            "{UNUSED_FILE}: the `# Count:` line says {count:?} but {} rows are listed",
            ids.len()
        ));
    }
    ids
}

/// Checks the rows, the comments that cite them and the list of unused rows.
#[must_use]
pub fn check(inputs: &Inputs) -> Vec<String> {
    let mut out = Vec::new();
    let extra = match inputs.source_table.as_deref().map(source_needles) {
        Some(Ok(needles)) => needles,
        Some(Err(error)) => {
            out.push(format!("{SOURCE_TABLE_FILE}: {error}"));
            Vec::new()
        }
        None => Vec::new(),
    };
    let rows = load_rows(inputs, &extra, &mut out);
    let ids: BTreeSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let needed: BTreeSet<&str> = rows
        .iter()
        .filter(|row| row.notice_needed)
        .map(|row| row.id.as_str())
        .collect();
    check_notices(inputs.notices.as_deref(), &needed, &mut out);
    match &inputs.log {
        None => out.push(format!("{LOG_FILE}: missing")),
        Some(log) => {
            for row in rows.iter().filter(|row| row.frozen) {
                if !log.contains(&format!("`{}`", row.id)) {
                    out.push(format!(
                        "{LOG_FILE}: does not mention source `{id}` (write it as `{id}`)",
                        id = row.id
                    ));
                }
            }
        }
    }
    let mut cited: BTreeSet<String> = BTreeSet::new();
    for (path, text) in &inputs.files {
        let Some(marker) = comment_marker(path) else {
            continue;
        };
        for (number, line) in text.lines().enumerate() {
            let Some(found) = reference(line, marker) else {
                continue;
            };
            let at = format!("{path}:{}", number + 1);
            if found.is_empty() {
                out.push(format!("{at}: `source:` names no provenance id"));
            }
            for id in found {
                if !ids.contains(id.as_str()) {
                    out.push(format!("{at}: source `{id}` has no row in {SOURCES_FILE}"));
                }
                cited.insert(id);
            }
        }
    }
    let accepted = read_unused(inputs.unused.as_deref(), &mut out);
    let unused: BTreeSet<String> = ids
        .iter()
        .filter(|id| !cited.contains(**id))
        .map(|id| (*id).to_owned())
        .collect();
    for id in unused.difference(&accepted) {
        out.push(format!(
            "{id}: the row is cited by no `source:` comment; cite it, or list it in {UNUSED_FILE}"
        ));
    }
    for id in accepted.difference(&unused) {
        out.push(format!(
            "{UNUSED_FILE}: lists `{id}`, which is cited now or is no row: remove the line"
        ));
    }
    out
}

/// Reads the records and the commented files of the tracked tree and checks them.
#[must_use]
pub fn check_tracked(root: &Path, tracked: &[String]) -> Vec<String> {
    let read = |path: &str| std::fs::read_to_string(root.join(path)).ok();
    let row_prefix = format!("{ROWS_DIR}/");
    let inputs = Inputs {
        sources: read(SOURCES_FILE),
        rows: tracked
            .iter()
            .filter(|path| {
                path.starts_with(&row_prefix)
                    && Path::new(path)
                        .extension()
                        .is_some_and(|extension| extension == "toml")
            })
            .filter_map(|path| Some((path.clone(), read(path)?)))
            .collect(),
        log: read(LOG_FILE),
        notices: read(NOTICES_FILE),
        unused: read(UNUSED_FILE),
        source_table: read(SOURCE_TABLE_FILE),
        files: tracked
            .iter()
            .filter(|path| {
                !SKIPPED_PREFIXES
                    .iter()
                    .any(|prefix| path.starts_with(prefix))
            })
            .filter(|path| comment_marker(path).is_some())
            .filter_map(|path| Some((path.clone(), read(path)?)))
            .collect(),
    };
    let mut problems = check(&inputs);
    if inputs.source_table.is_none() {
        problems.push(format!("{SOURCE_TABLE_FILE}: missing"));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, extra: &str) -> String {
        format!(
            "[[source]]\nid = \"{id}\"\nfact = \"a public fact\"\nurl = \"https://example.org/{id}\"\n\
             licence = \"CC0-1.0\"\ndate = \"2026-11-01\"\nrecorded_by = \"the owner\"\nverified = false\n{extra}"
        )
    }

    fn unused(ids: &[&str]) -> String {
        let mut text = format!("# Dated: 2026-12-14\n# Count: {}\n", ids.len());
        for id in ids {
            text.push_str(id);
            text.push('\n');
        }
        text
    }

    /// A tree with the frozen rows `a` and `b`, the row file `c`, all cited once.
    fn tree() -> Inputs {
        Inputs {
            sources: Some(format!("{}\n{}", row("a", ""), row("b", ""))),
            rows: vec![(format!("{ROWS_DIR}/c.toml"), row("c", ""))],
            log: Some("- `a` read\n- `b` read\n".to_owned()),
            notices: Some("# Notices\n".to_owned()),
            unused: Some(unused(&[])),
            source_table: None,
            files: vec![(
                "crates/x/src/lib.rs".to_owned(),
                "// source: a, b\nfn x() {}\n    // source: c\n".to_owned(),
            )],
        }
    }

    fn mentions(problems: &[String], needle: &str) -> bool {
        problems.iter().any(|problem| problem.contains(needle))
    }

    #[test]
    fn a_clean_tree_passes() {
        assert_eq!(check(&tree()), Vec::<String>::new());
    }

    #[test]
    fn a_comment_that_names_no_row_or_nothing_is_refused() {
        let mut inputs = tree();
        inputs.files.push((
            "crates/x/src/other.rs".to_owned(),
            "// source: a, missing\n// source:\n".to_owned(),
        ));
        let problems = check(&inputs);
        assert!(mentions(
            &problems,
            "crates/x/src/other.rs:1: source `missing` has no row"
        ));
        assert!(mentions(
            &problems,
            "crates/x/src/other.rs:2: `source:` names no provenance id"
        ));
        assert_eq!(problems.len(), 2);
    }

    #[test]
    fn python_shell_and_toml_comments_count_and_prose_does_not() {
        let mut inputs = tree();
        inputs.files = vec![
            ("a.py".to_owned(), "# source: a, b\n".to_owned()),
            ("b.toml".to_owned(), "# source: c\n".to_owned()),
            (
                "c.rs".to_owned(),
                "// see the `// source: nothing` comment\nlet s = \"// source: nothing\";\n"
                    .to_owned(),
            ),
            ("d.md".to_owned(), "// source: nothing\n".to_owned()),
        ];
        assert_eq!(check(&inputs), Vec::<String>::new());
    }

    #[test]
    fn a_row_that_no_comment_cites_is_refused_until_it_is_listed() {
        let mut inputs = tree();
        inputs.files.clear();
        let problems = check(&inputs);
        assert_eq!(problems.len(), 3);
        assert!(mentions(
            &problems,
            "a: the row is cited by no `source:` comment"
        ));
        inputs.unused = Some(unused(&["a", "b", "c"]));
        assert_eq!(check(&inputs), Vec::<String>::new());
    }

    #[test]
    fn the_list_of_unused_rows_is_exact_dated_and_counted() {
        let mut inputs = tree();
        inputs.unused = Some(unused(&["a"]));
        let problems = check(&inputs);
        assert_eq!(problems.len(), 1);
        assert!(mentions(&problems, "lists `a`, which is cited now"));
        inputs.unused = Some("# Count: 0\n".to_owned());
        assert!(mentions(
            &check(&inputs),
            "needs a `# Dated: YYYY-MM-DD` line"
        ));
        inputs.unused = Some("# Dated: 2026-12-14\n# Count: 3\n".to_owned());
        assert!(mentions(
            &check(&inputs),
            "the `# Count:` line says Some(3)"
        ));
        inputs.unused = Some("# Dated: 2026-02-30\n# Count: 0\n".to_owned());
        assert!(mentions(&check(&inputs), "needs a `# Dated"));
        inputs.unused = Some(unused(&["gone"]));
        assert!(mentions(
            &check(&inputs),
            "lists `gone`, which is cited now or is no row"
        ));
    }

    #[test]
    fn a_row_needs_its_fields_a_licence_a_date_and_an_allowed_url() {
        let mut inputs = tree();
        inputs.sources = Some(
            "[[source]]\nid = \"a\"\nfact = \"x\"\n".to_owned()
                + &row("b", "").replace("CC0-1.0", "unknown")
                + &row("d", "").replace("2026-11-01", "2026-13-01")
                + &row("e", "").replace("https://", "http://"),
        );
        let problems = check(&inputs);
        assert!(mentions(&problems, "missing field(s)"));
        assert!(mentions(
            &problems,
            "the licence of the source must be stated"
        ));
        assert!(mentions(&problems, "date '2026-13-01' is not YYYY-MM-DD"));
        assert!(mentions(
            &problems,
            "url must start with https:// or oracle:"
        ));
    }

    #[test]
    fn a_forbidden_input_is_refused_whatever_its_case() {
        for needle in [
            "Decompiled code",
            "a disassembly",
            "leaked source",
            "Decompilation",
        ] {
            let mut inputs = tree();
            inputs.sources = Some(row("a", "").replace("a public fact", needle) + &row("b", ""));
            assert!(
                mentions(&check(&inputs), "names a forbidden input"),
                "{needle}"
            );
        }
        let mut inputs = tree();
        inputs.sources = Some(
            row("a", "").replace(
                "https://example.org/a",
                "https://github.com/TES5Edit/xLODGen/x",
            ) + &row("b", ""),
        );
        assert!(mentions(&check(&inputs), "names a forbidden input"));
    }

    /// A made-up table of sources: one source with markers, one of tier C.
    const MADE_UP_TABLE: &str = r#"
        [defaults]
        cache = "~/.cache/made-up/upstream"

        [sources.blend]
        url = "https://example.org/blend"
        license = "GPL-3.0-or-later"
        tier = "mixed"
        take = "original code"
        markers = ["Made-Up Marker", "other_marker"]

        [sources.closed]
        url = "https://example.org/Closed-Repo.git"
        license = "none"
        tier = "C"
        take = "nothing"
    "#;

    #[test]
    fn the_needles_come_from_the_table_of_sources() {
        let needles = source_needles(MADE_UP_TABLE).unwrap();
        assert_eq!(
            needles,
            ["example.org/closed-repo", "made-up marker", "other_marker"]
        );
        for (fact, url) in [
            ("It holds the Made-Up Marker label", "https://example.org/a"),
            ("a public fact", "https://example.org/Closed-Repo/blob/x"),
            ("an OTHER_MARKER name", "https://example.org/a"),
        ] {
            let mut inputs = tree();
            inputs.source_table = Some(MADE_UP_TABLE.to_owned());
            inputs.sources = Some(
                row("a", "")
                    .replace("a public fact", fact)
                    .replace("https://example.org/a", url)
                    + &row("b", ""),
            );
            assert!(
                mentions(&check(&inputs), "names a forbidden input"),
                "{fact} {url}"
            );
        }
    }

    #[test]
    fn without_a_table_of_sources_only_the_fixed_needles_apply() {
        let mut inputs = tree();
        inputs.sources =
            Some(row("a", "").replace("a public fact", "Made-Up Marker") + &row("b", ""));
        assert_eq!(check(&inputs), Vec::<String>::new());
        inputs.source_table = Some(MADE_UP_TABLE.to_owned());
        assert!(mentions(&check(&inputs), "names a forbidden input"));
        inputs.source_table = Some("not = [valid".to_owned());
        assert!(mentions(&check(&inputs), "ports/sources.toml:"));
    }

    #[test]
    fn ids_are_unique_and_a_row_file_is_named_after_its_id() {
        let mut inputs = tree();
        inputs.rows = vec![
            (format!("{ROWS_DIR}/c.toml"), row("a", "")),
            (
                format!("{ROWS_DIR}/d.toml"),
                format!("{}{}", row("d", ""), row("e", "")),
            ),
            (format!("{ROWS_DIR}/bad.toml"), "not toml [".to_owned()),
            (format!("{ROWS_DIR}/F.toml"), row("F", "")),
        ];
        let problems = check(&inputs);
        assert!(mentions(&problems, "duplicate id"));
        assert!(mentions(&problems, "a row file is named after its id"));
        assert!(mentions(&problems, "must hold exactly one [[source]] row"));
        assert!(mentions(&problems, "not valid TOML"));
        assert!(mentions(&problems, "id F must be lowercase letters"));
    }

    #[test]
    fn the_log_must_mention_each_row_of_the_frozen_table_but_not_of_a_row_file() {
        let mut inputs = tree();
        inputs.log = Some("- `a` read\n".to_owned());
        let problems = check(&inputs);
        assert_eq!(problems.len(), 1);
        assert!(mentions(&problems, "does not mention source `b`"));
        inputs.log = None;
        assert!(mentions(&check(&inputs), "provenance/LOG.md: missing"));
    }

    fn engine_row(url: &str, licence: &str, extra: &str) -> String {
        row("a", extra)
            .replace("https://example.org/a", url)
            .replace("CC0-1.0", licence)
            .replace("a public fact", "taken from nv-rs")
    }

    const GOOD_URL: &str = "https://github.com/JorisJonkers-dev/nv-rs/blob/0123456789012345678901234567890123456789/src/x.rs";
    const GOOD_EXTRA: &str = "second_reader = \"y\"\nengine_notes = \"z\"\n";

    #[test]
    fn an_engine_port_row_with_a_file_at_a_commit_a_licence_and_a_reader_passes() {
        let mut inputs = tree();
        inputs.sources = Some(engine_row(GOOD_URL, "GPL-3.0-or-later", GOOD_EXTRA) + &row("b", ""));
        assert_eq!(check(&inputs), Vec::<String>::new());
    }

    #[test]
    fn an_engine_port_row_is_refused_on_a_branch_a_directory_a_raw_url_or_a_second_licence() {
        let cases = [
            (
                "https://github.com/JorisJonkers-dev/nv-rs/blob/main/src/x.rs",
                "GPL-3.0-or-later",
            ),
            (
                "https://github.com/JorisJonkers-dev/nv-rs/blob/0123456789012345678901234567890123456789/src/",
                "GPL-3.0-or-later",
            ),
            (
                "https://raw.githubusercontent.com/JorisJonkers-dev/nv-rs/0123456789012345678901234567890123456789/x.rs",
                "GPL-3.0-or-later",
            ),
            (GOOD_URL, "MIT OR Apache-2.0"),
            (GOOD_URL, "unlicensed"),
        ];
        for (url, licence) in cases {
            let mut inputs = tree();
            inputs.sources = Some(engine_row(url, licence, GOOD_EXTRA) + &row("b", ""));
            let problems = check(&inputs);
            assert!(
                mentions(&problems, "an engine-port row"),
                "{url} {licence}: {problems:?}"
            );
        }
    }

    #[test]
    fn an_engine_port_row_names_a_second_reader_and_its_notes() {
        let mut inputs = tree();
        inputs.sources = Some(engine_row(GOOD_URL, "GPL-3.0-or-later", "") + &row("b", ""));
        let problems = check(&inputs);
        assert!(mentions(&problems, "names second_reader"));
        assert!(mentions(&problems, "names engine_notes"));
    }

    #[test]
    fn a_row_under_another_licence_needs_a_notice_field_and_a_section_with_text() {
        let mut inputs = tree();
        inputs.sources = Some(engine_row(GOOD_URL, "MIT", GOOD_EXTRA) + &row("b", ""));
        inputs.notices = None;
        let problems = check(&inputs);
        assert!(mentions(&problems, "names licence_notice"));
        assert!(mentions(
            &problems,
            "THIRD-PARTY-NOTICES.md: missing: row `a`"
        ));
        inputs.sources = Some(
            engine_row(
                GOOD_URL,
                "MIT",
                &format!("{GOOD_EXTRA}licence_notice = \"kept\"\n"),
            ) + &row("b", ""),
        );
        inputs.notices = Some("## `a`\n".to_owned());
        assert!(mentions(&check(&inputs), "section `a` has no notice text"));
        inputs.notices = Some("## `a`\nCopyright (c) someone\n".to_owned());
        assert_eq!(check(&inputs), Vec::<String>::new());
        inputs.notices = Some("## `a`\nCopyright\n## `b`\nCopyright\n".to_owned());
        assert!(mentions(
            &check(&inputs),
            "section `b` is not an engine-port row that needs a notice"
        ));
        inputs.notices = Some("# Notices\n".to_owned());
        assert!(mentions(&check(&inputs), "has no section `## `a``"));
    }

    #[test]
    fn dates_are_checked_for_the_calendar() {
        assert!(is_iso_date("2024-02-29"));
        assert!(!is_iso_date("2023-02-29"));
        assert!(!is_iso_date("2026-4-01"));
        assert!(!is_iso_date("2026-00-10"));
    }

    #[test]
    fn the_checked_in_records_pass_today() {
        let root = crate::git::root().expect("the repository root");
        let tracked = crate::git::tracked_paths(&root).expect("tracked files");
        assert_eq!(check_tracked(&root, &tracked), Vec::<String>::new());
    }
}
