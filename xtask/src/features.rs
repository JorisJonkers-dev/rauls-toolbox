// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask features`: writes `docs/features/INDEX.md` from the feature pages, or with
//! `--check` fails when it is stale.
//!
//! A page is a file `docs/features/<name>.md` other than `README.md` and `INDEX.md`. It starts
//! with a level-one title; the first paragraph after the title starts with `Summary:` and holds
//! one line. The index lists the pages sorted by title, so two branches that each add a page
//! never edit the same line.

use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result, bail};
use clap::Args;

use crate::git;

const DIR: &str = "docs/features";
const INDEX: &str = "INDEX.md";
const NOT_PAGES: &[&str] = &["README.md", INDEX];
const SUMMARY: &str = "Summary:";

/// Arguments of `cargo xtask features`.
#[derive(Debug, Args)]
pub struct FeaturesArgs {
    /// Do not write; fail when the index is out of date or a page lacks its title or summary.
    #[arg(long)]
    check: bool,
}

/// The title and the one-line summary of one page.
#[derive(Debug, PartialEq, Eq)]
struct Entry {
    file: String,
    title: String,
    summary: String,
}

/// Reads the title and the summary of one page, or says what is missing.
fn entry(file: &str, text: &str) -> Result<Entry, String> {
    let mut lines = text.lines();
    let title = match lines.next() {
        Some(line) if line.starts_with("# ") && !line[2..].trim().is_empty() => {
            line[2..].trim().to_string()
        }
        _ => {
            return Err(format!(
                "{file}: the first line must be a title, `# <Title>`"
            ));
        }
    };
    let summary = lines
        .map(str::trim)
        .find(|line| !line.is_empty())
        .and_then(|line| line.strip_prefix(SUMMARY))
        .map(|rest| rest.trim().to_string())
        .filter(|rest| !rest.is_empty());
    match summary {
        Some(summary) => Ok(Entry {
            file: file.to_string(),
            title,
            summary,
        }),
        None => Err(format!(
            "{file}: the first paragraph after the title must be one line that starts with `{SUMMARY}`"
        )),
    }
}

/// The index text for pages given as `(file name, text)`, or every problem found.
fn index(pages: &[(String, String)]) -> Result<String, Vec<String>> {
    let mut entries = Vec::new();
    let mut problems = Vec::new();
    for (file, text) in pages {
        match entry(file, text) {
            Ok(found) => entries.push(found),
            Err(problem) => problems.push(problem),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    entries.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then_with(|| a.file.cmp(&b.file))
    });
    let mut out = String::from(
        "<!-- Generated from the pages by `cargo xtask features`. Do not edit. -->\n\n\
         # Feature pages\n\nOne line per page, sorted by title.\n\n",
    );
    for found in &entries {
        let _ = writeln!(
            out,
            "- [{}]({}): {}",
            found.title, found.file, found.summary
        );
    }
    Ok(out)
}

/// The pages of the folder as `(file name, text)`, sorted by file name.
fn read_pages(dir: &Path) -> Result<Vec<(String, String)>> {
    let mut pages = Vec::new();
    for item in std::fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let path = item?.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if path.extension().is_none_or(|ext| ext != "md") || NOT_PAGES.contains(&name) {
            continue;
        }
        pages.push((name.to_string(), std::fs::read_to_string(&path)?));
    }
    pages.sort();
    Ok(pages)
}

/// Writes or checks `docs/features/INDEX.md`.
pub fn run(args: &FeaturesArgs) -> Result<()> {
    let root = git::root()?;
    let dir = root.join(DIR);
    let wanted = match index(&read_pages(&dir)?) {
        Ok(text) => text,
        Err(problems) => bail!("{}", problems.join("\n")),
    };
    let path = dir.join(INDEX);
    if args.check {
        let found = std::fs::read_to_string(&path).unwrap_or_default();
        if found != wanted {
            bail!("{DIR}/{INDEX} is out of date. Run `cargo xtask features`.");
        }
        return Ok(());
    }
    std::fs::write(&path, wanted).with_context(|| format!("cannot write {DIR}/{INDEX}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(file: &str, text: &str) -> (String, String) {
        (file.to_string(), text.to_string())
    }

    #[test]
    fn a_page_gives_its_title_and_summary() {
        let found = entry("a.md", "# Alpha\n\nSummary: Does a thing.\n\n## State\n").unwrap();
        assert_eq!(found.title, "Alpha");
        assert_eq!(found.summary, "Does a thing.");
    }

    #[test]
    fn a_missing_title_is_named() {
        let problem = entry("a.md", "Summary: x\n").unwrap_err();
        assert!(problem.starts_with("a.md:") && problem.contains("title"));
        assert!(entry("a.md", "## Not level one\n\nSummary: x\n").is_err());
        assert!(entry("a.md", "# \n\nSummary: x\n").is_err());
        assert!(entry("a.md", "").is_err());
    }

    #[test]
    fn a_missing_summary_is_named() {
        for text in [
            "# Alpha\n",
            "# Alpha\n\nIt does a thing.\n",
            "# Alpha\n\nSummary:\n",
            "# Alpha\n\n## State\n\nSummary: late\n",
        ] {
            let problem = entry("a.md", text).unwrap_err();
            assert!(problem.contains("Summary:"), "{text:?}");
        }
    }

    #[test]
    fn the_index_is_sorted_by_title_without_regard_to_case() {
        let text = index(&[
            page("z.md", "# apple\n\nSummary: one\n"),
            page("a.md", "# Banana\n\nSummary: two\n"),
            page("m.md", "# Cherry\n\nSummary: three\n"),
        ])
        .unwrap();
        let apple = text.find("[apple](z.md)").unwrap();
        let banana = text.find("[Banana](a.md)").unwrap();
        let cherry = text.find("[Cherry](m.md)").unwrap();
        assert!(apple < banana && banana < cherry);
    }

    #[test]
    fn the_output_does_not_depend_on_the_order_of_the_input() {
        let a = page("a.md", "# Same\n\nSummary: one\n");
        let b = page("b.md", "# Same\n\nSummary: two\n");
        let forward = index(&[a.clone(), b.clone()]).unwrap();
        let backward = index(&[b, a]).unwrap();
        assert_eq!(forward, backward);
    }

    #[test]
    fn every_problem_is_reported() {
        let problems = index(&[
            page("a.md", "no title\n"),
            page("b.md", "# B\n\nno summary\n"),
            page("c.md", "# C\n\nSummary: fine\n"),
        ])
        .unwrap_err();
        assert_eq!(problems.len(), 2);
    }

    #[test]
    fn the_index_lists_one_line_per_page() {
        let text = index(&[page("a.md", "# A\n\nSummary: one.\n")]).unwrap();
        assert!(text.contains("- [A](a.md): one.\n"));
        assert!(text.starts_with("<!-- Generated"));
    }
}
