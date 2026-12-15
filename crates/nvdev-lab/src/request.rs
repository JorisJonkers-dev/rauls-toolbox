// SPDX-License-Identifier: GPL-3.0-only

//! The requests the lab answers and the results it gives.
//!
//! Every front end uses these types unchanged: the command line prints them as JSON and the
//! MCP server publishes their schemas. A request added here must be added to
//! [`RequestKind::ALL`], and the front ends' tests then fail until each has its twin.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The longest fixture name, in characters.
pub const MAX_NAME_LEN: usize = 40;
/// The most masters a fixture plugin may list.
pub const MAX_MASTERS: usize = 16;

/// Something the lab can be asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Report the state of the lab.
    Status,
    /// List the stored runs.
    RunsList,
    /// Write a synthetic plugin file into the lab store.
    FixtureGenerate(FixtureGenerate),
    /// Ask the configured engine program to describe itself.
    EngineCheck,
}

impl Request {
    /// The kind of this request.
    #[must_use]
    pub const fn kind(&self) -> RequestKind {
        match self {
            Self::Status => RequestKind::Status,
            Self::RunsList => RequestKind::RunsList,
            Self::FixtureGenerate(_) => RequestKind::FixtureGenerate,
            Self::EngineCheck => RequestKind::EngineCheck,
        }
    }
}

/// The kinds of request, without their parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKind {
    /// [`Request::Status`].
    Status,
    /// [`Request::RunsList`].
    RunsList,
    /// [`Request::FixtureGenerate`].
    FixtureGenerate,
    /// [`Request::EngineCheck`].
    EngineCheck,
}

impl RequestKind {
    /// Every kind of request. Each front end offers exactly these.
    pub const ALL: [Self; 4] = [
        Self::Status,
        Self::RunsList,
        Self::FixtureGenerate,
        Self::EngineCheck,
    ];

    /// The name of the request, as a tool name and as the kind of a stored run.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::RunsList => "runs_list",
            Self::FixtureGenerate => "fixture_generate",
            Self::EngineCheck => "engine_check",
        }
    }

    /// One sentence that says what the request does.
    #[must_use]
    pub const fn about(self) -> &'static str {
        match self {
            Self::Status => "Report the state of the lab: store, run count, engine, game data.",
            Self::RunsList => "List the runs in the lab store, oldest first.",
            Self::FixtureGenerate => {
                "Write a synthetic plugin file with made-up content into the lab store."
            }
            Self::EngineCheck => {
                "Ask the configured engine program to describe itself and compare its verbs."
            }
        }
    }
}

/// The parameters of [`Request::FixtureGenerate`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FixtureGenerate {
    /// The name of the fixture: lower-case letters, digits, `-` and `_`, at most 40
    /// characters. It is an id, not a path.
    pub name: String,
    /// Made-up master file names, in order. Each ends in `.esm` or `.esp`.
    #[serde(default)]
    pub masters: Vec<String>,
    /// Whether the plugin carries the flag that marks a master file.
    #[serde(default)]
    pub master_flag: bool,
    /// The record count the header claims.
    #[serde(default)]
    pub record_count: u32,
}

/// Why the parameters of a request were refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidRequest {
    /// The fixture name is empty, too long, or has a character outside the allowed set.
    FixtureName,
    /// A master name is not a plain file name ending in `.esm` or `.esp`.
    MasterName,
    /// There are more masters than [`MAX_MASTERS`].
    TooManyMasters,
}

impl std::fmt::Display for InvalidRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::FixtureName => {
                "the fixture name must be 1 to 40 of: lower-case letters, digits, `-`, `_`"
            }
            Self::MasterName => {
                "a master name must be a plain file name that ends in `.esm` or `.esp`"
            }
            Self::TooManyMasters => "a fixture lists at most 16 masters",
        })
    }
}

impl std::error::Error for InvalidRequest {}

impl FixtureGenerate {
    /// Checks the parameters.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidRequest`] with the first rule that is broken. The message never
    /// repeats the refused value.
    pub fn validate(&self) -> Result<(), InvalidRequest> {
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_';
        if self.name.is_empty() || self.name.len() > MAX_NAME_LEN || !self.name.chars().all(plain) {
            return Err(InvalidRequest::FixtureName);
        }
        if self.masters.len() > MAX_MASTERS {
            return Err(InvalidRequest::TooManyMasters);
        }
        let master_ok = |name: &String| {
            let plain = name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ' '));
            let (stem, extension) = name.rsplit_once('.').unwrap_or(("", ""));
            let plugin = ["esm", "esp"]
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known));
            plain && plugin && !stem.is_empty() && name.len() <= 64
        };
        if !self.masters.iter().all(master_ok) {
            return Err(InvalidRequest::MasterName);
        }
        Ok(())
    }
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// The run has not ended. A run that stays in this state was interrupted.
    Running,
    /// The run did what was asked and found nothing wrong.
    Pass,
    /// The run found something wrong.
    Fail,
    /// The run could not be done, because something it needs is not configured.
    Unavailable,
}

