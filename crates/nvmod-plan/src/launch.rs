// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-run
//! Starting a program. [`Launcher`] is the seam: the run builds a [`LaunchSpec`] and hands it over, and the program that
//! wires the mod manager starts the process.

use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Exactly what to start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LaunchSpec {
    /// The program.
    pub program: String,
    /// Its arguments, one word each (never a shell line).
    pub args: Vec<String>,
    /// Variables set on top of the caller's environment.
    pub env: BTreeMap<String, String>,
    /// The folder to run in.
    pub working_dir: PathBuf,
    /// A file the program's output and errors are appended to; `None` leaves them on the terminal (attached) or
    /// drops them (detached).
    pub log: Option<PathBuf>,
}

/// A started program.
pub trait Running {
    /// Its process id.
    fn pid(&self) -> u32;
    /// Wait for it to end and return its exit code (128 plus the signal number when a signal ended it).
    ///
    /// # Errors
    /// Waiting failed.
    fn wait(self: Box<Self>) -> Result<i32, String>;
}

/// Starts programs.
pub trait Launcher {
    /// Start `spec`. With `attached` the program shares the caller's terminal; otherwise its input is closed and
    /// its output dropped, and it runs in its own process group so the caller's Ctrl+C does not reach it.
    ///
    /// # Errors
    /// The program could not be started.
    fn start(&self, spec: &LaunchSpec, attached: bool) -> Result<Box<dyn Running>, String>;
}
