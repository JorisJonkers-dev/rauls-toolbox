// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of diagnostics.
//!
//! [`logs()`] shows, filters and counts the run logs. The caller gives the folder of the logs and the present time, so
//! a test needs neither the machine's folders nor its clock.

#![forbid(unsafe_code)]

mod logs;
mod text;

use std::path::PathBuf;

pub use logs::{DEFAULT_LIMIT, LogCount, LogsOutcome, LogsRequest, MAX_LIMIT, Unreadable, logs};
pub use nvdiag_core::query::{KEYS, Moment};
pub use text::text;

/// The folder where the programs of this machine write their run logs.
#[must_use]
pub fn default_folder() -> PathBuf {
    nvdiag_log::logs_dir(&nvdiag_log::state_dir())
}
