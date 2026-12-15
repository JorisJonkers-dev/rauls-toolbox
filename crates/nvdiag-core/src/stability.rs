// SPDX-License-Identifier: GPL-3.0-only

//! Classifying a stability report.

use nvdiag_contract::stability::{Outcome, StabilityReport};

/// How many warnings and errors a passing run may log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The most warnings a passing run may log.
    pub max_warnings: u32,
    /// The most errors a passing run may log.
    pub max_errors: u32,
}

impl Default for Limits {
    /// Any number of warnings, no errors.
    fn default() -> Self {
        Self {
            max_warnings: u32::MAX,
            max_errors: 0,
        }
    }
}

/// Why a run failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// The program crashed.
    Crashed {
        /// The crash text of the report, when it has one.
        summary: Option<String>,
    },
    /// The program hung.
    Hung,
    /// The program logged more errors than allowed.
    TooManyErrors {
        /// The errors the report counts.
        found: u32,
        /// The errors allowed.
        allowed: u32,
    },
    /// The program logged more warnings than allowed.
    TooManyWarnings {
        /// The warnings the report counts.
        found: u32,
        /// The warnings allowed.
        allowed: u32,
    },
}

/// The class of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Classification {
    /// The run is stable.
    Pass,
    /// The run is not stable; every reason is listed, in a fixed order: the outcome first.
    Fail(Vec<Reason>),
}

impl Classification {
    /// Whether the run passed.
    #[must_use]
    pub const fn is_pass(&self) -> bool {
        matches!(self, Self::Pass)
    }
}

/// Classifies a stability report: it passes when the program exited cleanly and logged no more
/// warnings and errors than `limits` allow.
#[must_use]
pub fn classify(report: &StabilityReport, limits: &Limits) -> Classification {
    let mut reasons = Vec::new();
    match report.outcome {
        Outcome::CleanExit => {}
        Outcome::Crash => reasons.push(Reason::Crashed {
            summary: report.crash_summary.clone(),
        }),
        Outcome::Hang => reasons.push(Reason::Hung),
    }
    if report.errors > limits.max_errors {
        reasons.push(Reason::TooManyErrors {
            found: report.errors,
            allowed: limits.max_errors,
        });
    }
    if report.warnings > limits.max_warnings {
        reasons.push(Reason::TooManyWarnings {
            found: report.warnings,
            allowed: limits.max_warnings,
        });
    }
    if reasons.is_empty() {
        Classification::Pass
    } else {
        Classification::Fail(reasons)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(outcome: Outcome, warnings: u32, errors: u32) -> StabilityReport {
        let mut report = StabilityReport::new("r", "s", 1000, outcome);
        report.warnings = warnings;
        report.errors = errors;
        report
    }

    #[test]
    fn a_clean_exit_with_warnings_only_passes_by_default() {
        let class = classify(&report(Outcome::CleanExit, 9, 0), &Limits::default());
        assert!(class.is_pass());
    }

    #[test]
    fn an_error_fails_by_default() {
        let class = classify(&report(Outcome::CleanExit, 0, 1), &Limits::default());
        assert_eq!(
            class,
            Classification::Fail(vec![Reason::TooManyErrors {
                found: 1,
                allowed: 0
            }])
        );
    }

    #[test]
    fn a_crash_fails_and_carries_its_summary() {
        let mut crashed = report(Outcome::Crash, 0, 0);
        crashed.crash_summary = Some("made up".to_owned());
        assert_eq!(
            classify(&crashed, &Limits::default()),
            Classification::Fail(vec![Reason::Crashed {
                summary: Some("made up".to_owned())
            }])
        );
    }

    #[test]
    fn a_hang_fails() {
        assert_eq!(
            classify(&report(Outcome::Hang, 0, 0), &Limits::default()),
            Classification::Fail(vec![Reason::Hung])
        );
    }

    #[test]
    fn every_reason_is_listed_with_the_outcome_first() {
        let limits = Limits {
            max_warnings: 1,
            max_errors: 0,
        };
        let Classification::Fail(reasons) = classify(&report(Outcome::Hang, 2, 3), &limits) else {
            panic!("expected a failure");
        };
        assert_eq!(
            reasons,
            [
                Reason::Hung,
                Reason::TooManyErrors {
                    found: 3,
                    allowed: 0
                },
                Reason::TooManyWarnings {
                    found: 2,
                    allowed: 1
                }
            ]
        );
    }

    #[test]
    fn counts_at_the_limit_pass() {
        let limits = Limits {
            max_warnings: 2,
            max_errors: 1,
        };
        assert!(classify(&report(Outcome::CleanExit, 2, 1), &limits).is_pass());
    }
}
