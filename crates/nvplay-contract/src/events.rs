// SPDX-License-Identifier: GPL-3.0-only

//! The progress stream of an engine program.
//!
//! While a verb runs, the engine writes events to standard output: one JSON object per line,
//! no line breaks inside an object. The first event is [`Event::Started`] and carries the
//! schema version. The last is [`Event::Finished`]. A launcher skips blank lines.

use std::fmt;

use nvbase_schema::Unsupported;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::protocol::{SCHEMA_VERSION, Verb, check_schema_version};

/// How much a log line matters.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Detail for a developer.
    Debug,
    /// Something a player may want to know.
    Info,
    /// Something is wrong, and the engine goes on.
    Warning,
    /// Something is wrong, and the verb will fail.
    Error,
}

/// One line of the progress stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// The verb started. Always the first event.
    Started {
        /// The schema version of every event that follows.
        schema_version: u32,
        /// The verb that runs.
        verb: Verb,
    },
    /// Work moved on.
    Progress {
        /// A short stable name of the phase, such as `load_plugins`.
        phase: String,
        /// How many units of the phase are done.
        done: u64,
        /// How many units the phase has, when the engine knows.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total: Option<u64>,
    },
    /// A message for the log.
    Log {
        /// How much it matters.
        level: Level,
        /// The message. It never holds text taken from game files.
        message: String,
    },
    /// The verb ended. Always the last event.
    Finished {
        /// The exit code the process ends with (`protocol::ExitCode`).
        exit_code: u8,
    },
}

impl Event {
    /// The first event of a stream written by this crate's version of the protocol.
    #[must_use]
    pub const fn started(verb: Verb) -> Self {
        Self::Started {
            schema_version: SCHEMA_VERSION,
            verb,
        }
    }

    /// The event as one line, without the line break.
    ///
    /// # Panics
    ///
    /// Never: every event is made of strings and integers, which always serialise.
    #[must_use]
    pub fn to_line(&self) -> String {
        serde_json::to_string(self).expect("an event is strings and integers")
    }
}

/// Why a line of the stream was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    /// The line is not an event this crate knows.
    Malformed(String),
    /// The stream announces a schema version this crate does not read.
    Version(Unsupported),
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(detail) => write!(f, "not an event: {detail}"),
            Self::Version(unsupported) => unsupported.fmt(f),
        }
    }
}

impl std::error::Error for LineError {}

/// Reads one line of the stream. A blank line is `Ok(None)`.
///
/// # Errors
///
/// Returns [`LineError`] when the line is not an event, or when it is a `started` event with
/// a schema version this crate does not read.
pub fn parse_line(line: &str) -> Result<Option<Event>, LineError> {
    let line = line.trim();
    if line.is_empty() {
        return Ok(None);
    }
    let event: Event =
        serde_json::from_str(line).map_err(|error| LineError::Malformed(error.to_string()))?;
    if let Event::Started { schema_version, .. } = &event {
        check_schema_version(*schema_version).map_err(LineError::Version)?;
    }
    Ok(Some(event))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_is_one_line_with_a_tag() {
        let line = Event::started(Verb::Play).to_line();
        assert_eq!(
            line,
            format!(r#"{{"event":"started","schema_version":{SCHEMA_VERSION},"verb":"play"}}"#)
        );
        let line = Event::Progress {
            phase: "load_plugins".to_owned(),
            done: 2,
            total: None,
        }
        .to_line();
        assert_eq!(
            line,
            r#"{"event":"progress","phase":"load_plugins","done":2}"#
        );
        assert!(!line.contains('\n'));
    }

    #[test]
    fn a_message_with_a_line_break_still_fits_one_line() {
        let event = Event::Log {
            level: Level::Warning,
            message: "first\nsecond".to_owned(),
        };
        let line = event.to_line();
        assert_eq!(line.lines().count(), 1);
        assert_eq!(parse_line(&line), Ok(Some(event)));
    }

    #[test]
    fn blank_lines_are_skipped_and_other_text_is_refused() {
        assert_eq!(parse_line("   "), Ok(None));
        assert!(matches!(
            parse_line("loading..."),
            Err(LineError::Malformed(_))
        ));
        assert!(matches!(
            parse_line(r#"{"event":"exploded"}"#),
            Err(LineError::Malformed(_))
        ));
    }

    #[test]
    fn a_stream_of_a_newer_version_is_refused_at_its_first_event() {
        let newer = SCHEMA_VERSION + 1;
        let line = format!(r#"{{"event":"started","schema_version":{newer},"verb":"check"}}"#);
        assert_eq!(
            parse_line(&line),
            Err(LineError::Version(Unsupported {
                found: newer,
                supported: SCHEMA_VERSION
            }))
        );
    }
}
