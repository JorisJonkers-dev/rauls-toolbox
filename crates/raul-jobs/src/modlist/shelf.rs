// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist delete` and `restore`: a list that was saved on this machine goes, and comes back. It lies beside the
//! settings and not in an Instance, so `raul instance undo` knows nothing of it.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use raul_job::{ChangingEntry, Job, JobSpec, Planned, SpecError};
use raul_modlist::library::{Library, LibraryError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{PAGE, library};
use crate::env::Env;
use crate::instance::clean;

const ASKS: &str = "The command shows what it would do and asks first; --yes does not ask and --dry-run only shows.";

/// What `modlist delete` and `modlist restore` are asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShelfRequest {
    /// The name of the list, as `raul modlist list` shows it.
    pub list: String,
}

/// The list that was deleted or put back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ShelfMoved {
    /// The name of the list.
    pub list: String,
    /// The file that has it now.
    pub file: PathBuf,
}

/// What a plan was made from: the lists and the deleted ones that there were.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Shelves {
    saved: Vec<String>,
    deleted: Vec<String>,
}

impl Shelves {
    fn of(library: &Library) -> Self {
        Self {
            saved: library.lists().into_iter().map(|shelf| shelf.id).collect(),
            deleted: library.deleted(),
        }
    }
}

fn refused(error: &LibraryError) -> Failure {
    Failure::refused(error.to_string())
}

/// Makes one of the two jobs: `plan` says what it would do, and `make` does it when the lists are still those of the plan.
fn moving(
    env: &Env,
    spec: JobSpec,
    plan: fn(&Library, &str) -> Result<Vec<String>, Failure>,
    make: fn(&Library, &str) -> Result<PathBuf, LibraryError>,
    text: fn(&ShelfMoved) -> String,
) -> Arc<dyn Job> {
    let (planning, moving) = (env.clone(), env.clone());
    Arc::new(ChangingEntry::new(
        spec,
        move |request: &ShelfRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            let library = library(&planning);
            Outcome::from_result(plan(&library, &request.list).map(|changes| Planned {
                changes,
                data: Shelves::of(&library),
            }))
        },
        move |request: ShelfRequest, plan: Shelves, _: &mut dyn ProgressSink, _: &CancelToken| {
            let library = library(&moving);
            if Shelves::of(&library) != plan {
                return Outcome::Failed(Failure::refused(
                    "the plan is out of date: another list was saved, deleted or put back since. Nothing was changed; \
                     run the command again",
                ));
            }
            let done = make(&library, &request.list).map(|file| ShelfMoved {
                list: request.list,
                file,
            });
            Outcome::from_result(done.map_err(|error| refused(&error)))
        },
        text,
        clean,
    ))
}

/// `modlist delete`.
pub(super) fn delete(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ShelfRequest, ShelfMoved>(
        &["modlist", "delete"],
        "Delete a Mod list that was saved on this machine.",
        &format!(
            "Deletes a list that `raul modlist nexus --save` saved. The Mods that were installed from it stay, and so do \
             the archives. `raul modlist restore` brings the list back; of each name the one that was deleted last is \
             kept for that. A list that Raul carries itself is not deleted. {ASKS}"
        ),
        PAGE,
    )
    .positional("list")
    .changes(true)
    .finish()?;
    Ok(moving(
        env,
        spec,
        |library, name| {
            let shelves = library.lists();
            // The rule says it in the same words when the name means no list, or one that Raul carries.
            library.may_delete(name).map_err(|error| refused(&error))?;
            let mods = shelves.iter().find(|shelf| shelf.id == name);
            let size = match mods.map(|shelf| &shelf.list) {
                Some(Ok(list)) => format!(" (`{}`, {} Mods)", list.name, list.mods.len()),
                _ => String::new(),
            };
            let mut changes = vec![format!("delete the saved list `{name}`{size}")];
            if library.deleted().iter().any(|kept| kept == name) {
                changes.push(format!(
                    "the list `{name}` that was deleted before this one is then gone for good"
                ));
            }
            Ok(changes)
        },
        Library::delete,
        |done| {
            format!(
                "deleted the list `{list}`\nto have it back: `raul modlist restore {list}`",
                list = done.list
            )
        },
    ))
}

/// `modlist restore`.
pub(super) fn restore(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ShelfRequest, ShelfMoved>(
        &["modlist", "restore"],
        "Bring a deleted Mod list back.",
        &format!(
            "Puts a list back that `raul modlist delete` deleted. `raul modlist list` names those that can come back. It \
             refuses when a list has the name again; both stay then. {ASKS}"
        ),
        PAGE,
    )
    .positional("list")
    .changes(true)
    .finish()?;
    Ok(moving(
        env,
        spec,
        |library, name| {
            library
                .may_put_back(name)
                .map_err(|error| refused(&error))?;
            Ok(vec![format!("put the deleted list `{name}` back")])
        },
        Library::put_back,
        |done| format!("the list `{}` is back", done.list),
    ))
}
