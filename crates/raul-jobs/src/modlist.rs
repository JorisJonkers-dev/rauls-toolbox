// SPDX-License-Identifier: GPL-3.0-only

//! Lists of mods to install at once: `raul modlist`.
//!
//! The rules of a list are in `raul-modlist`, those of an Instance in `nvmod-api`, and those of Nexus Mods in
//! `raul-core`. A job here finds the list and the Instance, and puts the three together.

use std::path::Path;

use nvbase_jobs::CancelToken;
use nvmod_api::mods::{self, CategorisedRow, ListOutput};
use nvmod_api::{ErrorKind, JobError, Progress};
use nvmod_instance::NvmodInstance;
use raul_job::{SpecDraft, SpecError};
use raul_modlist::ModList;
use raul_modlist::library::Library;
use raul_modlist::stack::Stack;

use crate::env::Env;
use crate::family::Family;
use crate::instance::{Ran, WITH_PATHS};

mod choices;
mod enable;
mod engine;
mod export;
mod fetch;
mod fill;
mod get;
mod import;
mod install;
mod nexus;
mod read;
mod scope;
mod shelf;
#[cfg(test)]
mod tests;
mod watch;

const PAGE: &str = "mod-lists-and-collections";

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(&["modlist"], "Read, install and export lists of mods.")
        .job(read::list(env)?)
        .job(read::show(env)?)
        .job(read::plan(env)?)
        .job(read::masters(env)?)
        .job(export::export(env)?)
        .job(import::import(env)?)
        .job(choices::choices(env)?)
        .job(nexus::nexus(env)?)
        .job(shelf::delete(env)?)
        .job(shelf::restore(env)?)
        .job(fetch::fetch(env)?)
        .job(watch::watch(env)?)
        .job(install::install(env)?)
        .job(enable::enable(env)?)
        .job(fill::fill(env)?))
}

fn refused(why: impl Into<String>) -> JobError {
    JobError::new(ErrorKind::Refused, "modlist", why)
}

/// The lists that a name can mean on this machine. The saved ones are beside the settings.
fn library(env: &Env) -> Library {
    let settings = env.settings_file.as_deref().and_then(Path::parent);
    Library::new(settings.map(|folder| folder.join("collections")))
}

/// Which list a command is for: its name, or a file.
macro_rules! names_list {
    ($($request:ty),+ $(,)?) => {
        $(impl $crate::modlist::NamesList for $request {
            fn named(&self) -> (Option<&str>, Option<&std::path::Path>) {
                (self.list.as_deref(), self.file.as_deref())
            }
        })+
    };
}
use names_list;

/// Says that each of these request types names a list, an Instance, a Profile and a downloads folder. `makes` stands
/// before a request that can make the Profile.
macro_rules! names_scope {
    (makes $request:ty) => {
        $crate::modlist::names_scope!($request, |request: &$request| Some(request.new_profile));
    };
    ($request:ty) => {
        $crate::modlist::names_scope!($request, |_: &$request| None);
    };
    ($request:ty, $makes:expr) => {
        $crate::modlist::names_list!($request);
        $crate::instance::names_instance!($request);
        impl $crate::modlist::scope::NamesScope for $request {
            fn place(&self) -> (Option<&str>, Option<&std::path::Path>) {
                (self.profile.as_deref(), self.downloads.as_deref())
            }

            fn makes_a_profile(&self) -> Option<bool> {
                $makes(self)
            }
        }
    };
}
use names_scope;

/// A request with the name of a list, or a file with one.
trait NamesList {
    /// The name and the file.
    fn named(&self) -> (Option<&str>, Option<&Path>);
}

/// The parameters `list` and `file`. Only a person may name a file.
fn with_list(draft: SpecDraft) -> SpecDraft {
    draft
        .positional("list")
        .path_param("file")
        .param_faces("file", WITH_PATHS)
}

