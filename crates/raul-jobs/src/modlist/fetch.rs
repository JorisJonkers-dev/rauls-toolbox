// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist fetch`: the archives of a list from the net. It installs nothing.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{Event, Outcome};
use raul_job::{Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::get::{Fetched, Open, get, lines, needs, text as got_text};
use super::scope::scope_of;
use super::{PAGE, completed, names_scope, with_list};
use crate::env::Env;
use crate::instance::WITH_PATHS;
use crate::on_instance::on_instance;

/// What `modlist fetch` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct FetchRequest {
    /// The name of the list, as `raul modlist list` shows it.
    pub list: Option<String>,
    /// A file with the list, in the place of its name.
    pub file: Option<PathBuf>,
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Another downloads folder than `downloads` of the Instance.
    pub downloads: Option<PathBuf>,
    /// Only the archive of this Mod of the list, by its id.
    pub only: Option<String>,
    /// Open the pages of the files that you get yourself in the browser.
    pub open: bool,
    /// How many pages to open at once. Without it, 10.
    pub limit: Option<usize>,
}

names_scope!(FetchRequest);

/// The archives of a list, and what is still missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListFetched {
    /// The name of the list.
    pub list: String,
    /// The words that name the list in another command.
    #[serde(skip)]
    pub called: String,
    /// The Profile.
    pub profile: String,
    /// What came of it.
    #[serde(flatten)]
    pub fetched: Fetched,
}

fn text(done: &ListFetched) -> String {
    got_text(&done.fetched, &done.called)
}

/// A file that did not come, or a run that ended early, is a problem. A file for a person is none.
pub(super) fn whole(fetched: &Fetched) -> Verdict {
    if fetched.failed.is_empty() && fetched.paused.is_none() {
        Verdict::Clean
    } else {
        Verdict::Problem
    }
}

fn verdict(done: &ListFetched) -> Verdict {
    whole(&done.fetched)
}

/// `modlist fetch`.
pub(super) fn fetch(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<FetchRequest, ListFetched>(
        &["modlist", "fetch"],
        "Download the archives that a Profile lacks of a Mod list.",
        "Downloads the archives of the Mods that a list names and a Profile lacks, and installs nothing. Raul downloads a file \
         from an address that the list names with its checksum, and from Nexus Mods when you saved an API key (`raul \
         account nexus-key set`) and your account has Premium. For every other file it names the page; --open opens those \
         pages in the browser, 10 at a time. A file gets its name in the downloads folder only when it is whole and \
         right, so the command can be stopped and run again. It shows what it would download and asks first; --yes does \
         not ask and --dry-run only shows. Exit code 1 when a file did not come.",
        PAGE,
    ))
    .path_param("downloads")
    .param_faces("downloads", WITH_PATHS)
    .changes(true)
    .report(true)
    .finish()?;
    let (planning, getting) = (env.clone(), env.clone());
    on_instance(
        env,
        spec,
        move |instance, request: &FetchRequest, progress, cancel| {
            let only = request.only.as_deref();
            let folder = &instance.folder;
            let scope = completed!(scope_of(&planning, folder, request, only, progress, cancel));
            let open = Open::of(request.open, request.limit);
            let changes = lines(&planning, &scope, &needs(&scope, only), open);
            Outcome::from_result(changes.map(|changes| Planned {
                data: changes.clone(),
                changes,
            }))
        },
        move |instance, request: FetchRequest, _: Vec<String>, progress, cancel| {
            let only = request.only.as_deref();
            let folder = &instance.folder;
            let scope = completed!(scope_of(&getting, folder, &request, only, progress, cancel));
            let open = Open::of(request.open, request.limit);
            let found = needs(&scope, only);
            let fetched = match get(&getting, &scope, found, open, progress, cancel) {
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
                    "stopped; {} {verb}, and the same command goes on",
                    crate::instance::plural(came, "file")
                );
                progress.report(&Event::new(said, 0, 0));
                return Outcome::Cancelled;
            }
            Outcome::Completed(ListFetched {
                list: scope.list.id,
                called: scope.called,
                profile: scope.profile,
                fetched,
            })
        },
        text,
        verdict,
    )
}
