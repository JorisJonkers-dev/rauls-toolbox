// SPDX-License-Identifier: GPL-3.0-only

//! The committed JSON schemas match the types, and every example document reads, round-trips
//! and validates against its schema.
//!
//! Run with `UPDATE_SCHEMAS=1` to rewrite the files under `crates/nvdiag-contract/schemas/`.

use std::fs;
use std::path::PathBuf;

use nvdiag_contract::benchmark::BenchmarkReport;
use nvdiag_contract::bundle::BundleManifest;
use nvdiag_contract::log::{LogHeader, LogLine, LogRecord};
use nvdiag_contract::stability::StabilityReport;
use schemars::{Schema, schema_for};
use serde_json::Value;

fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn check(name: &str, schema: &Schema) {
    let mut text = serde_json::to_string_pretty(schema).unwrap();
    text.push('\n');
    let path = folder("schemas").join(name);
    if std::env::var_os("UPDATE_SCHEMAS").is_some() {
        fs::create_dir_all(folder("schemas")).unwrap();
        fs::write(&path, &text).unwrap();
        return;
    }
    let committed = fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == text,
        "{} is stale or missing. Run: UPDATE_SCHEMAS=1 cargo nextest run -p nvdiag-contract --test schemas",
        path.display()
    );
}

#[test]
fn the_benchmark_report_schema_is_current() {
    check(
        "benchmark-report.schema.json",
        &schema_for!(BenchmarkReport),
    );
}

#[test]
fn the_stability_report_schema_is_current() {
    check(
        "stability-report.schema.json",
        &schema_for!(StabilityReport),
    );
}

#[test]
fn the_bundle_manifest_schema_is_current() {
    check(
        "support-bundle-manifest.schema.json",
        &schema_for!(BundleManifest),
    );
}

#[test]
fn the_log_schemas_are_current() {
    check("log-header.schema.json", &schema_for!(LogHeader));
    check("log-record.schema.json", &schema_for!(LogRecord));
}

#[test]
fn the_example_log_is_read_and_every_line_fits_its_schema() {
    let header = validator("log-header.schema.json");
    let record = validator("log-record.schema.json");
    let text = fs::read_to_string(folder("examples").join("run-log.jsonl")).unwrap();
    for line in text.lines() {
        let original: Value = serde_json::from_str(line).unwrap();
        let read = LogLine::parse(line).unwrap();
        match &read {
            LogLine::Header(_) => assert!(header.is_valid(&original), "{line}"),
            LogLine::Record(_) => assert!(record.is_valid(&original), "{line}"),
            LogLine::Late(_) => {}
        }
        let again: Value = serde_json::from_str(&read.to_json()).unwrap();
        assert_eq!(original, again, "a line changed on the way through");
    }
    assert_eq!(text.lines().count(), 5);
}

fn validator(schema_file: &str) -> jsonschema::Validator {
    let text = fs::read_to_string(folder("schemas").join(schema_file)).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    jsonschema::validator_for(&schema).unwrap()
}

/// Reads an example with `read`, writes it back, and checks both texts against the schema.
fn round_trips<T>(example: &str, schema_file: &str, read: fn(&str) -> T, write: fn(&T) -> String)
where
    T: PartialEq + std::fmt::Debug,
{
    let text = fs::read_to_string(folder("examples").join(example)).unwrap();
    let original: Value = serde_json::from_str(&text).unwrap();
    let validator = validator(schema_file);
    assert!(validator.is_valid(&original), "{example} fails its schema");

    let document = read(&text);
    let written = write(&document);
    let again: Value = serde_json::from_str(&written).unwrap();
    assert_eq!(original, again, "{example} changed on the way through");
    assert!(validator.is_valid(&again));
    assert_eq!(document, read(&written));
}

#[test]
fn the_benchmark_example_round_trips_and_validates() {
    round_trips(
        "benchmark-report.json",
        "benchmark-report.schema.json",
        |text| BenchmarkReport::from_json(text).unwrap(),
        BenchmarkReport::to_json,
    );
}

#[test]
fn the_stability_example_round_trips_and_validates() {
    round_trips(
        "stability-report.json",
        "stability-report.schema.json",
        |text| StabilityReport::from_json(text).unwrap(),
        StabilityReport::to_json,
    );
}

#[test]
fn the_bundle_example_round_trips_and_validates() {
    round_trips(
        "support-bundle-manifest.json",
        "support-bundle-manifest.schema.json",
        |text| BundleManifest::from_json(text).unwrap(),
        BundleManifest::to_json,
    );
}

#[test]
fn the_schemas_refuse_a_document_without_a_version_or_with_a_bad_digest() {
    let report: Value = serde_json::from_str(
        &fs::read_to_string(folder("examples").join("stability-report.json")).unwrap(),
    )
    .unwrap();
    let mut without_version = report.clone();
    without_version
        .as_object_mut()
        .unwrap()
        .remove("schema_version");
    assert!(!validator("stability-report.schema.json").is_valid(&without_version));

    let mut outcome = report;
    outcome["outcome"] = Value::from("exploded");
    assert!(!validator("stability-report.schema.json").is_valid(&outcome));

    let mut manifest: Value = serde_json::from_str(
        &fs::read_to_string(folder("examples").join("support-bundle-manifest.json")).unwrap(),
    )
    .unwrap();
    manifest["entries"][0]["sha256"] = Value::from("not hex");
    assert!(!validator("support-bundle-manifest.schema.json").is_valid(&manifest));
}
