// SPDX-License-Identifier: GPL-3.0-only

//! Quoted third-party text outside documentation, checked by `cargo xtask lint`
//! (ADR 0048, decision 7 and "Still to build").
//!
//! The decision record says that excerpts of documentation are reworded and cited, and that text
//! under CC BY-SA is quoted in documentation files only, never in code, comments, test data or
//! build inputs. A program cannot tell whose text a sentence is. What it can see is the shape a
//! pasted excerpt has in a comment: a comment block with a line that starts with a quotation
//! mark and runs on for at least [`MIN_QUOTE`] characters, and in the same block a line that
//! starts with `Source:` or holds an `http://` or `https://` address (the citation).
//!
//! What it catches: a quotation of 60 characters or more that begins a comment line and is cited
//! in the same comment block, in a source file (`.rs`, `.py`, `.sh`, `.js`, `.toml`, `.yml`,
//! `.yaml`). What it cannot catch: a pasted excerpt with no quotation mark or no citation next
//! to it, a quote that does not begin its line, text in a string literal, in test data or in a
//! build input, and a quote of another kind of text. It is kept narrow so that it has no false
//! positive; reviewers hold the rest (`copyright-rules`). Documents (`*.md`, `docs/`, `specs/`,
//! `notices/`, `ports/`) are where quotes may sit and are not read; neither is `xtask/`, whose
//! tests spell made-up quotes.

use std::path::Path;

use crate::port_marks::comment_text;

/// A quotation of fewer characters than this (the text after the opening mark) is not refused.
pub const MIN_QUOTE: usize = 60;

const QUOTE_MARKS: [char; 3] = ['"', '\u{201c}', '\u{201e}'];

/// Whether a file is read for quotes.
#[must_use]
pub fn is_read(path: &str) -> bool {
    let code = Path::new(path).extension().is_some_and(|extension| {
        ["rs", "py", "sh", "js", "toml", "yml", "yaml"]
            .iter()
            .any(|wanted| extension.eq_ignore_ascii_case(wanted))
    });
    code && !["docs/", "specs/", "notices/", "ports/", "xtask/"]
        .iter()
        .any(|prefix| path.starts_with(prefix))
}

fn cites(text: &str) -> bool {
    text.starts_with("Source:") || text.contains("http://") || text.contains("https://")
}

/// The lines (counted from 1) where a refused quotation starts in one file's text.
#[must_use]
pub fn quotes(text: &str) -> Vec<usize> {
    let lines: Vec<Option<&str>> = text.lines().map(comment_text).collect();
    let mut found = Vec::new();
    let mut start = 0;
    while start < lines.len() {
        if lines[start].is_none() {
            start += 1;
            continue;
        }
        let mut end = start;
        while end < lines.len() && lines[end].is_some() {
            end += 1;
        }
        let block = &lines[start..end];
        if block.iter().flatten().any(|line| cites(line)) {
            for (offset, line) in block.iter().enumerate() {
                let Some(line) = line else { continue };
                let quoted = line.strip_prefix(QUOTE_MARKS).map(str::chars);
                if quoted.is_some_and(|chars| chars.count() >= MIN_QUOTE) {
                    found.push(start + offset + 1);
                }
            }
        }
        start = end;
    }
    found
}

/// Checks `(path, text)` pairs.
#[must_use]
pub fn check(files: &[(String, String)]) -> Vec<String> {
    files
        .iter()
        .filter(|(path, _)| is_read(path))
        .flat_map(|(path, text)| {
            quotes(text).into_iter().map(move |line| {
                format!(
                    "{path}:{line}: a quotation of {MIN_QUOTE} characters or more next to its source \
                     in a comment: reword it and cite it; quoted documentation text belongs in a \
                     document, never in code (ADR 0048, decision 7)"
                )
            })
        })
        .collect()
}

/// Reads the tracked source files and checks them.
#[must_use]
pub fn check_tracked(root: &Path, tracked: &[String]) -> Vec<String> {
    let files: Vec<(String, String)> = tracked
        .iter()
        .filter(|path| is_read(path))
        .filter_map(|path| Some((path.clone(), std::fs::read_to_string(root.join(path)).ok()?)))
        .collect();
    check(&files)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: &str = "\"The made-up plugin loads its settings before the first frame is drawn and again later.\"";

    #[test]
    fn a_long_quote_next_to_a_source_line_is_refused() {
        let text = format!("// {LONG}\n// Source: the made-up wiki page\nfn x() {{}}\n");
        assert_eq!(quotes(&text), vec![1]);
        let url = format!("// See https://example.org/page\n// {LONG}\n");
        assert_eq!(quotes(&url), vec![2]);
        let python = format!("# Source: a page\n# {LONG}\n");
        assert_eq!(quotes(&python), vec![2]);
    }

    #[test]
    fn a_typographic_opening_mark_counts() {
        let text = "// \u{201c}The made-up plugin loads its settings before the first frame is drawn.\u{201d}\n// https://example.org\n";
        assert_eq!(quotes(text), vec![1]);
    }

    #[test]
    fn a_short_quote_a_quote_with_no_source_or_a_far_source_is_not_refused() {
        assert_eq!(
            quotes("// \"short quote\"\n// Source: a page\n"),
            Vec::<usize>::new()
        );
        assert_eq!(
            quotes(&format!("// {LONG}\nfn x() {{}}\n")),
            Vec::<usize>::new()
        );
        // The citation sits in another comment block.
        let apart = format!("// {LONG}\nfn x() {{}}\n// Source: a page\n");
        assert_eq!(quotes(&apart), Vec::<usize>::new());
    }

    #[test]
    fn text_that_does_not_begin_with_a_quotation_mark_is_not_seen() {
        let text = format!("// Source: a page\n// he said {LONG}\nlet s = {LONG};\n");
        assert_eq!(quotes(&text), Vec::<usize>::new());
    }

    #[test]
    fn documents_and_the_tool_are_not_read() {
        let text = format!("// {LONG}\n// Source: a page\n");
        let files = [
            ("docs/a.rs".to_owned(), text.clone()),
            ("specs/a.toml".to_owned(), text.clone()),
            ("xtask/src/a.rs".to_owned(), text.clone()),
            ("README.md".to_owned(), text.clone()),
            ("crates/x/src/a.rs".to_owned(), text),
        ];
        let problems = check(&files);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].starts_with("crates/x/src/a.rs:1:"));
    }
}
