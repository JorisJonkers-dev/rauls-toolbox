// SPDX-License-Identifier: GPL-3.0-only

//! Fixed command lines for running other programs, and the one check whether a program runs.
//!
//! A [`CommandLine`] keeps the program and each argument as separate values. Nothing is ever
//! joined into one string and handed to a shell, so an argument cannot become a command. [`CommandLine::run`] runs it to
//! its end, within the [`Limits`] of its caller.
//!
//! The check ([`find_named`], [`find_pid`]) answers [`ProcessCheck`] or [`PidCheck`]: running, not running, or
//! unknown. It takes its list of processes from a [`ProcessSource`]: [`HostProcesses`] on Linux, macOS and Windows,
//! [`ProcFolder`] for a folder a test writes, [`FakeProcesses`] for a test that needs no folder.

#![forbid(unsafe_code)]

mod check;
mod folder;
mod host;
mod run;

pub use check::{
    FakeProcesses, PidCheck, ProcessCheck, ProcessEntry, ProcessSource, Started, find_named,
    find_pid, is_ended_state, name_of_pid, stat_state,
};
pub use folder::ProcFolder;
pub use host::{HostProcesses, source_from_env};
pub use run::{Finished, Limits, RunError};

use std::ffi::OsString;
use std::process::Command;

/// A program and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandLine {
    program: OsString,
    args: Vec<OsString>,
}

impl CommandLine {
    /// A command line that runs `program` with no arguments.
    #[must_use]
    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
        }
    }

    /// Adds one argument. It is passed as one value, whatever characters it holds.
    #[must_use]
    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// The command line as text for a log: each part quoted, so the parts stay distinct.
    #[must_use]
    pub fn display(&self) -> String {
        std::iter::once(&self.program)
            .chain(&self.args)
            .map(|part| format!("{:?}", part.to_string_lossy()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The command, ready to spawn.
    #[must_use]
    pub fn to_command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.args);
        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_argument_with_spaces_and_shell_characters_stays_one_argument() {
        let line = CommandLine::new("tool").arg("a b; rm -rf /").arg("--flag");
        let command = line.to_command();
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["a b; rm -rf /", "--flag"]);
        assert_eq!(line.display(), r#""tool" "a b; rm -rf /" "--flag""#);
    }
}
