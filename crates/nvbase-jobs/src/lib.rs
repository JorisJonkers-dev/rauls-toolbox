// SPDX-License-Identifier: GPL-3.0-only

//! The uniform shape of a long-running job, the flag that stops one, and the budget that bounds one.
//!
//! Every long operation reports [`Progress`] while it runs ([`Event`] to a [`ProgressSink`]), can be stopped
//! through a [`CancelToken`] and ends in an [`Outcome`] whose failure is a [`Failure`], so one caller (a command
//! line, a window, a tool server, a test) can drive any of them the same way. A job that goes on until it is stopped
//! gives its result in [`Part`]s.

#![forbid(unsafe_code)]

pub mod budget;
pub mod cancel;
pub mod event;
pub mod failure;

pub use cancel::CancelToken;
pub use event::{Event, NoProgress, Part, ProgressSink};
pub use failure::{Failure, FailureKind, First, Given};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How far a job is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Progress {
    /// Units of work finished.
    pub done: u64,
    /// Units of work in total. Zero means the total is not known yet.
    pub total: u64,
}

impl Progress {
    /// The share of the work that is finished, in thousandths, or `None` when the total is not
    /// known. Never more than 1000.
    #[must_use]
    pub fn per_mille(self) -> Option<u16> {
        if self.total == 0 {
            return None;
        }
        let share = u128::from(self.done.min(self.total)) * 1000 / u128::from(self.total);
        u16::try_from(share).ok()
    }
}

/// How a job ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T, E> {
    /// The job finished and produced a result.
    Completed(T),
    /// The job was cancelled on request. Nothing it changed is left half done.
    Cancelled,
    /// The job failed.
    Failed(E),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_share_is_bounded_and_unknown_totals_have_none() {
        assert_eq!(Progress { done: 1, total: 4 }.per_mille(), Some(250));
        assert_eq!(Progress { done: 9, total: 4 }.per_mille(), Some(1000));
        assert_eq!(
            Progress {
                done: u64::MAX,
                total: u64::MAX
            }
            .per_mille(),
            Some(1000)
        );
        assert_eq!(Progress { done: 3, total: 0 }.per_mille(), None);
    }
}
