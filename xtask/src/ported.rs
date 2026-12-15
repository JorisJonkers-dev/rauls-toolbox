// SPDX-License-Identifier: GPL-3.0-only

//! The header that marks a ported file, and its agreement with the ledger.
//!
//! A file that holds code taken from another project carries, in its first lines, a comment
//! `Ported-From: <source>/<ledger id>`. A file without that line is the project's own work.
//! The mark is per file, so a crate can mix fresh and ported files (docs/adr/0025).
//!
//! Two rules, checked by `cargo xtask ledger check`:
//!
//! 1. every `Ported-From` line names a ledger entry of a kind that lands code;
//! 2. every such entry has its mark: the `home` file itself, or at least one file under the
//!    `home` folder.

use std::collections::BTreeSet;

/// The text that starts the mark.
pub const MARK: &str = "Ported-From:";
/// How many lines at the top of a file are searched for the mark.
const HEADER_LINES: usize = 12;

/// The `(source, id)` pairs a file's header names.
#[must_use]
pub fn marks(content: &str) -> Vec<(String, String)> {
    content
        .lines()
        .take(HEADER_LINES)
        .filter_map(|line| {
            let (before, rest) = line.split_once(MARK)?;
            // Only a comment leader may come before the mark, so prose that names it is not one.
            if !before
                .chars()
                .all(|c| c.is_whitespace() || "/*#-!;".contains(c))
            {
                return None;
            }
            let (source, id) = rest.trim().trim_end_matches("*/").trim().split_once('/')?;
            (!source.is_empty() && !id.is_empty()).then(|| (source.to_owned(), id.to_owned()))
        })
        .collect()
}

/// A ledger entry, as far as this check needs it.
#[derive(Debug, Clone)]
pub struct Piece {
    /// The source's id.
    pub source: String,
    /// The entry's id.
    pub id: String,
    /// Where the piece lives, relative to the repository root.
    pub home: Option<String>,
    /// Whether the entry's kind lands code.
    pub lands_code: bool,
}

/// Compares the marks in the tree with the ledger. `files` holds each tracked path with the
/// marks found in it.
#[must_use]
pub fn check(files: &[(String, Vec<(String, String)>)], pieces: &[Piece]) -> Vec<String> {
    let mut problems = Vec::new();
    let known: BTreeSet<(&str, &str)> = pieces
        .iter()
        .filter(|piece| piece.lands_code)
        .map(|piece| (piece.source.as_str(), piece.id.as_str()))
        .collect();
    for (path, found) in files {
        for (source, id) in found {
            if !known.contains(&(source.as_str(), id.as_str())) {
                problems.push(format!(
                    "{path}: `{MARK} {source}/{id}` names no ledger entry that lands code \
                     (ports/ledger/{source}/{id}.toml)"
                ));
            }
        }
    }
    for piece in pieces.iter().filter(|piece| piece.lands_code) {
        let Some(home) = &piece.home else { continue };
        let folder = format!("{}/", home.trim_end_matches('/'));
        let marked = files.iter().any(|(path, found)| {
            (path == home || path.starts_with(&folder))
                && found
                    .iter()
                    .any(|(source, id)| *source == piece.source && *id == piece.id)
        });
        if !marked {
            problems.push(format!(
                "ports/ledger/{}/{}.toml: no file at `{home}` carries `{MARK} {}/{}`",
                piece.source, piece.id, piece.source, piece.id
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(home: &str, lands_code: bool) -> Piece {
        Piece {
            source: "made-up".to_owned(),
            id: "reader".to_owned(),
            home: Some(home.to_owned()),
            lands_code,
        }
    }

    fn file(path: &str, content: &str) -> (String, Vec<(String, String)>) {
        (path.to_owned(), marks(content))
    }

    const MARKED: &str = "// SPDX-License-Identifier: MIT\n// Ported-From: made-up/reader\n";

    #[test]
    fn the_mark_is_read_from_line_and_block_comments() {
        assert_eq!(marks(MARKED), [("made-up".to_owned(), "reader".to_owned())]);
        assert_eq!(
            marks("/* Ported-From: a/b */"),
            [("a".to_owned(), "b".to_owned())]
        );
        assert_eq!(marks("// Ported-From: nothing").len(), 0);
        assert_eq!(
            marks("//! carries `Ported-From: a/b` in its header").len(),
            0
        );
        let late = format!("{}// Ported-From: a/b\n", "\n".repeat(HEADER_LINES));
        assert_eq!(marks(&late).len(), 0);
    }

    #[test]
    fn a_marked_home_file_and_a_marked_file_in_a_home_folder_pass() {
        let files = [
            file("crates/x/src/reader.rs", MARKED),
            file("crates/x/src/own.rs", ""),
        ];
        assert_eq!(
            check(&files, &[piece("crates/x/src/reader.rs", true)]).len(),
            0
        );
        assert_eq!(check(&files, &[piece("crates/x/src", true)]).len(), 0);
    }

    #[test]
    fn a_mark_without_an_entry_is_refused() {
        let files = [file("crates/x/src/reader.rs", MARKED)];
        assert_eq!(check(&files, &[]).len(), 1);
        assert_eq!(
            check(&files, &[piece("crates/x/src/reader.rs", false)]).len(),
            1
        );
    }

    #[test]
    fn an_entry_without_a_mark_is_refused() {
        let files = [file(
            "crates/x/src/reader.rs",
            "// SPDX-License-Identifier: MIT\n",
        )];
        let problems = check(&files, &[piece("crates/x/src/reader.rs", true)]);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("no file at"));
    }

    #[test]
    fn a_fresh_file_next_to_a_ported_one_needs_no_entry() {
        let files = [file(
            "crates/x/src/own.rs",
            "// SPDX-License-Identifier: GPL-3.0-only\n",
        )];
        assert_eq!(check(&files, &[]).len(), 0);
    }
}
