// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-drivers
//! The `raul-events` v1 Contract: the JSON lines a driver command (`raul ttw --json`, later `raul lod generate
//! --json`) prints on standard output while it runs. Every line is one [`EventLine`]; the last one is always
//! `finished`. A `result` line comes right before it whenever the command got far enough to have one.

use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The Contract name of an event line.
pub const CONTRACT: &str = "raul-events";

/// The version of the event lines this build prints.
pub const SCHEMA_VERSION: u32 = 1;

/// One line of the stream.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EventLine {
    /// The line's version; 1.
    #[schemars(extend("const" = 1))]
    pub schema_version: u32,
    /// Always `raul-events`.
    #[schemars(extend("const" = "raul-events"))]
    pub contract: String,
    /// The line's number in the stream, from 1.
    pub seq: u64,
    /// The `raul` command that prints the stream, for example `ttw`.
    pub command: String,
    /// What happened.
    #[serde(flatten)]
    pub event: Event,
}

/// Takes `minutes_left` out of what a `progress` line must have: the line leaves it out when it is not known, and a
/// stream written before the field existed has none.
fn minutes_left_is_optional(schema: &mut serde_json::Value) {
    let variants = schema
        .get_mut("oneOf")
        .and_then(serde_json::Value::as_array_mut);
    for variant in variants.into_iter().flatten() {
        if let Some(required) = variant
            .get_mut("required")
            .and_then(serde_json::Value::as_array_mut)
        {
            required.retain(|name| name != "minutes_left");
        }
    }
}

/// What happened.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// The checks passed and the Component program is about to start.
    Started {
        /// Nothing is written.
        dry_run: bool,
        /// The run continues an interrupted one (`--resume`).
        resume: bool,
        /// The Instance.
        instance: PathBuf,
        /// The Profile that gets the result.
        profile: String,
        /// The Component that runs: its program, or the raul executable when it is linked into raul.
        tool: ToolInfo,
    },
    /// A phase of the Component's work began. The phases are the Component's own (for `ttw`: `package`,
    /// `preflight`, `checks`, `assets`, `post_install`), then the Toolbox's: `add_mod`.
    Phase {
        /// The phase.
        phase: String,
    },
    /// Progress within the current phase.
    Progress {
        /// The phase.
        phase: String,
        /// Items done so far.
        done: u64,
        /// Items in total; 0 when the total is not known yet.
        of: u64,
        /// What is being worked on, for people.
        message: Option<String>,
        /// An estimate of the minutes the run still needs, when the Component gives one (lodwright does, once the run
        /// has gone on long enough to say). Left out of the line when it is not known.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        minutes_left: Option<u64>,
    },
    /// Something did not go as planned, but the run goes on.
    Warning {
        /// For people.
        message: String,
    },
    /// The command's result document: a `raul-ttw-result` for `ttw`.
    Result {
        /// The document.
        result: serde_json::Value,
    },
    /// The run ended. Always the last line; the exit code of the process equals `exit_code`.
    Finished {
        /// How it ended.
        status: Status,
        /// The exit code of `raul`.
        exit_code: u8,
        /// The stable error code of the command's result, unless the status is `success`.
        code: Option<String>,
        /// For people; never matched on.
        message: Option<String>,
        /// `--resume` continues the run.
        resumable: bool,
        /// Whether the Instance was changed.
        changed: bool,
    },
}

/// How a driver command ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Done (exit code 0). For a dry run: everything checked, nothing written.
    Success,
    /// Refused before anything was written (exit code 2).
    Refused,
    /// The Component refused the input as one it does not support (exit code 2); nothing was written.
    Unsupported,
    /// The program could not be verified against its checksum (exit code 3); it was not started.
    Unverifiable,
    /// A step failed (exit code 4); the Instance is as it was.
    Failed,
    /// Cancelled (exit code 4); the Instance is as it was, and `--resume` continues.
    Cancelled,
}

/// The Component a driver ran. ttwright and lodwright run in raul's own process, so their `tool` names the raul
/// executable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ToolInfo {
    /// The Component's name, for example `ttwright`.
    pub name: String,
    /// Its version as the program reported it in its result; `null` in the `started` event, before it ran.
    pub version: Option<String>,
    /// The file that ran: for ttwright and lodwright, the raul executable.
    pub path: PathBuf,
    /// The SHA-256 of that file, checked again right before it was started; empty for ttwright and lodwright, which
    /// run in raul's own process and start no file of their own.
    pub sha256: String,
}

/// The JSON Schema of [`EventLine`], as `contracts/raul-events.v1.json` holds it.
///
/// # Panics
///
/// Never: the schema the derive makes is JSON.
#[must_use]
pub fn schema() -> String {
    let mut value: serde_json::Value =
        serde_json::from_str(&crate::schema_text(&schemars::schema_for!(EventLine)))
            .expect("a schema is JSON");
    minutes_left_is_optional(&mut value);
    let mut text = serde_json::to_string_pretty(&value).expect("a schema is JSON");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progress(minutes_left: Option<u64>) -> EventLine {
        EventLine {
            schema_version: SCHEMA_VERSION,
            contract: CONTRACT.to_owned(),
            seq: 3,
            command: "lod".to_owned(),
            event: Event::Progress {
                phase: "terrain".to_owned(),
                done: 1,
                of: 4,
                message: None,
                minutes_left,
            },
        }
    }

    #[test]
    fn a_progress_line_names_the_minutes_left_only_when_they_are_known() {
        let without = serde_json::to_string(&progress(None)).unwrap();
        assert!(!without.contains("minutes_left"), "{without}");
        let with = serde_json::to_string(&progress(Some(12))).unwrap();
        assert!(with.contains("\"minutes_left\":12"), "{with}");
        let back: EventLine = serde_json::from_str(&with).unwrap();
        assert_eq!(back, progress(Some(12)));
        let old: EventLine = serde_json::from_str(&without).unwrap();
        assert_eq!(old, progress(None), "a line from before the field reads");
    }

    #[test]
    fn the_schema_does_not_require_the_minutes_left() {
        let schema: serde_json::Value = serde_json::from_str(&schema()).unwrap();
        let text = schema.to_string();
        assert!(text.contains("minutes_left"));
        let progress = schema["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["properties"]["event"]["const"] == "progress")
            .unwrap();
        let required = progress["required"].as_array().unwrap();
        assert!(required.iter().any(|r| r == "done"));
        assert!(!required.iter().any(|r| r == "minutes_left"));
    }
}
