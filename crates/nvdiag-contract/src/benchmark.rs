// SPDX-License-Identifier: GPL-3.0-only

//! The result of a benchmark run.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::SCHEMA_VERSION;
use crate::document::{ReadError, read};

/// One measured value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Sample {
    /// The name of the metric, such as `frame_time`.
    pub metric: String,
    /// The unit of `value`, such as `ms`.
    pub unit: String,
    /// The measured value.
    pub value: f64,
    /// When the measurement started, as text written by the producer (RFC 3339 is advised).
    pub started: String,
    /// How long the measurement took, in milliseconds.
    pub duration_ms: u64,
}

/// What one benchmark run measured.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BenchmarkReport {
    /// The schema version of this document.
    pub schema_version: u32,
    /// The identifier of the run.
    pub run_id: String,
    /// The identifier of the scenario that was run.
    pub scenario_id: String,
    /// The identifier of the engine that was measured.
    pub engine_id: String,
    /// The version of the engine that was measured.
    pub engine_version: String,
    /// The measured values, in the order they were taken.
    pub samples: Vec<Sample>,
}

impl BenchmarkReport {
    /// A report with this crate's schema version and no samples.
    #[must_use]
    pub fn new(run_id: &str, scenario_id: &str, engine_id: &str, engine_version: &str) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            run_id: run_id.to_owned(),
            scenario_id: scenario_id.to_owned(),
            engine_id: engine_id.to_owned(),
            engine_version: engine_version.to_owned(),
            samples: Vec::new(),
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
    /// When a sample holds a value that JSON cannot carry (not a number, or infinite).
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a report of finite values serialises")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_report_has_the_current_version_and_no_samples() {
        let report = BenchmarkReport::new("r1", "s1", "engine", "1.0.0");
        assert_eq!(report.schema_version, SCHEMA_VERSION);
        assert_eq!(report.samples, Vec::<Sample>::new());
    }

    #[test]
    fn a_report_reads_back_from_its_text() {
        let mut report = BenchmarkReport::new("r1", "s1", "engine", "1.0.0");
        report.samples.push(Sample {
            metric: "frame_time".to_owned(),
            unit: "ms".to_owned(),
            value: 16.5,
            started: "2026-01-01T00:00:00Z".to_owned(),
            duration_ms: 1000,
        });
        assert_eq!(BenchmarkReport::from_json(&report.to_json()), Ok(report));
    }
}
