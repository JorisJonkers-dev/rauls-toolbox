// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-runner
//! The one subprocess runner of the Toolbox (ADR-0007). Every program the Toolbox starts goes through [`Runner`]: an
//! argument vector (never a shell line), a timeout, an output size cap and a scrubbed environment, with the
//! program's SHA-256 re-verified before each run when the caller pins one. This is the only crate allowed to use
//! `std::process::Command`; `clippy.toml` forbids it everywhere else and a test of this crate scans the sources.
//! [`Runner::run_streaming`] is its streaming mode for long jobs: a process group, each output line as it is
//! printed, and a stop that asks first and forces after a grace period.
//! It was copied with its history from nvmod-rs's `nvmod-runner`, which keeps its own copy until its removal.

#![forbid(unsafe_code)]

#[cfg(test)]
use raul_testkit as _;

mod owner;
mod program;
mod runner;
mod sha256;
mod stream;
mod watch;

pub use owner::{OWNER_ENV, become_owner, exit_with_owner};
pub use program::{Started, start_logged, start_program};
pub use runner::{
    Call, EXIT_REFUSED, EXIT_TOOL_FAILED, EXIT_VERIFICATION, NETWORK_ENV, Output, Runner,
    ToolError, first_line, programs_started,
};
pub use sha256::sha256_hex;
pub use stream::{STOP_GRACE, StopHandle, Streamed};
