// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The Toolbox's own Contracts: the schema files in `contracts/` equal the ones generated from the Rust types, and
//! every fixture in `contracts/fixtures/<name>/` is valid against its schema and reads back into its type unchanged.
//! Every snapshot in `contracts/snapshots/` equals the schema that its Component publishes.
//! `RAUL_BLESS_CONTRACTS=1 cargo test -p raul-core --test contracts` rewrites the schema files.

use raul_testkit::{covers, ids};
use std::path::{Path, PathBuf};

use raul_core::contracts::OWN;
use raul_core::journal::JournalDoc;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

fn contracts_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../raul-drivers/contracts")
}

fn fixtures(name: &str) -> Vec<(PathBuf, Value)> {
    let dir = contracts_dir().join("fixtures").join(name);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|p| {
            let text = std::fs::read_to_string(&p).unwrap();
            let value =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            (p, value)
        })
        .collect()
}

fn validator(schema_text: &str) -> jsonschema::Validator {
    jsonschema::validator_for(&serde_json::from_str(schema_text).unwrap()).unwrap()
}

fn assert_valid(validator: &jsonschema::Validator, value: &Value, what: &str) {
    let errors: Vec<String> = validator
        .iter_errors(value)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{what}: {errors:?}");
}

fn reads_back<T: Serialize + DeserializeOwned>(name: &str) -> Vec<T> {
    fixtures(name)
        .into_iter()
        .map(|(path, value)| {
            let doc: T = serde_json::from_value(value.clone())
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(
                serde_json::to_value(&doc).unwrap(),
                value,
                "{}",
                path.display()
            );
            doc
        })
        .collect()
}

#[test]
fn every_schema_file_equals_the_generated_schema() {
    covers(&[ids::contracts::documents::SCHEMAS_EQUAL_TYPES]);
    for own in OWN {
        let path = contracts_dir().join(own.file_name());
        let generated = (own.schema)();
        if std::env::var_os("RAUL_BLESS_CONTRACTS").is_some() {
            std::fs::write(&path, &generated).unwrap();
        }
        let committed =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(
            committed.replace("\r\n", "\n"),
            generated,
            "{} differs from the type; run with RAUL_BLESS_CONTRACTS=1 and review the change",
            own.file_name()
        );
    }
}

#[test]
fn every_fixture_is_valid_against_its_schema() {
    covers(&[ids::contracts::documents::FIXTURES_VALID]);
    for own in OWN {
        let validator = validator(&(own.schema)());
        let found = fixtures(own.name);
        assert!(!found.is_empty(), "no fixture for {}", own.name);
        for (path, value) in found {
            assert_valid(&validator, &value, &path.display().to_string());
        }
    }
}

/// Where each pinned Component keeps the schemas it attaches to its releases.
const SNAPSHOT_SOURCES: [(&str, &str); 1] = [("lodwright-rs", "../lodwright-contract/schemas")];

#[test]
fn every_snapshot_equals_the_schema_of_the_pinned_component() {
    covers(&[ids::contracts::documents::COMPONENT_SNAPSHOTS]);
    let root = contracts_dir().join("..");
    let text = |p: &Path| {
        std::fs::read_to_string(p)
            .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
            .replace("\r\n", "\n")
    };
    let snapshots = contracts_dir().join("snapshots");
    let mut dirs: Vec<String> = std::fs::read_dir(&snapshots)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    dirs.sort();
    let mut known: Vec<String> = SNAPSHOT_SOURCES.iter().map(|(c, _)| (*c).into()).collect();
    known.sort();
    assert_eq!(dirs, known, "a snapshot folder without a source here");
    for (component, source) in SNAPSHOT_SOURCES {
        let dir = snapshots.join(component);
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        assert!(!files.is_empty(), "{}: no snapshot", dir.display());
        for snapshot in files {
            let published = root.join(source).join(snapshot.file_name().unwrap());
            assert_eq!(
                text(&snapshot),
                text(&published),
                "{} differs from {} at the pinned release",
                snapshot.display(),
                published.display()
            );
        }
    }
}

#[test]
fn journal_fixtures_read_back_and_another_version_or_document_is_not_valid() {
    covers(&[ids::contracts::documents::OTHER_VERSION_INVALID]);
    for doc in reads_back::<JournalDoc>("raul-journal") {
        assert!(doc.finished.iter().all(|f| doc.plan.contains(f)));
        assert_eq!(doc.complete, doc.finished.len() == doc.plan.len());
    }
    let validator = validator(&raul_core::journal::schema());
    for (path, old) in fixtures("raul-journal-v0") {
        assert!(!validator.is_valid(&old), "{}", path.display());
    }
    let (_, good) = fixtures("raul-journal").remove(0);
    let mut newer = good.clone();
    newer["schema_version"] = 2.into();
    assert!(!validator.is_valid(&newer));
    let mut other = good;
    other["contract"] = "ttwright-result".into();
    assert!(!validator.is_valid(&other));
}
