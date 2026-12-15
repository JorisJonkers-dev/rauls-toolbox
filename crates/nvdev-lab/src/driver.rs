// SPDX-License-Identifier: GPL-3.0-only

//! Driving an engine as a program.
//!
//! The lab never links an engine. It starts the engine program with a verb of
//! `nvplay-contract` and reads its answer.

use std::fmt;
use std::path::PathBuf;

use nvbase_process::CommandLine;
use nvplay_contract::protocol::{ExitCode, Verb};

/// What an engine program answered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EngineReply {
    /// The exit code, or `None` when a signal ended the program.
    pub exit_code: Option<i32>,
    /// What the program wrote to standard output.
    pub stdout: String,
    /// What the program wrote to standard error.
    pub stderr: String,
}

/// The engine program did not run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverError {
    /// The program could not be started.
    NotStarted,
}

impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotStarted => f.write_str("the engine program could not be started"),
        }
    }
}

impl std::error::Error for DriverError {}

/// Something that can run a verb of the engine protocol.
pub trait EngineDriver: Send + Sync {
    /// Runs `verb` with `args` and waits for the answer.
    ///
    /// # Errors
    ///
    /// Returns [`DriverError`] when the engine did not run.
    fn run(&self, verb: Verb, args: &[String]) -> Result<EngineReply, DriverError>;
}

/// Runs an engine binary as a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramDriver {
    program: PathBuf,
}

impl ProgramDriver {
    /// A driver for the engine binary at `program`.
    #[must_use]
    pub fn new(program: PathBuf) -> Self {
        Self { program }
    }

    /// The command line for one verb: the program, the verb, then the arguments, each as one
    /// value.
    #[must_use]
    pub fn command_line(&self, verb: Verb, args: &[String]) -> CommandLine {
        args.iter().fold(
            CommandLine::new(&self.program).arg(verb.as_str()),
            CommandLine::arg,
        )
    }
}

impl EngineDriver for ProgramDriver {
    fn run(&self, verb: Verb, args: &[String]) -> Result<EngineReply, DriverError> {
        let output = self
            .command_line(verb, args)
            .to_command()
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|_| DriverError::NotStarted)?;
        Ok(EngineReply {
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

/// The meaning of an engine's exit code, when the protocol defines one.
#[must_use]
pub fn exit_meaning(code: i32) -> Option<ExitCode> {
    [
        ExitCode::Ok,
        ExitCode::Failed,
        ExitCode::Usage,
        ExitCode::NotOwned,
        ExitCode::StalePlan,
    ]
    .into_iter()
    .find(|known| i32::from(*known as u8) == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_line_keeps_each_argument_apart() {
        let driver = ProgramDriver::new(PathBuf::from("engine"));
        let line = driver.command_line(Verb::Check, &["a b".to_owned(), "; rm".to_owned()]);
        assert_eq!(line.display(), r#""engine" "check" "a b" "; rm""#);
    }

    #[test]
    fn a_program_that_does_not_exist_is_not_started() {
        let dir = tempfile::tempdir().unwrap();
        let driver = ProgramDriver::new(dir.path().join("no-such-engine"));
        assert_eq!(
            driver.run(Verb::Describe, &[]),
            Err(DriverError::NotStarted)
        );
    }

    #[test]
    fn exit_codes_of_the_protocol_have_a_meaning() {
        assert_eq!(exit_meaning(0), Some(ExitCode::Ok));
        assert_eq!(exit_meaning(3), Some(ExitCode::NotOwned));
        assert_eq!(exit_meaning(99), None);
    }
}
