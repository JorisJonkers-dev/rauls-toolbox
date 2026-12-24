// SPDX-License-Identifier: GPL-3.0-only

//! The entries of the job registry, and the runner the window calls.
//!
//! [`registry`] returns every job of this build, sorted and without global state. Every family of commands has a file
//! with a function `family` that returns its jobs and its groups, and one line in [`registry`]. Adding a job means
//! writing its request and outcome types in the crate that does the work, and one entry with its spec in the file of
//! its family; the command line, the tool server and the window show it with no further code.
//!
//! A job that changes an Instance is made with [`on_instance()`], which takes the lock and refuses a plan that is out
//! of date. What a job needs of the machine is in [`Env`].

#![forbid(unsafe_code)]

mod account;
mod backup;
mod config_file;
mod doctor;
mod engine;
mod env;
mod family;
mod game;
mod inspect;
mod instance;
mod lod;
mod logs;
mod modlist;
mod mods;
mod on_instance;
mod packages;
mod picks;
mod play;
mod plugins;
mod profile;
mod report;
mod runner;
mod saves;
mod seams;
mod settings;
mod setup;
mod sort;
mod tools;
mod ttw;
mod verify;

use raul_job::{Registry, RegistryError, SpecError};

use crate::family::Family;

pub use config_file::{
    FILE_NAME, FOLDER_ENV, INSTANCE_NAME, Settings, config_folder, env_from, load_env, parse,
};
pub use doctor::{DoctorRequest, FailOn, check_request};
pub use env::{Env, KnownInstance};
pub use nvplay_install::{Places, Platform};
pub use on_instance::{NamesInstance, on_instance};
pub use raul_job::Plan;
pub use runner::{RunEvent, RunHandle, RunResult, Runner, StartError, run_event_schema};
pub use seams::{Held, InstanceLocks, Program, Programs};
pub use verify::{VerifyRequestIn, verify_request};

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

/// What each family brings, one line for each.
fn families(env: &Env) -> Result<Vec<Family>, SpecError> {
    Ok(vec![
        account::family(env)?,
        backup::family(env)?,
        doctor::family(env)?,
        engine::family(env)?,
        game::family(env)?,
        inspect::family(env)?,
        instance::family(env)?,
        lod::family(env)?,
        logs::family(env)?,
        modlist::family(env)?,
        mods::family(env)?,
        packages::family(env)?,
        picks::family(env)?,
        play::family(env)?,
        plugins::family(env)?,
        profile::family(env)?,
        report::family(env)?,
        saves::family(env)?,
        settings::family(env)?,
        setup::family(env)?,
        sort::family(env)?,
        tools::family(env)?,
        ttw::family(env)?,
        verify::family(env)?,
    ])
}

/// The registry of `families`. A group that no job is in is left out, so it shows nowhere.
fn build(families: Vec<Family>) -> Result<Registry, RegistryError> {
    let (mut jobs, mut groups) = (Vec::new(), Vec::new());
    for family in families {
        jobs.extend(family.jobs);
        groups.extend(family.groups);
    }
    groups.retain(|(group, _)| {
        jobs.iter().any(|job| {
            let path = &job.spec().path;
            path.len() > group.len() && path.starts_with(group)
        })
    });
    Registry::new(jobs, groups)
}

/// Every job of the player's build, sorted by command path.
///
/// # Errors
///
/// Fails when an entry's spec is malformed or two entries clash.
pub fn registry(env: &Env) -> Result<Registry, BuildError> {
    build(families(env).map_err(BuildError::Spec)?).map_err(BuildError::Registry)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use nvbase_jobs::{Failure, Outcome};
    use raul_job::{Entry, Face, JobSpec, ToolSet, Verdict};

    use super::*;

    #[derive(serde::Serialize, schemars::JsonSchema)]
    struct Out {}

    #[test]
    fn the_registry_builds_and_lists_its_jobs_by_name() {
        let registry = registry(&Env::default()).unwrap();
        let names: Vec<&str> = registry.specs().map(|spec| spec.name.as_str()).collect();
        assert_eq!(names, ["doctor", "game_find", "logs", "verify"]);
        assert_eq!(
            registry.groups(),
            [(
                vec!["game".to_owned()],
                "Find and check the game's files.".to_owned()
            )]
        );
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
        let game = || game::family(&Env::default()).unwrap();
        let error = build(vec![game(), game()]).unwrap_err();
        assert_eq!(error, RegistryError::DuplicatePath("game find".to_owned()));
    }

    #[test]
    fn a_group_without_a_job_is_nowhere_and_shows_when_another_family_puts_a_job_in_it() {
        let env = Env::default();
        let mods = || mods::family(&env).unwrap();
        assert!(mods().jobs.is_empty() && !mods().groups.is_empty());
        let empty = build(vec![mods()]).unwrap();
        assert_eq!(empty.groups(), []);
        assert_eq!(empty.schema_document()["jobs"], serde_json::json!([]));
        let spec =
            JobSpec::of::<DoctorRequest, Out>(&["mods", "install"], "S.", "H.", "p").finish();
        let install = Entry::new(
            spec.unwrap(),
            |_: DoctorRequest, _, _| Outcome::<Out, Failure>::Completed(Out {}),
            |_| String::new(),
            |_| Verdict::Clean,
        );
        let packages = Family::new().job(Arc::new(install));
        let registry = build(vec![mods(), packages]).unwrap();
        assert_eq!(registry.groups(), mods().groups);
    }

    #[test]
    fn nothing_of_a_family_without_a_command_is_in_the_registry() {
        let env = Env::default();
        let registry = registry(&env).unwrap();
        let schema = registry.schema_document().to_string();
        let mut planned = 0;
        for (group, summary) in families(&env)
            .unwrap()
            .into_iter()
            .filter(|family| family.jobs.is_empty())
            .flat_map(|family| family.groups)
        {
            planned += 1;
            assert!(!registry.groups().iter().any(|(path, _)| *path == group));
            assert!(!registry.specs().any(|spec| spec.path.starts_with(&group)));
            assert!(!schema.contains(&summary), "{group:?}");
        }
        assert!(planned > 0, "every family has a command: this test can go");
    }

    #[test]
    fn no_two_families_give_a_summary_for_the_same_group() {
        let mut seen = std::collections::BTreeSet::new();
        for (path, _) in families(&Env::default())
            .unwrap()
            .into_iter()
            .flat_map(|family| family.groups)
        {
            assert!(seen.insert(path.clone()), "{path:?}");
        }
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
