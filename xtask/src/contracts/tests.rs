// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;

use super::*;

struct Made(BTreeMap<String, String>);

impl Tree for Made {
    fn paths(&self) -> Result<Vec<String>> {
        Ok(self.0.keys().cloned().collect())
    }

    fn read(&self, path: &str) -> Result<Option<String>> {
        Ok(self.0.get(path).cloned())
    }
}

const NAMES: &str = r#"
before_1_0 = true

[[contract]]
name = "a"
changes = "a/CHANGES.md"

[[contract.files]]
path = "a/schemas/a.v*.json"

[[contract.files]]
path = "a/schemas/b.schema.json"
version = "a/src/lib.rs:VERSION"
"#;

const ONE: &str = r#"{"type":"object","properties":{"word":{"type":"string"}}}"#;
const OTHER: &str = r#"{"type":"object","properties":{"word":{"type":"integer"}}}"#;
const MORE: &str =
    r#"{"type":"object","properties":{"word":{"type":"string"},"new":{"type":"string"}}}"#;

fn tree(files: &[(&str, &str)]) -> Made {
    let mut all = BTreeMap::from([
        (LIST.to_owned(), NAMES.to_owned()),
        ("a/schemas/a.v1.json".to_owned(), ONE.to_owned()),
        ("a/schemas/b.schema.json".to_owned(), ONE.to_owned()),
        (
            "a/src/lib.rs".to_owned(),
            "pub const VERSION: u32 = 1;".to_owned(),
        ),
    ]);
    for (path, text) in files {
        if text.is_empty() {
            all.remove(*path);
        } else {
            all.insert((*path).to_owned(), (*text).to_owned());
        }
    }
    Made(all)
}

fn run_on(now: &[(&str, &str)]) -> Outcome {
    check(&tree(&[]), &tree(now)).expect("the check runs")
}

#[test]
fn nothing_changed_means_nothing_to_say() {
    let outcome = run_on(&[]);
    assert_eq!(outcome.faults, Vec::<String>::new());
    assert_eq!(outcome.compared, 0);
}

#[test]
fn an_allowed_difference_needs_a_new_line_in_the_change_list() {
    let change = ("a/schemas/a.v1.json", MORE);
    let outcome = run_on(&[change]);
    assert_eq!(outcome.faults.len(), 1, "{:?}", outcome.faults);
    assert!(outcome.faults[0].contains("`a.v1.json#/properties/new`"));
    assert!(outcome.faults[0].contains("a/CHANGES.md"));

    let line = "- `a.v1.json#/properties/new`: a second word.\n";
    let outcome = run_on(&[change, ("a/CHANGES.md", line)]);
    assert_eq!(outcome.faults, Vec::<String>::new());
    assert_eq!(outcome.notes, Vec::<String>::new());

    // A line that the base has already says nothing about this change.
    let old = tree(&[("a/CHANGES.md", line)]);
    let outcome = check(&old, &tree(&[change, ("a/CHANGES.md", line)])).expect("runs");
    assert_eq!(outcome.faults.len(), 1);
}

#[test]
fn a_breaking_change_stays_in_its_version_only_when_its_line_says_so() {
    let change = ("a/schemas/a.v1.json", OTHER);
    let quiet = "- `a.v1.json#/properties/word`: a number now.";
    let outcome = run_on(&[change, ("a/CHANGES.md", quiet)]);
    assert_eq!(outcome.faults.len(), 1, "{:?}", outcome.faults);
    assert!(outcome.faults[0].contains("new version"));

    let said = "- `a.v1.json#/properties/word`: Breaks readers: a number now.";
    let outcome = run_on(&[change, ("a/CHANGES.md", said)]);
    assert_eq!(outcome.faults, Vec::<String>::new());
    assert!(outcome.notes[0].contains("keeps its version"));

    let after = NAMES.replace("before_1_0 = true", "before_1_0 = false");
    let outcome = run_on(&[change, ("a/CHANGES.md", said), (LIST, &after)]);
    assert_eq!(outcome.faults.len(), 1);
}

#[test]
fn a_new_number_in_the_name_is_a_new_version() {
    let moved = [("a/schemas/a.v1.json", ""), ("a/schemas/a.v2.json", OTHER)];
    let line = ("a/CHANGES.md", "- `a.v2.json#/properties/word`: a number.");
    let outcome = run_on(&[moved[0], moved[1], line]);
    assert_eq!(outcome.faults, Vec::<String>::new());
    assert_eq!(outcome.notes, Vec::<String>::new());
}

#[test]
fn a_higher_constant_is_a_new_version() {
    let change = ("a/schemas/b.schema.json", OTHER);
    let line = ("a/CHANGES.md", "`b.schema.json#/properties/word`");
    assert_eq!(run_on(&[change, line]).faults.len(), 1);
    let bumped = ("a/src/lib.rs", "pub const VERSION: &[u32] = &[1, 2];");
    let outcome = run_on(&[change, line, bumped]);
    assert_eq!(outcome.faults, Vec::<String>::new());
}

#[test]
fn a_constant_that_moves_is_read_where_each_list_says() {
    let moved = NAMES.replace("a/src/lib.rs:VERSION", "a/src/v.rs:VERSION");
    let outcome = run_on(&[
        ("a/schemas/b.schema.json", OTHER),
        ("a/CHANGES.md", "`b.schema.json#/properties/word`"),
        (LIST, &moved),
        ("a/src/lib.rs", ""),
        ("a/src/v.rs", "pub const VERSION: u32 = 2u32;"),
    ]);
    assert_eq!(outcome.faults, Vec::<String>::new());
    assert_eq!(constant("const V: u32 = 2u32;", "V"), Some(2));
}

