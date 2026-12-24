// SPDX-License-Identifier: GPL-3.0-only

//! The command line of an engine program.
//!
//! A launcher writes an [`Invocation`] with [`Invocation::args`] and the engine reads it with
//! [`Invocation::parse`], so the two cannot drift apart.
//!
//! | Verb | Arguments |
//! | --- | --- |
//! | `describe` | `[--json]`: the document is JSON with or without it |
//! | `check` | `--plan <file>` |
//! | `play` | `--plan <file> [--stop-file <file>]` |
//! | `scene` | reserved: an engine does not list it in its description until the contract defines it |
//!
//! `describe` writes its document to standard output and nothing else. A launcher gives absolute paths, so that the folder an engine starts in does not matter. A verb
//! that the engine does not list in its description never ends with
//! [`ExitCode::Ok`](crate::protocol::ExitCode::Ok).
//!
//! # The stop file
//!
//! A launcher that wants the game to end creates the file named by `--stop-file`. The engine
//! looks for it, saves what it has to and ends as it does when the player quits, with
//! [`ExitCode::Ok`](crate::protocol::ExitCode::Ok). A file that is there already when the engine
//! starts is the same request, made early. The launcher takes a new name for each start and removes
//! the file; the engine only looks.
//!
//! An engine that takes the argument lists [`STOP_FILE`] in the `capabilities` of its description.
//! For any other engine it is an argument that the verb does not take.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::PathBuf;

use crate::protocol::{UnknownVerb, Verb};

/// The capability of an engine that ends when the stop file appears.
pub const STOP_FILE: &str = "play.stop_file";

/// What a launcher asks an engine program to do, with everything it needs for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Invocation {
    /// Print the [`Description`](crate::describe::Description).
    Describe,
    /// Compare the plan in this file with what is on disk.
    Check {
        /// The file of the launch plan.
        plan: PathBuf,
    },
    /// Start the game from the plan in this file.
    Play {
        /// The file of the launch plan.
        plan: PathBuf,
        /// The file whose appearance ends the game.
        stop_file: Option<PathBuf>,
    },
    /// Run a scripted scene and exit.
    Scene {
        /// The arguments as they were given.
        args: Vec<OsString>,
    },
}

/// A command line that is not one of the protocol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageError {
    /// There is no verb.
    NoVerb,
    /// The first word is not a verb.
    UnknownVerb(UnknownVerb),
    /// The verb does not take this argument.
    Unexpected(String),
    /// The argument was given twice.
    Twice(&'static str),
    /// The argument needs a value and has none.
    NoValue(&'static str),
    /// The verb needs this argument.
    Missing(&'static str),
}

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoVerb => f.write_str("there is no verb"),
            Self::UnknownVerb(error) => error.fmt(f),
            Self::Unexpected(word) => write!(f, "`{word}` is not an argument of this verb"),
            Self::Twice(name) => write!(f, "`{name}` is given twice"),
            Self::NoValue(name) => write!(f, "`{name}` needs a value"),
            Self::Missing(name) => write!(f, "`{name}` is missing"),
        }
    }
}

impl std::error::Error for UsageError {}

const JSON: &str = "--json";
const PLAN: &str = "--plan";
const STOP: &str = "--stop-file";

impl Invocation {
    /// The verb of this invocation.
    #[must_use]
    pub const fn verb(&self) -> Verb {
        match self {
            Self::Describe => Verb::Describe,
            Self::Check { .. } => Verb::Check,
            Self::Play { .. } => Verb::Play,
            Self::Scene { .. } => Verb::Scene,
        }
    }

    /// The arguments for the engine program, each one value: the verb first.
    #[must_use]
    pub fn args(&self) -> Vec<OsString> {
        let mut args = vec![OsString::from(self.verb().as_str())];
        match self {
            Self::Describe => args.push(JSON.into()),
            Self::Check { plan } => args.extend([PLAN.into(), plan.into()]),
            Self::Play { plan, stop_file } => {
                args.extend([PLAN.into(), plan.into()]);
                if let Some(file) = stop_file {
                    args.extend([STOP.into(), file.into()]);
                }
            }
            Self::Scene { args: rest } => args.extend(rest.iter().cloned()),
        }
        args
    }

