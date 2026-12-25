// SPDX-License-Identifier: GPL-3.0-only

//! The rule of the claim bot for whether the Paths of two Tasks meet.
//!
//! The rule lives in `.github/scripts/claims.js` and this is a copy, so that a machine can ask before anybody claims.
//! Each function has the name of its twin there. `the_bot_and_overlap_give_the_same_answer` asks both the same pairs.

use crate::pull_request::workspace_of;

/// The list of the feature pages, which `cargo xtask features` writes from the pages beside it.
const PAGE_INDEX: &str = "docs/features/INDEX.md";

/// Where the manifests of a workspace are, as segments below its folder; `*` stands for the name of a crate.
const MANIFESTS: [&[&str]; 4] = [
    &["Cargo.toml"],
    &["xtask", "Cargo.toml"],
    &["workspace-hack", "Cargo.toml"],
    &["crates", "*", "Cargo.toml"],
];

/// The part of a path glob before its first wildcard, and whether it can match more than one path. A glob that ends
/// in `/` is a folder and stands for everything below it.
struct Shape<'a> {
    fixed: &'a str,
    open: bool,
}

fn without_dot(glob: &str) -> &str {
    let text = glob.trim();
    text.strip_prefix("./").unwrap_or(text)
}

fn glob_shape(glob: &str) -> Shape<'_> {
    let text = without_dot(glob);
    match text.find(['*', '?', '[', '{']) {
        Some(at) => Shape {
            fixed: &text[..at],
            open: true,
        },
        None => Shape {
            fixed: text,
            open: text.ends_with('/'),
        },
    }
}

/// Whether two path globs could match a common path. This compares the fixed parts: it can report an overlap that no
/// real path has, and never misses one.
fn globs_overlap(a: &str, b: &str) -> bool {
    let (left, right) = (glob_shape(a), glob_shape(b));
    match (left.open, right.open) {
        (true, true) => left.fixed.starts_with(right.fixed) || right.fixed.starts_with(left.fixed),
        (true, false) => right.fixed.starts_with(left.fixed),
        (false, true) => left.fixed.starts_with(right.fixed),
        (false, false) => left.fixed == right.fixed,
    }
}

/// Whether `*` and `?` in a pattern can stand for what `name` has there. Names are those of [`MANIFESTS`].
fn wildcards_match(pattern: &str, name: &str) -> bool {
    let mut rest = pattern.chars();
    match rest.next() {
        None => name.is_empty(),
        Some('*') => {
            // Several stars in a row say no more than one, and would take very long to try.
            let rest = rest.as_str().trim_start_matches('*');
            (0..=name.len()).any(|at| wildcards_match(rest, &name[at..]))
        }
        Some(c) => {
            name.starts_with(|n| c == '?' || c == n) && wildcards_match(rest.as_str(), &name[1..])
        }
    }
}

/// Whether one segment of a glob can match one segment of a manifest's path. A pattern with `[` or `{` matches
/// nothing here, so the lock file still counts.
fn segment_matches(pattern: &str, name: &str) -> bool {
    !pattern.contains(['[', '{']) && (name == "*" || wildcards_match(pattern, name))
}

/// Whether the segments of a glob can match those of a manifest's path. `**` stands for any number of them.
fn segments_match(glob: &[&str], path: &[&str]) -> bool {
    match (glob, path) {
        (["**", rest @ ..], _) => {
            segments_match(rest, path) || (!path.is_empty() && segments_match(glob, &path[1..]))
        }
        ([pattern, rest @ ..], [name, below @ ..]) => {
            segment_matches(pattern, name) && segments_match(rest, below)
        }
        _ => glob.is_empty() && path.is_empty(),
    }
}

/// Whether a glob can match a manifest of the workspace in `folder`, given as segments.
fn can_hold_manifest(glob: &str, folder: &[&str]) -> bool {
    let text = without_dot(glob);
    let mut segments: Vec<&str> = text.strip_suffix('/').unwrap_or(text).split('/').collect();
    // A folder stands for everything below it, and a star at the end too.
    if text.ends_with('/') {
        segments.extend(["*", "**"]);
    } else if text.ends_with('*') {
        segments.push("**");
    }
    segments.dedup_by(|a, b| *a == "**" && *b == "**");
    MANIFESTS
        .iter()
        .any(|manifest| segments_match(&segments, &[folder, manifest].concat()))
}

/// The Paths of a Task that can keep it apart from another one. The lock file of a workspace follows from its
/// manifests and from those of the root workspace, so it does not count for a Task that can change one of them; the index
/// of the feature pages follows from the pages in the same way. Each counts for a Task that names it alone.
fn paths_to_compare(paths: &[String]) -> Vec<&str> {
    let is_index = |path: &str| {
        let shape = glob_shape(path);
        !shape.open && shape.fixed == PAGE_INDEX
    };
    // A folder or a glob can hold a page; a path that names one file does when that file is a page.
    let can_hold_page = |path: &str| {
        (glob_shape(path).open || path.trim().strip_suffix(".md").is_some())
            && globs_overlap(path, "docs/features/")
    };
    let others = || paths.iter().map(String::as_str);
    others()
        .filter(|path| {
            if is_index(path) {
                return !others().any(|other| !is_index(other) && can_hold_page(other));
            }
            let shape = glob_shape(path);
            let Some(folder) = workspace_of(shape.fixed).filter(|_| !shape.open) else {
                return true;
            };
            let folder: Vec<&str> = folder.split_terminator('/').collect();
            !others()
                .any(|other| can_hold_manifest(other, &[]) || can_hold_manifest(other, &folder))
        })
        .collect()
}

/// Every pair of paths, one from each list, that keeps two Tasks apart. The bot names the first one.
pub fn meeting(mine: &[String], theirs: &[String]) -> Vec<(String, String)> {
    let theirs = paths_to_compare(theirs);
    paths_to_compare(mine)
        .into_iter()
        .flat_map(|a| theirs.iter().map(move |b| (a, *b)))
        .filter(|(a, b)| globs_overlap(a, b))
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect()
}