#[test]
fn a_schema_that_moves_and_changes_is_still_compared() {
    let wider = NAMES.replace("a/schemas/a.v*.json", "a/**/a.v*.json");
    let old = tree(&[(LIST, &wider)]);
    let new = tree(&[
        (LIST, &wider),
        ("a/schemas/a.v1.json", ""),
        ("a/new/schemas/a.v1.json", OTHER),
    ]);
    let outcome = check(&old, &new).expect("runs");
    assert_eq!(outcome.faults.len(), 1, "{:?}", outcome.faults);
    assert!(outcome.faults[0].contains("`a.v1.json#/properties/word`"));
}

#[test]
fn a_file_that_nothing_can_read_fails_whatever_its_change_list_says() {
    let outcome = run_on(&[
        ("a/schemas/a.v1.json", "{"),
        ("a/CHANGES.md", "`a.v1.json#`: breaks readers"),
    ]);
    assert_eq!(outcome.faults.len(), 1, "{:?}", outcome.faults);
    assert!(outcome.faults[0].contains("cannot be read"));
}

#[test]
fn a_removed_schema_needs_its_line_also_when_the_list_forgets_it() {
    let shorter = NAMES.replace("[[contract.files]]\npath = \"a/schemas/a.v*.json\"", "");
    let gone = [("a/schemas/a.v1.json", ""), (LIST, shorter.as_str())];
    let outcome = run_on(&gone);
    assert_eq!(outcome.faults.len(), 1, "{:?}", outcome.faults);
    assert!(outcome.faults[0].contains("`a.v1.json#`"));
    let line = ("a/CHANGES.md", "`a.v1.json#`: breaks readers: dropped.");
    assert_eq!(
        run_on(&[gone[0], gone[1], line]).faults,
        Vec::<String>::new()
    );
}

#[test]
fn a_schema_that_is_left_out_from_now_on_is_compared_a_last_time() {
    let shorter = NAMES.replace("[[contract.files]]\npath = \"a/schemas/a.v*.json\"", "");
    let left = format!("{shorter}\n[[left_out]]\npath = \"a/schemas/a.v*.json\"\nreason = \"r\"\n");
    let outcome = run_on(&[(LIST, &left), ("a/schemas/a.v1.json", OTHER)]);
    assert_eq!(outcome.faults.len(), 1, "{:?}", outcome.faults);
    assert!(outcome.faults[0].contains("`a.v1.json#/properties/word`"));

    let outcome = run_on(&[(LIST, &left)]);
    assert_eq!(outcome.faults, Vec::<String>::new());
    assert!(outcome.notes[0].contains("no promise any more"));
}

#[test]
fn a_schema_that_moves_unchanged_is_no_difference() {
    let outcome = run_on(&[("a/schemas/a.v1.json", ""), ("a/schemas/a.v2.json", ONE)]);
    assert_eq!(outcome.faults, Vec::<String>::new());
}

#[test]
fn every_committed_schema_is_named_and_nothing_in_the_list_is_stale() {
    let outcome = run_on(&[
        ("c/schemas/new.v1.json", ONE),
        ("c/wit/new.wit", "package a:b@1.0.0;"),
        ("c/contracts/new.v1.json", ONE),
        ("c/contracts/fixtures/new/example.json", ONE),
        ("c/other.json", ONE),
    ]);
    assert_eq!(outcome.faults.len(), 3, "{:?}", outcome.faults);

    let stale = format!("{NAMES}\n[[left_out]]\npath = \"gone/**\"\nreason = \"none\"\n");
    let outcome = run_on(&[(LIST, &stale)]);
    assert!(outcome.faults[0].contains("`gone/**` names no file"));

    let open = NAMES.replace(
        "changes = \"a/CHANGES.md\"",
        "changes = \"a/CHANGES.md\"\nopen = [\"a.v*.json#/$defs/Gone\"]",
    );
    let outcome = run_on(&[(LIST, &open)]);
    assert!(outcome.faults[0].contains("open list"));

    let outcome = run_on(&[("a/src/lib.rs", "nothing")]);
    assert!(outcome.faults[0].contains("no version number"));
}

#[test]
fn the_list_of_this_repository_names_every_schema() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let tree = Working(root);
    let list = List::read(&tree).expect("readable").expect("there");
    let mut faults = Vec::new();
    check_list(&list, &tree, &mut faults).expect("the check runs");
    assert_eq!(faults, Vec::<String>::new());
    let open = BTreeSet::new();
    for path in tree.schemas().expect("listed") {
        let text = tree.read(&path).expect("readable").expect("there");
        // Every file of today can be read through: a change of a text is no difference.
        let other = if is_wit(&path) {
            format!("// a comment\n{text}")
        } else {
            format!("{text}\n")
        };
        assert!(compare(&path, &text, &other, &open).0.is_empty(), "{path}");
    }
}

#[test]
fn a_commit_lists_its_own_files_and_the_schemas_among_them() {
    let root = git::root().expect("the repository root");
    let head = Commit::new(&root, "HEAD".to_owned()).expect("a commit");
    let paths = head.paths().expect("listed");
    assert!(paths.iter().any(|path| path == "xtask/Cargo.toml"));
    assert!(!head.schemas().expect("listed").is_empty());
}