/// The words that name the same list in another command.
fn called(request: &impl NamesList) -> String {
    match request.named() {
        (_, Some(file)) => format!("--file \"{}\"", file.display()),
        (name, None) => name.unwrap_or_default().to_owned(),
    }
}

/// The whole list that `request` names, with the lists that it builds on, or None when it names none.
fn maybe_stack(env: &Env, request: &impl NamesList) -> Result<Option<Stack>, JobError> {
    match request.named() {
        (None, None) => Ok(None),
        (Some(_), Some(_)) => Err(refused(
            "give the name of a list or a file with one, not both",
        )),
        (None, Some(file)) => library(env)
            .stack_in(file)
            .map(Some)
            .map_err(|error| refused(error.to_string())),
        (Some(name), None) => library(env).stack(name).map(Some).map_err(|error| {
            // The old command line took a file in this place.
            let hint = if name.contains(['/', '\\', '.']) {
                ". For a list in a file, use --file"
            } else {
                ""
            };
            refused(format!("{error}{hint}"))
        }),
    }
}

/// The whole list that `request` names, with the lists that it builds on.
fn stack_of(env: &Env, request: &impl NamesList) -> Result<Stack, JobError> {
    maybe_stack(env, request)?.ok_or_else(|| {
        refused("say which list: its name, as `raul modlist list` shows it, or --file with a file")
    })
}

/// Refuses `list` when it is for another game than the Instance in `folder`: its Mods do not fit that game. An Instance
/// that cannot be opened is left to the job.
fn fits_the_game(list: &ModList, folder: &Path) -> Result<(), JobError> {
    let Ok(instance) = NvmodInstance::open_read_only(folder) else {
        return Ok(());
    };
    let (of_list, here) = (list.game.values(), instance.game());
    if of_list.game == here.game {
        return Ok(());
    }
    Err(refused(format!(
        "the list `{}` is for {}, and this Instance is one of {}. Nothing was changed; name an Instance of {1} with \
         --instance, or take a list for {2}",
        list.id, of_list.name, here.name
    )))
}

/// The whole list that `request` names, for the Instance in `folder`.
fn stack_for(env: &Env, request: &impl NamesList, folder: &Path) -> Result<Stack, JobError> {
    let stack = stack_of(env, request)?;
    fits_the_game(&stack.list, folder)?;
    Ok(stack)
}

/// The Mods of the list that `request` names, for the Instance in `folder`.
fn list_for(env: &Env, request: &impl NamesList, folder: &Path) -> Result<ModList, JobError> {
    stack_for(env, request, folder).map(|stack| stack.list)
}

/// The Mods of a Profile, with its name.
fn mods_of(
    folder: &Path,
    profile: Option<&str>,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Ran<ListOutput> {
    let request = mods::ListRequest {
        instance: folder.to_owned(),
        profile: profile.map(str::to_owned),
        category: None,
    };
    mods::list(&request, progress, cancel)
}

/// The names of the Mods that the Profile lists and whose folder is there.
fn present(rows: &[CategorisedRow]) -> Vec<String> {
    rows.iter()
        .filter(|row| row.row.kind == "mod" && row.row.installed)
        .map(|row| row.row.name.clone())
        .collect()
}

/// The value of an outcome of `nvmod-api`, or the end of the function with its cancel.
macro_rules! done {
    ($outcome:expr) => {
        match $outcome {
            nvmod_api::Outcome::Done(value) => value,
            nvmod_api::Outcome::Cancelled => return Ok(nvmod_api::Outcome::Cancelled),
        }
    };
}
use done;

/// The value of an outcome of a job, or the end of the function with its cancel or its failure.
macro_rules! completed {
    ($outcome:expr) => {
        match $outcome {
            nvbase_jobs::Outcome::Completed(value) => value,
            nvbase_jobs::Outcome::Cancelled => return nvbase_jobs::Outcome::Cancelled,
            nvbase_jobs::Outcome::Failed(why) => return nvbase_jobs::Outcome::Failed(why),
        }
    };
}
use completed;
