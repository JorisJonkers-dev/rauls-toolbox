// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist fill`: gets the archives of a list and installs them, in one run that can be taken up again.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{Event, Outcome};
use raul_job::{Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::fetch::whole;
use super::get::{Fetched, Needs, Open, get, lines, needs, text as got_text};
use super::install::{How, Installed, Installers, Todo, look, makes_profile, run, said, went};
use super::scope::Scope;
use super::{PAGE, called, completed, names_scope, with_list};
use crate::env::Env;
use crate::instance::WITH_PATHS;
use crate::on_instance::on_instance;
use crate::packages::some_of;

/// What `modlist fill` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is an option of the command"
)]
pub struct FillRequest {
    /// The name of the list, as `raul modlist list` shows it.
    pub list: Option<String>,
    /// A file with the list, in the place of its name.
    pub file: Option<PathBuf>,
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. An Instance
    /// without a Profile gets one with this name, or with the name of the list.
    pub profile: Option<String>,
    /// Put the list into a Profile of its own, with the name of the list or the one of `profile`. It is made when it is
    /// not there.
    pub new_profile: bool,
    /// Another downloads folder than `downloads` of the Instance.
    pub downloads: Option<PathBuf>,
    /// Only this mod of the list, by its id.
    pub only: Option<String>,
    /// Open the pages of the files that you get yourself in the browser.
    pub open: bool,
    /// How many pages to open at once. Without it, 10.
    pub limit: Option<usize>,
    /// Answer the installers yourself: a mod for which only the list has answers waits for yours.
    pub ask: bool,
    /// Leave the Load order as it is.
    pub no_sort: bool,
    /// A masterlist file to sort with. Without it, the one that this Raul pins, downloaded when it is not here yet.
    pub masterlist: Option<PathBuf>,
}

names_scope!(makes FillRequest);

impl FillRequest {
    fn how(&self) -> How<'_> {
        How {
            only: self.only.as_deref(),
            again: false,
            ask: self.ask,
            sort: !self.no_sort,
            masterlist: self.masterlist.as_deref(),
        }
    }
}

/// What a plan holds: what is got, and what is installed of what is there already.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Plan {
    get: Vec<String>,
    install: Todo,
}

/// A list whose archives came and were installed, and what is still missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListFilled {
    /// The words that name the list in another command.
    #[serde(skip)]
    pub called: String,
    /// The archives that came, and those that did not.
    pub fetched: Fetched,
    /// What was installed.
    pub installed: Installed,
}

/// What is to be got. A Mod whose folder is there although the Profile does not list it is not installed, so its archive
/// is not needed either.
fn wanted(mut scope: Scope, todo: &Todo, only: Option<&str>) -> (Scope, Needs) {
    let left = todo.left.iter().map(|left| left.name.clone());
    scope.present.extend(left);
    let found = needs(&scope, only);
    (scope, found)
}

/// The Mods whose archive is still to come, and that wait then because the person wants to answer the installer.
fn will_wait(scope: &Scope, todo: &Todo, request: &FillRequest) -> Option<String> {
    let waits = |id: &str| {
        let mut mods = scope.list.mods.iter();
        let entry = mods.find(|entry| entry.id == id);
        entry.is_some_and(|entry| entry.fomod.is_some() && !scope.own.mods.contains_key(id))
    };
    let missing = todo
        .missing
        .iter()
        .filter(|gone| request.ask && waits(&gone.id));
    let names: Vec<String> = missing.map(|gone| gone.name.clone()).collect();
    (!names.is_empty()).then(|| {
        format!(
            "these are got and then stay out until you answer their installers with `raul modlist choices {}`: {}",
            scope.called,
            some_of(&names)
        )
    })
}

fn text(done: &ListFilled) -> String {
    let got = got_text(&done.fetched, &done.called);
    let mut installed = done.installed.clone();
    // What did not come is said by the first half.
    installed.missing.clear();
    format!("{got}\n{}", said(&installed, &done.called))
}

fn verdict(done: &ListFilled) -> Verdict {
    match whole(&done.fetched) {
        Verdict::Clean => went(&done.installed),
        problem => problem,
    }
}

/// `modlist fill`.
pub(super) fn fill(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<FillRequest, ListFilled>(
        &["modlist", "fill"],
        "Download the archives of a mod list and install them.",
        "Does what `raul modlist fetch` does and then what `raul modlist install` does, in one run: it downloads the archives \
         that the Profile lacks and Raul may download, names the page of every other one, and installs each mod whose \
         archive is there, in the order of the list. What came stays, and a mod that is in is left alone, so the same \
         command goes on after a stop and after you got a file yourself. It shows what it would do and asks first; --yes \
         does not ask and --dry-run only shows. Exit code 1 when a file did not come, a mod could not be installed, or the \
         groups, the sort or the picks did not come.",
        PAGE,
    ))
    .path_param("downloads")
    .path_param("masterlist")
    .param_faces("downloads", WITH_PATHS)
    .param_faces("masterlist", WITH_PATHS)
    .changes(true)
    .report(true)
    .finish()?;
    let (planning, filling) = (env.clone(), env.clone());
    let installers = Arc::new(Installers::default());
    let known = Arc::clone(&installers);
    on_instance(
        env,
        spec,
        move |instance, request: &FillRequest, progress, cancel| {
            let (folder, how) = (&instance.folder, request.how());
            let looked = look(&planning, folder, request, &how, &known, (progress, cancel));
            let (scope, todo) = completed!(looked);
            let (scope, found) = wanted(scope, &todo, how.only);
            let open = Open::of(request.open, request.limit);
            let get = match lines(&planning, &scope, &found, open) {
                Ok(get) => get,
                Err(failure) => return Outcome::Failed(failure),
            };
            let mut changes = get.clone();
            if !changes.is_empty() {
                if scope.new_profile && !todo.changes() {
                    changes.insert(0, makes_profile(&scope.profile));
                }
                let then = "then install what is there, in the order of the list";
                changes.push(then.to_owned());
                changes.extend(will_wait(&scope, &todo, request));
            }
            changes.extend(todo.lines());
            if !changes.is_empty() {
                changes.extend(todo.notes());
            }
            Outcome::Completed(Planned {
                changes,
                data: Plan { get, install: todo },
            })
        },
        move |instance, request: FillRequest, _: Plan, progress, cancel| {
            let (folder, how) = (&instance.folder, request.how());
            let looked = look(
                &filling,
                folder,
                &request,
                &how,
                &installers,
                (progress, cancel),
            );
            let (scope, todo) = completed!(looked);
            let (scope, found) = wanted(scope, &todo, how.only);
            let open = Open::of(request.open, request.limit);
            let fetched = match get(&filling, &scope, found, open, progress, cancel) {
                Ok(fetched) => fetched,
                Err(failure) => return Outcome::Failed(failure),
            };
            if cancel.is_cancelled() {
                let came = fetched.got.len();
                let verb = if came == 1 {
                    "came and stays"
                } else {
                    "came and stay"
                };
                let said = format!(
                    "stopped; {} {verb}, nothing was installed yet, and the same command goes on",
                    crate::instance::plural(came, "file")
                );
                progress.report(&Event::new(said, 0, 0));
                return Outcome::Cancelled;
            }
            let ran = (progress, cancel);
            let ended = run(&filling, folder, &request, &how, &installers, ran);
            Outcome::Completed(ListFilled {
                called: called(&request),
                fetched,
                installed: completed!(ended),
            })
        },
        text,
        verdict,
    )
}
