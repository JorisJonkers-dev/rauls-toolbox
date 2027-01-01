// SPDX-License-Identifier: GPL-3.0-only

//! The entries of the job registry, and the runner the window calls.
//!
//! [`registry`] returns every job of this build, sorted and without global state. Every family of commands has a file
//! with a function `family` that returns its jobs and its groups, and one line in [`registry`]. Adding a job means
//! writing its request and outcome types in the crate that does the work, and one entry with its spec in the file of
//! its family; the command line, the tool server and the window show it with no further code.
//!
//! A job that changes an Instance is made with [`on_instance()`], which takes the lock and refuses a plan that is out
//! of date. The module `nvmod` carries a job of `nvmod-api` over. What a job needs of the machine is in [`Env`].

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
#[cfg(test)]
mod mod_manager_tests;
mod modlist;
mod mods;
mod nvmod;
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
mod update;
mod verify;
mod version;

use raul_job::{Registry, RegistryError, SpecError};

use crate::family::Family;

pub use account::{Answers, TypedKey};
pub use config_file::{
    FILE_NAME, FOLDER_ENV, INSTANCE_NAME, NewInstance, Settings, config_folder, env_from, load_env,
    parse,
};
pub use doctor::{Checked, CommandReady, CommandState, DoctorRequest, FailOn, check_request};
pub use env::{Env, KnownInstance};
pub use nvplay_install::{Places, Platform};
pub use on_instance::{NamesInstance, on_instance};
/// The version of Raul, for the drivers that show it (docs/features/releases.md).
pub use raul_core::build_info::VERSION;
pub use raul_job::Plan;
pub use runner::{RunEvent, RunHandle, RunResult, Runner, StartError, run_event_schema};
pub use seams::{
    Engines, Exit, Fetches, Held, InstanceLocks, NexusKeys, Program, Programs, Stores, Typing,
};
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
        update::family(env)?,
        verify::family(env)?,
        version::family()?,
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
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use nvbase_jobs::{Failure, Outcome};
    use raul_job::{Entry, Face, JobSpec, ToolSet, Verdict};

    use super::*;

    #[derive(serde::Serialize, schemars::JsonSchema)]
    struct Out {}

    /// A family with one made-up job at `path`.
    fn made_up(path: &[&str]) -> Family {
        let spec = JobSpec::of::<DoctorRequest, Out>(path, "S.", "H.", "p").finish();
        Family::new().job(Arc::new(Entry::new(
            spec.unwrap(),
            |_: DoctorRequest, _, _| Outcome::<Out, Failure>::Completed(Out {}),
            |_| String::new(),
            |_| Verdict::Clean,
        )))
    }

    #[test]
    fn the_registry_has_every_job_of_every_family_once_and_by_its_command() {
        let env = Env::default();
        let given: BTreeSet<Vec<String>> = families(&env)
            .unwrap()
            .into_iter()
            .flat_map(|family| family.jobs)
            .map(|job| job.spec().path.clone())
            .collect();
        let listed: Vec<Vec<String>> = registry(&env)
            .unwrap()
            .specs()
            .map(|spec| spec.path.clone())
            .collect();
        assert_eq!(listed, given.into_iter().collect::<Vec<_>>());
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
        let family = || made_up(&["toys", "find"]).group(&["toys"], "Toys.");
        let error = build(vec![family(), family()]).unwrap_err();
        assert_eq!(error, RegistryError::DuplicatePath("toys find".to_owned()));
    }

    #[test]
    fn a_group_without_a_job_is_nowhere_and_shows_when_another_family_puts_a_job_in_it() {
        let toys = || Family::new().group(&["toys"], "Made-up toys.");
        let empty = build(vec![toys(), made_up(&["other"])]).unwrap();
        assert_eq!(empty.groups(), []);
        let schema = empty.schema_document().to_string();
        assert!(!schema.contains("Made-up toys."), "{schema}");
        let filled = build(vec![toys(), made_up(&["toys", "find"])]).unwrap();
        assert_eq!(filled.groups(), toys().groups);
    }

    #[test]
    fn no_two_families_give_a_summary_for_the_same_group() {
        let mut seen = BTreeSet::new();
        for (path, _) in families(&Env::default())
            .unwrap()
            .into_iter()
            .flat_map(|family| family.groups)
        {
            assert!(seen.insert(path.clone()), "{path:?}");
        }
    }

    /// The tool server lists a job that changes nothing by its name, and one that changes something by its plan.
    #[test]
    fn a_job_for_the_tool_server_changes_nothing_or_has_a_plan_to_list() {
        for job in registry(&Env::default()).unwrap().jobs() {
            let spec = job.spec();
            if spec.tool_set == ToolSet::Player && spec.faces.contains(Face::Mcp) {
                assert!(
                    !spec.changes || job.plans(),
                    "{} changes something and has no plan, so no tool lists it: leave the tool server out of its faces",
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

    #[test]
    fn a_group_at_the_path_of_a_job_with_nothing_below_it_is_left_out() {
        let family = made_up(&["toys"]).group(&["toys"], "Made-up toys.");
        assert_eq!(build(vec![family]).unwrap().groups(), []);
    }
}
