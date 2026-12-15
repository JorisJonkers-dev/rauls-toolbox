// SPDX-License-Identifier: GPL-3.0-only

//! Why a job failed, in one set of kinds, so every face maps a failure the same way.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Outcome;

/// The kind of a failure. A caller decides what to do (an exit code, a message class) from the
/// kind and never from the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FailureKind {
    /// The request itself is wrong: a missing or unknown parameter, a value of the wrong type.
    Invalid,
    /// The job refused before it changed anything: a precondition does not hold.
    Refused,
    /// What the job read is damaged or fails its checks.
    Corrupt,
    /// A step failed. What the job had changed is rolled back.
    Failed,
    /// A fault in the program: a panic, or a state that cannot occur.
    Internal,
}

impl FailureKind {
    /// The word for this kind in a message and in JSON.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::Refused => "refused",
            Self::Corrupt => "corrupt",
            Self::Failed => "failed",
            Self::Internal => "internal",
        }
    }
}

/// A failed job: its kind and one line a person can read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Failure {
    /// What kind of failure.
    pub kind: FailureKind,
    /// One line that says what happened. No path of the machine and no text of a game file.
    pub summary: String,
}

impl Failure {
    /// A failure of `kind` with `summary`.
    #[must_use]
    pub fn new(kind: FailureKind, summary: impl Into<String>) -> Self {
        Self {
            kind,
            summary: summary.into(),
        }
    }

    /// A wrong request.
    #[must_use]
    pub fn invalid(summary: impl Into<String>) -> Self {
        Self::new(FailureKind::Invalid, summary)
    }

    /// A refusal before any change.
    #[must_use]
    pub fn refused(summary: impl Into<String>) -> Self {
        Self::new(FailureKind::Refused, summary)
    }

    /// Damaged input.
    #[must_use]
    pub fn corrupt(summary: impl Into<String>) -> Self {
        Self::new(FailureKind::Corrupt, summary)
    }

    /// A step that failed.
    #[must_use]
    pub fn failed(summary: impl Into<String>) -> Self {
        Self::new(FailureKind::Failed, summary)
    }

    /// A fault in the program.
    #[must_use]
    pub fn internal(summary: impl Into<String>) -> Self {
        Self::new(FailureKind::Internal, summary)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind.word(), self.summary)
    }
}

impl std::error::Error for Failure {}

impl<T, E> Outcome<T, E> {
    /// The same outcome with the result changed by `f`.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Outcome<U, E> {
        match self {
            Self::Completed(value) => Outcome::Completed(f(value)),
            Self::Cancelled => Outcome::Cancelled,
            Self::Failed(error) => Outcome::Failed(error),
        }
    }

    /// The same outcome with the error changed by `f`.
    pub fn map_failed<F>(self, f: impl FnOnce(E) -> F) -> Outcome<T, F> {
        match self {
            Self::Completed(value) => Outcome::Completed(value),
            Self::Cancelled => Outcome::Cancelled,
            Self::Failed(error) => Outcome::Failed(f(error)),
        }
    }
}

impl<T> Outcome<T, Failure> {
    /// The outcome of a function that returns a result: `Ok` completes, an error of any type that
    /// converts to a [`Failure`] fails.
    pub fn from_result<E: Into<Failure>>(result: Result<T, E>) -> Self {
        match result {
            Ok(value) => Self::Completed(value),
            Err(error) => Self::Failed(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_constructor_sets_its_kind_and_the_text_says_it() {
        let cases = [
            (Failure::invalid("a"), FailureKind::Invalid, "invalid: a"),
            (Failure::refused("a"), FailureKind::Refused, "refused: a"),
            (Failure::corrupt("a"), FailureKind::Corrupt, "corrupt: a"),
            (Failure::failed("a"), FailureKind::Failed, "failed: a"),
            (Failure::internal("a"), FailureKind::Internal, "internal: a"),
        ];
        for (failure, kind, text) in cases {
            assert_eq!(failure.kind, kind);
            assert_eq!(failure.summary, "a");
            assert_eq!(failure.to_string(), text);
        }
    }

    #[test]
    fn a_failure_round_trips_through_json_with_the_kind_in_snake_case() {
        let failure = Failure::refused("no folder");
        let text = serde_json::to_string(&failure).unwrap();
        assert_eq!(text, r#"{"kind":"refused","summary":"no folder"}"#);
        assert_eq!(serde_json::from_str::<Failure>(&text).unwrap(), failure);
    }

    #[test]
    fn map_changes_only_a_completed_result() {
        let done: Outcome<u32, &str> = Outcome::Completed(2);
        assert_eq!(done.map(|n| n + 1), Outcome::Completed(3));
        let stopped: Outcome<u32, &str> = Outcome::Cancelled;
        assert_eq!(stopped.map(|n| n + 1), Outcome::Cancelled);
        let failed: Outcome<u32, &str> = Outcome::Failed("x");
        assert_eq!(failed.map(|n| n + 1), Outcome::Failed("x"));
    }

    #[test]
    fn map_failed_changes_only_an_error() {
        let failed: Outcome<u32, &str> = Outcome::Failed("x");
        assert_eq!(failed.map_failed(str::len), Outcome::Failed(1));
        let done: Outcome<u32, &str> = Outcome::Completed(2);
        assert_eq!(done.map_failed(str::len), Outcome::Completed(2));
        let stopped: Outcome<u32, &str> = Outcome::Cancelled;
        assert_eq!(stopped.map_failed(str::len), Outcome::Cancelled);
    }

    #[test]
    fn a_result_becomes_an_outcome_with_the_error_as_a_failure() {
        struct Gone;
        impl From<Gone> for Failure {
            fn from(_: Gone) -> Self {
                Failure::refused("gone")
            }
        }
        assert_eq!(
            Outcome::from_result(Ok::<_, Gone>(1)),
            Outcome::Completed(1)
        );
        assert_eq!(
            Outcome::<u8, Failure>::from_result(Err(Gone)),
            Outcome::Failed(Failure::refused("gone"))
        );
    }
}
