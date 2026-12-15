// SPDX-License-Identifier: GPL-3.0-only

//! The committed JSON schemas match the types.
//!
//! Run with `UPDATE_SCHEMAS=1` to rewrite the files under `crates/nvplay-contract/schemas/`.

use std::fs;
use std::path::PathBuf;

use nvplay_contract::describe::Description;
use nvplay_contract::events::Event;
use nvplay_contract::plan::LaunchPlan;
use schemars::{Schema, schema_for};

fn schema_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schemas")
}

fn check(name: &str, schema: &Schema) {
    let mut text = serde_json::to_string_pretty(schema).unwrap();
    text.push('\n');
    let path = schema_folder().join(name);
    if std::env::var_os("UPDATE_SCHEMAS").is_some() {
        fs::create_dir_all(schema_folder()).unwrap();
        fs::write(&path, &text).unwrap();
        return;
    }
    let committed = fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == text,
        "{} is stale or missing. Run: UPDATE_SCHEMAS=1 cargo nextest run -p nvplay-contract --test schemas",
        path.display()
    );
}

#[test]
fn the_event_schema_is_current() {
    check("event.schema.json", &schema_for!(Event));
}

#[test]
fn the_description_schema_is_current() {
    check("description.schema.json", &schema_for!(Description));
}

#[test]
fn the_launch_plan_schema_is_current() {
    check("launch-plan.schema.json", &schema_for!(LaunchPlan));
}
