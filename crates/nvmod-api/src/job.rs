// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! The shape every job of this API has: `run(request, &mut dyn Progress, &CancelToken) -> Result<Outcome<T>,
//! JobError>`.

use nvbase_jobs::ProgressSink;
pub use nvbase_jobs::{CancelToken, NoProgress};
use nvbase_paths::tilde;
use serde::Serialize;
use std::fmt;

/// One progress event of a job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Event {
    /// The job's step, stable for programs: for example `read-plugins` or `write-lists`.
    pub step: &'static str,
    /// A stable label key a caller words in its own voice (`loadorder.sort.reading-plugins`).
    pub label: &'static str,
    /// Items done in this step, when the step counts.
    pub done: Option<u64>,
    /// Items in this step, when known.
    pub total: Option<u64>,
}

impl Event {
    /// An event of `step` without counts.
    #[must_use]
    pub const fn step(step: &'static str, label: &'static str) -> Self {
        Self {
            step,
            label,
            done: None,
            total: None,
        }
    }
}

/// Where a job's progress goes. A closure `FnMut(&Event)` is one.
pub trait Progress: ProgressSink<Event> {}

impl<T: ProgressSink<Event> + ?Sized> Progress for T {}

/// The same request as loot-rs's token, for a sort that must stop with the job.
#[must_use]
pub fn loot_token(token: &CancelToken) -> loot_api::api::CancelToken {
    loot_api::api::CancelToken::from(token.flag())
}

/// How a job ended when it did not fail. A cancelled job is a result, not an error: it stopped at a safe point
/// and wrote nothing after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T> {
    /// The job finished.
    Done(T),
    /// The job stopped because it was asked to.
    Cancelled,
}

impl<T> Outcome<T> {
    /// The result, `None` when the job was cancelled.
    pub fn done(self) -> Option<T> {
        match self {
            Self::Done(value) => Some(value),
            Self::Cancelled => None,
        }
    }
}

/// The class of a [`JobError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum ErrorKind {
    /// Refused before anything was written.
    Refused,
    /// A check of the data failed (a backup that does not match its manifest); nothing was changed.
    Corrupt,
    /// A step failed and what it started was put back.
    Failed,
    /// A check inside nvmod failed (a panic in the job): a bug, never a property of the input.
    Internal,
}

impl ErrorKind {
    /// A stable code: `refused`, `corrupt`, `failed` or `internal`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Refused => "refused",
            Self::Corrupt => "corrupt",
            Self::Failed => "failed",
            Self::Internal => "internal",
        }
    }
}

/// Why a job gave no result. It never holds a command line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobError {
    /// The class.
    pub kind: ErrorKind,
    /// The job, as `<area>.<action>`, for example `mods.list`, `run.plan`, `doctor.check` or `conflicts.report`.
    pub job: &'static str,
    /// What went wrong, in plain words.
    pub summary: String,
}

impl JobError {
    /// An error of `kind` in `job`.
    pub fn new(kind: ErrorKind, job: &'static str, summary: impl Into<String>) -> Self {
        Self {
            kind,
            job,
            summary: summary.into(),
        }
    }

    /// The error as one block of plain text to copy into a bug report: `nvmod <version>`, the job, the code and
    /// the summary, one per line, with the home directory written as `~`.
    #[must_use]
    pub fn copy_text(&self) -> String {
        let summary = match std::env::var("HOME") {
            Ok(home) => {
                let home = home.trim_end_matches('/');
                if home.len() > 1 {
                    tilde(&self.summary, home)
                } else {
                    self.summary.clone()
                }
            }
            Err(_) => self.summary.clone(),
        };
        format!(
            "nvmod {}\njob: {}\nerror: {}\n{summary}",
            crate::API_VERSION,
            self.job,
            self.kind.code()
        )
    }
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.summary)
    }
}

impl std::error::Error for JobError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clone_of_a_cancel_token_shares_the_request_with_loot_rs() {
        let token = CancelToken::new();
        let loot = loot_token(&token);
        token.clone().cancel();
        assert!(token.is_cancelled());
        assert!(loot.is_cancelled());
    }

    #[test]
    fn copy_text_names_the_version_the_job_and_the_code() {
        let error = JobError::new(ErrorKind::Refused, "mods.list", "no profile");
        let text = error.copy_text();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines,
            [
                format!("nvmod {}", crate::API_VERSION).as_str(),
                "job: mods.list",
                "error: refused",
                "no profile"
            ]
        );
    }
}
