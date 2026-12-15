// SPDX-License-Identifier: GPL-3.0-only

//! The one set of exit codes, and the one place that maps a job's outcome to it.

use nvbase_jobs::{Failure, FailureKind, Outcome};

use crate::job::Done;

/// What a finished job says about what it looked at, besides that it ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing to report.
    Clean,
    /// The job ran and found a problem it was asked to fail on, or found nothing where it should have found something.
    Problem,
    /// The job ran and a check of what it looked at failed.
    Unverified,
}

/// The exit code of a command, from nvmod's set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitCode {
    /// 0: the job ran and found nothing wrong.
    Ok,
    /// 1: the job ran and found a problem it was asked to fail on.
    Problem,
    /// 2: the job refused before it changed anything.
    Refused,
    /// 3: verification failed: what the job read is damaged, or a check of it failed.
    VerificationFailed,
    /// 4: a step failed and was rolled back, the job was cancelled, or the program has a fault.
    Failed,
    /// 5: the command line or the request was wrong.
    Usage,
}

impl ExitCode {
    /// The number the program exits with.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Ok => 0,
            Self::Problem => 1,
            Self::Refused => 2,
            Self::VerificationFailed => 3,
            Self::Failed => 4,
            Self::Usage => 5,
        }
    }

    /// The code of a failure of this kind.
    #[must_use]
    pub const fn of_failure(kind: FailureKind) -> Self {
        match kind {
            FailureKind::Invalid => Self::Usage,
            FailureKind::Refused => Self::Refused,
            FailureKind::Corrupt => Self::VerificationFailed,
            FailureKind::Failed | FailureKind::Internal => Self::Failed,
        }
    }

    /// The code of a finished job. This is the only place that maps an outcome to a code.
    #[must_use]
    pub fn of_outcome(outcome: &Outcome<Done, Failure>) -> Self {
        match outcome {
            Outcome::Completed(done) => match done.verdict {
                Verdict::Clean => Self::Ok,
                Verdict::Problem => Self::Problem,
                Verdict::Unverified => Self::VerificationFailed,
            },
            Outcome::Cancelled => Self::Failed,
            Outcome::Failed(failure) => Self::of_failure(failure.kind),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    fn done(verdict: Verdict) -> Outcome<Done, Failure> {
        Outcome::Completed(Done {
            value: Value::Null,
            text: String::new(),
            verdict,
        })
    }

    #[test]
    fn the_numbers_are_the_set_of_nvmod() {
        let numbers: Vec<u8> = [
            ExitCode::Ok,
            ExitCode::Problem,
            ExitCode::Refused,
            ExitCode::VerificationFailed,
            ExitCode::Failed,
            ExitCode::Usage,
        ]
        .into_iter()
        .map(ExitCode::code)
        .collect();
        assert_eq!(numbers, [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_completed_job_maps_by_its_verdict() {
        assert_eq!(ExitCode::of_outcome(&done(Verdict::Clean)), ExitCode::Ok);
        assert_eq!(
            ExitCode::of_outcome(&done(Verdict::Problem)),
            ExitCode::Problem
        );
        assert_eq!(
            ExitCode::of_outcome(&done(Verdict::Unverified)),
            ExitCode::VerificationFailed
        );
    }

    #[test]
    fn a_cancelled_job_is_a_failed_step() {
        assert_eq!(ExitCode::of_outcome(&Outcome::Cancelled), ExitCode::Failed);
    }

    #[test]
    fn a_failure_maps_by_its_kind() {
        let cases = [
            (FailureKind::Invalid, ExitCode::Usage),
            (FailureKind::Refused, ExitCode::Refused),
            (FailureKind::Corrupt, ExitCode::VerificationFailed),
            (FailureKind::Failed, ExitCode::Failed),
            (FailureKind::Internal, ExitCode::Failed),
        ];
        for (kind, code) in cases {
            assert_eq!(ExitCode::of_failure(kind), code, "{kind:?}");
            assert_eq!(
                ExitCode::of_outcome(&Outcome::Failed(Failure::new(kind, "x"))),
                code,
                "{kind:?}"
            );
        }
    }
}
