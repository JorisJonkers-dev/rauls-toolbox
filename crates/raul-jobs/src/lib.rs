// SPDX-License-Identifier: GPL-3.0-only

//! The entries of the job registry, and the runner the window calls.
//!
//! [`registry`] returns every job of this build, sorted and without global state. Adding a job means writing its
//! request and outcome types in the crate that does the work, one entry here with its spec, and a line in
//! [`registry`]; the command line, the tool server and the window show it with no further code.

#![forbid(unsafe_code)]

mod doctor;
mod env;
mod game;
mod logs;
mod runner;
mod settings;

use std::sync::Arc;

use nvbase_time::SystemClock;
use raul_job::{Job, Registry, RegistryError, SpecError};

pub use doctor::{DoctorRequest, FailOn, VerifyRequestIn, check_request, verify_request};
pub use env::{Env, KnownInstance};
pub use nvplay_install::{Places, Platform};
pub use runner::{RunEvent, RunHandle, RunResult, Runner, StartError, run_event_schema};
pub use settings::{
    FILE_NAME, FOLDER_ENV, INSTANCE_NAME, Settings, config_folder, env_from, load_env, parse,
};

/// Why the registry cannot be built. A test of this crate shows that it can.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    /// A spec is malformed.
    Spec(SpecError),
    /// The jobs do not fit together.
    Registry(RegistryError),
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Spec(error) => write!(f, "a job spec is malformed: {error}"),
            Self::Registry(error) => write!(f, "the registry is wrong: {error}"),
        }
    }
}

impl std::error::Error for BuildError {}

/// The summaries of the groups of commands, as `(path, summary)`.
fn groups() -> Vec<(Vec<String>, String)> {
    vec![(
        vec!["game".to_owned()],
        "Find and check the game's files.".to_owned(),
    )]
}

/// Every job of the player's build, sorted by command path.
///
/// # Errors
///
/// Fails when an entry's spec is malformed or two entries clash.
pub fn registry(env: &Env) -> Result<Registry, BuildError> {
    let jobs: Vec<Arc<dyn Job>> = vec![
        doctor::doctor(env.clone()).map_err(BuildError::Spec)?,
        game::find(env.known_game_folders.clone(), env.places.clone()).map_err(BuildError::Spec)?,
        logs::logs(env.logs.clone(), SystemClock).map_err(BuildError::Spec)?,
        doctor::verify(env.clone()).map_err(BuildError::Spec)?,
    ];
    Registry::new(jobs, groups()).map_err(BuildError::Registry)
}

#[cfg(test)]
mod tests {
    use raul_job::{Face, ToolSet};

    use super::*;

    #[test]
    fn the_registry_builds_and_lists_its_jobs_by_name() {
        let registry = registry(&Env::default()).unwrap();
        let names: Vec<&str> = registry.specs().map(|spec| spec.name.as_str()).collect();
        assert_eq!(names, ["doctor", "game_find", "logs", "verify"]);
        assert_eq!(registry.groups(), groups().as_slice());
        assert_eq!(registry.visible(Face::Mcp, ToolSet::Player).count(), 3);
        assert_eq!(registry.visible(Face::Mcp, ToolSet::Lab).count(), 0);
    }

    #[test]
    fn every_job_is_documented_and_has_a_page() {
        for spec in registry(&Env::default()).unwrap().specs() {
            assert!(
                !spec.summary.is_empty() && !spec.help.is_empty(),
                "{}",
                spec.name
            );
            assert!(!spec.page.is_empty(), "{}", spec.name);
            assert!(
                spec.params.iter().all(|param| !param.help.is_empty()),
                "{}",
                spec.name
            );
        }
    }

    #[test]
    fn the_same_entry_twice_is_refused_by_name_and_path() {
        let twice = vec![
            game::find(vec![], None).unwrap(),
            game::find(vec![], None).unwrap(),
        ];
        let error = Registry::new(twice, groups()).unwrap_err();
        assert_eq!(error, RegistryError::DuplicatePath("game find".to_owned()));
    }

    #[test]
    fn a_job_that_changes_nothing_is_what_the_player_set_lists() {
        for spec in registry(&Env::default()).unwrap().specs() {
            if spec.tool_set == ToolSet::Player && spec.faces.contains(Face::Mcp) {
                assert!(
                    !spec.changes,
                    "{} changes something and is a player tool",
                    spec.name
                );
            }
        }
    }

    #[test]
    fn the_build_error_says_what_failed() {
        let spec = BuildError::Spec(SpecError("x".to_owned()));
        assert_eq!(spec.to_string(), "a job spec is malformed: x");
        let clash = BuildError::Registry(RegistryError::DuplicateName("n".to_owned()));
        assert_eq!(
            clash.to_string(),
            "the registry is wrong: two jobs are named `n`"
        );
    }
}
