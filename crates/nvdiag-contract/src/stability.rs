// SPDX-License-Identifier: GPL-3.0-only

//! The result of a stability run.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::SCHEMA_VERSION;
use crate::document::{ReadError, read};

/// How the program under test ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The program ended by itself with a success exit code.
    CleanExit,
    /// The program died.
    Crash,
    /// The program stopped answering and was ended by the run.
    Hang,
}

/// What one stability run saw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StabilityReport {
    /// The schema version of this document.
    pub schema_version: u32,
    /// The identifier of the run.
    pub run_id: String,
    /// The identifier of the scenario that was run.
    pub scenario_id: String,
    /// How long the run lasted, in milliseconds.
    pub duration_ms: u64,
    /// How the program ended.
    pub outcome: Outcome,
    /// How many warnings the program logged.
    pub warnings: u32,
    /// How many errors the program logged.
    pub errors: u32,
    /// A short text about the crash, when there was one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crash_summary: Option<String>,
}

impl StabilityReport {
    /// A clean report of this crate's schema version: no warnings, no errors, no crash text.
    #[must_use]
    pub fn new(run_id: &str, scenario_id: &str, duration_ms: u64, outcome: Outcome) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            run_id: run_id.to_owned(),
            scenario_id: scenario_id.to_owned(),
            duration_ms,
            outcome,
            warnings: 0,
            errors: 0,
            crash_summary: None,
        }
    }

    /// Reads a report from JSON text.
    ///
    /// # Errors
    ///
    /// Returns [`ReadError`] when the version is not accepted or the document is malformed.
    pub fn from_json(json: &str) -> Result<Self, ReadError> {
        read(json)
    }

    /// The report as JSON text.
    ///
    /// # Panics
    ///
    /// Never: the document is made of strings and integers.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a stability report always serialises")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outcome_is_written_in_snake_case() {
        let json = StabilityReport::new("r", "s", 5, Outcome::CleanExit).to_json();
        assert!(json.contains(r#""outcome": "clean_exit""#), "{json}");
    }

    #[test]
    fn an_absent_crash_summary_is_not_written_and_reads_as_none() {
        let report = StabilityReport::new("r", "s", 5, Outcome::Hang);
        let json = report.to_json();
        assert!(!json.contains("crash_summary"));
        assert_eq!(StabilityReport::from_json(&json), Ok(report));
    }
}