    /// Reads the arguments of an engine program, without the name of the program.
    ///
    /// # Errors
    ///
    /// Returns [`UsageError`] when they are not a command line of the protocol. The program ends
    /// with [`ExitCode::Usage`](crate::protocol::ExitCode::Usage).
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Self, UsageError> {
        let mut args = args.into_iter();
        let word = args.next().ok_or(UsageError::NoVerb)?;
        let verb = word
            .to_string_lossy()
            .parse()
            .map_err(UsageError::UnknownVerb)?;
        if verb == Verb::Scene {
            return Ok(Self::Scene {
                args: args.collect(),
            });
        }
        let (mut json, mut plan, mut stop_file) = (false, None, None);
        while let Some(arg) = args.next() {
            match (verb, arg.to_str()) {
                (Verb::Describe, Some(JSON)) if json => return Err(UsageError::Twice(JSON)),
                (Verb::Describe, Some(JSON)) => json = true,
                (Verb::Check | Verb::Play, Some(PLAN)) => {
                    set(&mut plan, PLAN, args.next())?;
                }
                (Verb::Play, Some(STOP)) => set(&mut stop_file, STOP, args.next())?,
                _ => return Err(UsageError::Unexpected(shown(&arg))),
            }
        }
        let plan = plan.ok_or(UsageError::Missing(PLAN));
        Ok(match verb {
            Verb::Describe => Self::Describe,
            Verb::Check => Self::Check { plan: plan? },
            _ => Self::Play {
                plan: plan?,
                stop_file,
            },
        })
    }
}

fn set(
    slot: &mut Option<PathBuf>,
    name: &'static str,
    value: Option<OsString>,
) -> Result<(), UsageError> {
    let value = value
        .filter(|value| !value.is_empty())
        .ok_or(UsageError::NoValue(name))?;
    match slot.replace(value.into()) {
        Some(_) => Err(UsageError::Twice(name)),
        None => Ok(()),
    }
}

fn shown(arg: &OsStr) -> String {
    arg.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Invocation, UsageError> {
        Invocation::parse(args.iter().map(OsString::from))
    }

    #[test]
    fn what_a_launcher_writes_is_what_the_engine_reads() {
        let plan = PathBuf::from("/a folder/plan.json");
        for invocation in [
            Invocation::Describe,
            Invocation::Check { plan: plan.clone() },
            Invocation::Play {
                plan: plan.clone(),
                stop_file: None,
            },
            // A path that looks like an argument is still a path.
            Invocation::Play {
                plan,
                stop_file: Some("--plan".into()),
            },
            Invocation::Scene {
                args: vec!["--any".into(), "thing".into()],
            },
        ] {
            assert_eq!(Invocation::parse(invocation.args()), Ok(invocation));
        }
    }

    #[test]
    fn the_words_of_the_protocol_do_not_change() {
        let play = Invocation::Play {
            plan: "p".into(),
            stop_file: Some("s".into()),
        };
        assert_eq!(play.args(), ["play", "--plan", "p", "--stop-file", "s"]);
        assert_eq!(Invocation::Describe.args(), ["describe", "--json"]);
        assert_eq!(parse(&["describe"]), Ok(Invocation::Describe));
    }

    #[test]
    fn a_wrong_command_line_says_what_is_wrong() {
        for (args, want) in [
            (&[][..], "there is no verb"),
            (&["launch"], "`launch` is not a verb of the engine protocol"),
            (&["check"], "`--plan` is missing"),
            (&["play", "--plan"], "`--plan` needs a value"),
            (&["play", "--plan", ""], "`--plan` needs a value"),
            (
                &["check", "--plan", "a", "--plan", "b"],
                "`--plan` is given twice",
            ),
            (
                &["check", "--plan", "a", "--stop-file", "b"],
                "`--stop-file` is not an argument of this verb",
            ),
            (
                &["describe", "--plan", "a"],
                "`--plan` is not an argument of this verb",
            ),
            (&["describe", "--json", "--json"], "`--json` is given twice"),
        ] {
            assert_eq!(parse(args).unwrap_err().to_string(), want, "{args:?}");
        }
    }
}
