// SPDX-License-Identifier: GPL-3.0-only

//! Verbs and exit codes of an engine program.

use std::fmt;
use std::str::FromStr;

pub use nvbase_schema::{Compatibility, Unsupported};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The schema version of the protocol this crate defines.
pub const SCHEMA_VERSION: u32 = 2;

/// What a launcher can ask an engine program to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Verb {
    /// Print the engine's capabilities and its settings schema.
    Describe,
    /// Compare a launch plan with what is on disk, without starting the game.
    Check,
    /// Start the game from a launch plan.
    Play,
    /// Run a scripted scene and exit.
    Scene,
}

impl Verb {
    /// Every verb, in the order `describe` lists them.
    pub const ALL: [Self; 4] = [Self::Describe, Self::Check, Self::Play, Self::Scene];

    /// The verb as written on a command line.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Describe => "describe",
            Self::Check => "check",
            Self::Play => "play",
            Self::Scene => "scene",
        }
    }
}

impl fmt::Display for Verb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A word that is not a verb of the protocol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownVerb(pub String);

impl fmt::Display for UnknownVerb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is not a verb of the engine protocol", self.0)
    }
}

impl std::error::Error for UnknownVerb {}

impl FromStr for Verb {
    type Err = UnknownVerb;

    fn from_str(word: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|verb| verb.as_str() == word)
            .ok_or_else(|| UnknownVerb(word.to_owned()))
    }
}

/// How an engine program ends, as its process exit code.
///
/// When more than one thing is wrong, the first of these counts: [`Self::Usage`], [`Self::StalePlan`],
/// [`Self::NotOwned`]. A launcher can then make a new plan before it asks the player anything. A code
/// that is not here means that the engine crashed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitCode {
    /// The verb did what was asked.
    Ok = 0,
    /// The engine failed while doing it.
    Failed = 1,
    /// The command line or a document was not understood.
    Usage = 2,
    /// There is no valid ownership record for the data folder.
    NotOwned = 3,
    /// The launch plan no longer matches what is on disk.
    StalePlan = 4,
}

impl ExitCode {
    /// Every exit code of the protocol.
    pub const ALL: [Self; 5] = [
        Self::Ok,
        Self::Failed,
        Self::Usage,
        Self::NotOwned,
        Self::StalePlan,
    ];

    /// The code as the number a process exits with.
    #[must_use]
    pub const fn code(self) -> u8 {
        self as u8
    }

    /// The exit code with this number, when the protocol defines one.
    #[must_use]
    pub fn from_code(code: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|exit| exit.code() == code)
    }
}

/// Decides whether this crate reads a document of schema version `found`.
///
/// # Errors
///
/// Returns [`Unsupported`] when the version is newer than [`SCHEMA_VERSION`] or more than one
/// version older.
pub fn check_schema_version(found: u32) -> Result<Compatibility, Unsupported> {
    nvbase_schema::check(found, SCHEMA_VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_verb_round_trips_through_its_text() {
        for verb in Verb::ALL {
            assert_eq!(verb.to_string().parse::<Verb>(), Ok(verb));
        }
        assert_eq!(
            "launch".parse::<Verb>(),
            Err(UnknownVerb("launch".to_owned()))
        );
    }

    #[test]
    fn a_verb_is_written_in_json_as_on_the_command_line() {
        for verb in Verb::ALL {
            assert_eq!(serde_json::to_string(&verb).unwrap(), format!("\"{verb}\""));
        }
    }

    #[test]
    fn every_exit_code_round_trips_through_its_number() {
        for exit in ExitCode::ALL {
            assert_eq!(ExitCode::from_code(exit.code()), Some(exit));
        }
        assert_eq!(ExitCode::from_code(200), None);
    }

    #[test]
    fn a_newer_document_is_refused() {
        assert_eq!(
            check_schema_version(SCHEMA_VERSION),
            Ok(Compatibility::Current)
        );
        assert!(check_schema_version(SCHEMA_VERSION + 1).is_err());
    }
}
