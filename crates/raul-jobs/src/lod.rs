// SPDX-License-Identifier: GPL-3.0-only

//! Distant land and objects: `raul lod`.
//!
//! The rules are in the `lodwright` crates, and what they are for a Profile is in `raul_drivers::lod`. A command that
//! needs plugins takes them from a Profile, or from a `Data` folder and a `plugins.txt` for a person without an
//! Instance.

mod about;
mod generate;
mod input;
mod inspect;
mod says;
mod settings;
#[cfg(test)]
mod tests;

use nvbase_jobs::{Failure, Outcome};
use raul_drivers::lod::on_folder::ProfileLod;
use raul_job::{Face, Faces, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::Env;
use crate::family::Family;
use crate::nvmod::needs_staging;

/// The feature page of the jobs that build LOD.
const PAGE: &str = "lod-generation";

/// The feature page of the jobs that look at it.
const INSPECT_PAGE: &str = "lod-inspection";

/// What a job is asked that only needs a Profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LodIn {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// The Profile that a request names.
fn opened(env: &Env, instance: Option<&str>, profile: Option<&str>) -> Result<ProfileLod, Failure> {
    let instance = env.resolve_instance(instance)?;
    ProfileLod::open(&instance.folder, profile).map_err(Failure::refused)
}

/// The same, for a job that reads the plugins of the Profile: one without a Staging tree has none to read.
fn opened_staged(
    env: &Env,
    instance: Option<&str>,
    profile: Option<&str>,
) -> Result<ProfileLod, Failure> {
    needs_staging(env.resolve_instance(instance)?, profile)?;
    opened(env, instance, profile)
}

/// The failure that an error of lodwright is, with the same words and its code.
fn failure(error: &lodwright_api::Error) -> Failure {
    let text = says::with_code(&error.line(), error.code);
    match error.code {
        "arguments_invalid"
        | "level_invalid"
        | "no_reports"
        | "plugin_name_invalid"
        | "request_invalid"
        | "world_not_found"
        | "world_required" => Failure::invalid(text),
        "file_in_repo"
        | "folder_in_repo"
        | "folder_unreadable"
        | "data_unreadable"
        | "landmarks_unreadable"
        | "load_order_unreadable"
        | "memory_limit"
        | "no_plugins"
        | "no_terrain"
        | "no_worlds"
        | "output_busy"
        | "output_in_data"
        | "output_in_repo"
        | "output_link"
        | "output_no_space"
        | "output_not_empty"
        | "plugin_not_found"
        | "report_unreadable" => Failure::refused(text),
        "known_differences_invalid"
        | "landmarks_invalid"
        | "load_order_invalid"
        | "master_order"
        | "plugin_invalid"
        | "probe_failed"
        | "report_invalid" => Failure::corrupt(text),
        _ => Failure::failed(text),
    }
}

/// The outcome of a job that only reads.
fn read<T>(result: Result<T, Failure>) -> Outcome<T, Failure> {
    match result {
        Ok(value) => Outcome::Completed(value),
        Err(failure) => Outcome::Failed(failure),
    }
}

/// Who may name a file of this machine: a person, and no agent.
fn files_faces() -> Faces {
    Faces::only(Face::Cli).with(Face::Window)
}

/// A number of bytes in whole MiB, rounded up.
fn mib(bytes: u64) -> u64 {
    bytes.div_ceil(1024 * 1024)
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    let mut family = Family::new()
        .group(&["lod"], "Generate and check the LOD of a Profile.")
        .group(
            &["lod", "settings"],
            "What the LOD of a Profile is built with.",
        );
    for job in about::jobs(env)? {
        family = family.job(job);
    }
    family = family.job(generate::job(env)?);
    for job in inspect::jobs(env)? {
        family = family.job(job);
    }
    for job in settings::jobs(env)? {
        family = family.job(job);
    }
    Ok(family)
}
