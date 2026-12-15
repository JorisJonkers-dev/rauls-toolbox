// SPDX-License-Identifier: GPL-3.0-only

//! Checking a support bundle manifest before anything is unpacked.

use std::collections::BTreeSet;

use nvdiag_contract::bundle::BundleManifest;

/// What is wrong with an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The path is empty.
    EmptyPath,
    /// The path is absolute: it starts with a separator or a drive letter.
    AbsolutePath(String),
    /// The path has a `..` segment and could leave the bundle's folder.
    ParentSegment(String),
    /// Another entry has the same path.
    DuplicatePath(String),
}

/// The path with `\` read as a separator, as a Windows unpacker would.
fn normalised(path: &str) -> String {
    path.replace('\\', "/")
}

fn is_absolute(path: &str) -> bool {
    let bytes = path.as_bytes();
    path.starts_with('/')
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
}

/// Every unsafe entry of a manifest, in entry order. An empty list means the manifest is safe
/// to unpack. A path is reported once per problem it has; a duplicate is reported at its second
/// and later occurrences.
#[must_use]
pub fn check(manifest: &BundleManifest) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for entry in &manifest.entries {
        let path = normalised(&entry.path);
        if path.is_empty() {
            problems.push(Problem::EmptyPath);
            continue;
        }
        if is_absolute(&path) {
            problems.push(Problem::AbsolutePath(entry.path.clone()));
        }
        if path.split('/').any(|segment| segment == "..") {
            problems.push(Problem::ParentSegment(entry.path.clone()));
        }
        if !seen.insert(path) {
            problems.push(Problem::DuplicatePath(entry.path.clone()));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdiag_contract::bundle::{BundleEntry, EntryKind};

    fn manifest(paths: &[&str]) -> BundleManifest {
        let mut manifest = BundleManifest::new("b", "now");
        manifest.entries = paths
            .iter()
            .map(|path| BundleEntry {
                path: (*path).to_owned(),
                kind: EntryKind::Other,
                sha256: "0".repeat(64),
            })
            .collect();
        manifest
    }

    #[test]
    fn plain_relative_unique_paths_are_safe() {
        assert_eq!(
            check(&manifest(&["a.log", "logs/b.log", "x/..y/z", "a..b"])),
            Vec::<Problem>::new()
        );
    }

    #[test]
    fn absolute_paths_are_found_in_every_spelling() {
        for path in ["/etc/passwd", "\\share\\x", "C:\\x", "c:/x"] {
            assert_eq!(
                check(&manifest(&[path])),
                [Problem::AbsolutePath(path.to_owned())],
                "{path}"
            );
        }
    }

    #[test]
    fn a_parent_segment_is_found_with_either_separator() {
        for path in ["../x", "a/../b", "a\\..\\b", "a/.."] {
            assert_eq!(
                check(&manifest(&[path])),
                [Problem::ParentSegment(path.to_owned())],
                "{path}"
            );
        }
    }

    #[test]
    fn the_second_occurrence_of_a_path_is_a_duplicate() {
        assert_eq!(
            check(&manifest(&["a", "b", "a"])),
            [Problem::DuplicatePath("a".to_owned())]
        );
    }

    #[test]
    fn two_spellings_of_one_path_are_duplicates() {
        assert_eq!(
            check(&manifest(&["a/b", "a\\b"])),
            [Problem::DuplicatePath("a\\b".to_owned())]
        );
    }

    #[test]
    fn an_empty_path_is_a_problem() {
        assert_eq!(check(&manifest(&[""])), [Problem::EmptyPath]);
    }

    #[test]
    fn an_absolute_path_with_a_parent_segment_has_both_problems() {
        assert_eq!(
            check(&manifest(&["/a/../b"])),
            [
                Problem::AbsolutePath("/a/../b".to_owned()),
                Problem::ParentSegment("/a/../b".to_owned())
            ]
        );
    }
}
