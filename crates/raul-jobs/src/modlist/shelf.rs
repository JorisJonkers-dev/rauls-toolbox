// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist delete` and `restore`: a list that was saved on this machine goes, and comes back. It lies beside the
//! settings and not in an Instance, so `raul instance undo` knows nothing of it.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use raul_job::{ChangingEntry, Job, JobSpec, Planned, SpecError};
use raul_modlist::library::{Library, LibraryError, Move};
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

fn refused(error: &LibraryError) -> Failure {
    Failure::refused(error.to_string())
}

/// Makes one of the two jobs: `may` says which file it would move, `changes` says that in words, and `make` moves it when
/// the files are still those of the plan.
fn moving(
    env: &Env,
    spec: JobSpec,
    may: fn(&Library, &str) -> Result<Move, LibraryError>,
    changes: fn(&Library, &str, &Move) -> Vec<String>,
    make: fn(&Library, &str) -> Result<PathBuf, LibraryError>,
    text: fn(&ShelfMoved) -> String,
) -> Arc<dyn Job> {
    let (planning, moving) = (env.clone(), env.clone());
    Arc::new(ChangingEntry::new(
        spec,
        move |request: &ShelfRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            let library = library(&planning);
            let planned = may(&library, &request.list).map(|data| Planned {
                changes: changes(&library, &request.list, &data),
                data,
            });
            Outcome::from_result(planned.map_err(|error| refused(&error)))
        },
        move |request: ShelfRequest, plan: Move, _: &mut dyn ProgressSink, _: &CancelToken| {
            let library = library(&moving);
            match may(&library, &request.list) {
                Ok(now) if now == plan => {}
                Ok(_) => {
                    return Outcome::Failed(Failure::refused(
                        "the plan is out of date: the file of the list, or that of a deleted one of this name, is \
                         another one since. Nothing was changed; run the command again",
                    ));
                }
                Err(error) => return Outcome::Failed(refused(&error)),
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
        Library::may_delete,
        |library, name, there| {
            let shelves = library.lists();
            let list = shelves.iter().find(|shelf| shelf.id == name);
            let size = match list.map(|shelf| &shelf.list) {
                Some(Ok(stack)) => {
                    format!(" (`{}`, {} Mods)", stack.list.name, stack.list.mods.len())
                }
                _ => String::new(),
            };
            let mut changes = vec![format!("delete the saved list `{name}`{size}")];
            if there.replaces.is_some() {
                changes.push(format!(
                    "the list `{name}` that was deleted before this one is then gone for good"
                ));
            }
            let on_it = library.built_on(name);
            if !on_it.is_empty() {
                changes.push(format!(
                    "these lists are based on it and cannot be used until it is back: {}",
                    on_it.join(", ")
                ));
            }
            changes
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
        Library::may_put_back,
        |_, name, _| vec![format!("put the deleted list `{name}` back")],
        Library::put_back,
        |done| format!("the list `{}` is back", done.list),
    ))
}