/// The result of [`Request::Status`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StatusResult {
    /// The version of the lab.
    pub lab_version: String,
    /// The schema version of the engine protocol the lab speaks.
    pub engine_protocol: u32,
    /// The requests this lab answers.
    pub requests: Vec<String>,
    /// How many runs the store holds.
    pub runs: u64,
    /// Whether an engine program is configured.
    pub engine_configured: bool,
    /// Whether a game data folder is configured. The folder itself is never reported.
    pub game_data_configured: bool,
}

/// One stored run, in brief.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RunSummary {
    /// The id of the run.
    pub run_id: String,
    /// The name of the request that made the run.
    pub kind: String,
    /// When the run started, in seconds since the Unix epoch.
    pub started_at: u64,
    /// How the run ended.
    pub verdict: Verdict,
}

/// The result of [`Request::RunsList`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RunsListResult {
    /// The runs, oldest first.
    pub runs: Vec<RunSummary>,
}

/// The result of [`Request::FixtureGenerate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FixtureResult {
    /// The run that wrote the fixture.
    pub run_id: String,
    /// The handle of the fixture in the lab store. Later requests name the fixture by it.
    pub handle: String,
    /// The size of the file, in bytes.
    pub bytes: u64,
    /// Whether the file reads back as a master file.
    pub is_master: bool,
    /// The record count the file's header claims.
    pub record_count: u32,
    /// The masters the file lists, as read back.
    pub masters: Vec<String>,
    /// How the run ended.
    pub verdict: Verdict,
}

/// The result of [`Request::EngineCheck`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EngineCheckResult {
    /// The run that did the check.
    pub run_id: String,
    /// The verbs of the protocol the engine listed.
    pub verbs: Vec<String>,
    /// The verbs of the protocol the engine did not list.
    pub missing_verbs: Vec<String>,
    /// Lines of the engine's answer that are not verbs of the protocol. Only their count is
    /// kept.
    pub unknown_lines: u64,
    /// The exit code of the engine program, when it ran to its end.
    pub exit_code: Option<i32>,
    /// How the run ended. `unavailable` means no engine is configured or it did not start.
    pub verdict: Verdict,
}

/// The result of any request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Reply {
    /// For [`Request::Status`].
    Status(StatusResult),
    /// For [`Request::RunsList`].
    RunsList(RunsListResult),
    /// For [`Request::FixtureGenerate`].
    Fixture(FixtureResult),
    /// For [`Request::EngineCheck`].
    EngineCheck(EngineCheckResult),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str, masters: &[&str]) -> FixtureGenerate {
        FixtureGenerate {
            name: name.to_owned(),
            masters: masters.iter().map(|m| (*m).to_owned()).collect(),
            ..FixtureGenerate::default()
        }
    }

    #[test]
    fn request_names_are_distinct() {
        let mut names: Vec<_> = RequestKind::ALL.iter().map(|kind| kind.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), RequestKind::ALL.len());
    }

    #[test]
    fn a_fixture_name_is_an_id_not_a_path() {
        assert_eq!(fixture("made-up_1", &[]).validate(), Ok(()));
        for name in ["", "../x", "a/b", "A", "a.esp", "a b", &"x".repeat(41)] {
            assert_eq!(
                fixture(name, &[]).validate(),
                Err(InvalidRequest::FixtureName),
                "{name}"
            );
        }
    }

    #[test]
    fn master_names_are_plain_plugin_file_names() {
        assert_eq!(
            fixture("a", &["Made Up.esm", "other.ESP"]).validate(),
            Ok(())
        );
        for master in ["x.txt", "../a.esm", "a/b.esm", ".esm", "bad\u{0}.esm"] {
            assert_eq!(
                fixture("a", &[master]).validate(),
                Err(InvalidRequest::MasterName),
                "{master}"
            );
        }
        let many = vec!["a.esm"; MAX_MASTERS + 1];
        assert_eq!(
            fixture("a", &many).validate(),
            Err(InvalidRequest::TooManyMasters)
        );
    }

    #[test]
    fn unknown_parameters_are_refused() {
        assert!(serde_json::from_str::<FixtureGenerate>(r#"{"name":"a","path":"/x"}"#).is_err());
    }
}
