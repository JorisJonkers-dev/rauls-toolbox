// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-runlog
//! The local run log of nvmod (ADR-0012 of nv-linux). Library crates use `tracing` macros and install nothing;
//! a binary calls [`Session::start`], which installs the subscriber: human text on standard error (default
//! `warn`) and `logs/<run_id>.ndjson` in the state directory ([`state_dir`]), redacted at the writer
//! ([`Redactor`]) and rotated to the last [`KEEP_RUNS`] runs or [`KEEP_BYTES`]. Nothing is sent anywhere.
//!
//! The lines are the documents of [`nvdiag_contract::log`]: a header, then records with typed values. [`LogReader`]
//! reads them back, also those of the version before, [`runs`] lists
//! the runs with their files, and [`RunReader`] joins the logs of all programs of a run.
#![forbid(unsafe_code)]

mod filter;
mod layer;
mod queue;
mod reader;
mod recent;
mod redact;
mod repeats;
mod run_reader;
mod secret;
mod segments;
mod session;
mod state;
mod time;
mod writer;

pub use filter::{FilterError, WriteFilter};
pub use nvdiag_contract::log::LOG_SCHEMA_VERSION;
pub use reader::{LogReader, MAX_LINE, ReadItem};
pub use redact::{KEY_MASK, PATH_MASK, Redactor};
pub use run_reader::{RunItem, RunReader};
pub use secret::{REDACTED, Secret};
pub use session::{Config, Session, run_id};
pub use state::{KEEP_BYTES, KEEP_RUNS, ProgramLog, Run, logs_dir, prune, runs, state_dir};

/// The most bytes of a tool's standard error written to the run log per call.
pub const STDERR_CAP: usize = 64 * 1024;

/// The tool's standard error cut to [`STDERR_CAP`] bytes (at a character boundary), for one log event.
#[must_use]
pub fn capped_stderr(stderr: &str) -> &str {
    let mut end = stderr.len().min(STDERR_CAP);
    while !stderr.is_char_boundary(end) {
        end -= 1;
    }
    &stderr[..end]
}
