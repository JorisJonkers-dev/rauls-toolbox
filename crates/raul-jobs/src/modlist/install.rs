// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist install`: the Mods of a list whose archives are there, in the order of the list, then its groups and
//! the sort.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{Failure, Outcome};
use raul_job::{Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::get::NotGot;
use super::{PAGE, called, completed, names_scope, with_list};
use crate::env::Env;
use crate::instance::{UNDO, WITH_PATHS};
use crate::on_instance::on_instance;

mod after;
mod installers;
mod run;
mod todo;

pub(super) use installers::Installers;
pub use run::Installed;
pub(super) use run::install as run;
pub(super) use todo::{How, Todo, look};

/// What `modlist install` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct InstallListRequest {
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
    /// Only this Mod of the list, by its id.
    pub only: Option<String>,
    /// Install the Mod of `only` again when it is there. The files that it has now go to the trash.
    pub again: bool,
    /// Answer the installers yourself: a Mod for which only the list has answers waits for yours.
    pub ask: bool,
    /// Leave the Load order as it is.
    pub no_sort: bool,
    /// A masterlist file to sort with. Without it, the one that this Raul pins, fetched when it is not here yet.
    pub masterlist: Option<PathBuf>,
}

names_scope!(InstallListRequest);

impl InstallListRequest {
    fn how(&self) -> How<'_> {
        How {
            only: self.only.as_deref(),
            again: self.again,
            ask: self.ask,
            sort: !self.no_sort,
            masterlist: self.masterlist.as_deref(),
        }
    }
}

/// A list that was installed, and what is still missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListInstalled {
    /// The words that name the list in another command.
    #[serde(skip)]
    pub called: String,
    /// What came of it.
    #[serde(flatten)]
    pub installed: Installed,
}

fn section(lines: &mut Vec<String>, head: String, mods: &[NotGot]) {
    if !mods.is_empty() {
        lines.push(head);
        lines.extend(
            mods.iter()
                .map(|gone| format!("  {}: {}", gone.name, gone.why)),
        );
    }
}

/// What came of it, for a person. `called` is the list, as the commands name it.
pub(super) fn said(done: &Installed, called: &str) -> String {
    let mut lines: Vec<String> = done
        .first
        .iter()
        .map(|line| format!("first: {line}"))
        .collect();
    if !done.went_in.is_empty() {
        lines.push(format!(
            "{} Mod(s) went into the Profile `{}`:",
            done.went_in.len(),
            done.profile
        ));
        lines.extend(done.went_in.iter().map(|went| {
            let off = if went.off {
                " (switched off, as the list says)"
            } else {
                ""
            };
            format!("  {}{off}", went.name)
        }));
    }
    if done.present > 0 {
        lines.push(format!(
            "{} Mod(s) of the list were in the Profile `{}` already",
            done.present, done.profile
        ));
    }
    section(
        &mut lines,
        format!("{} Mod(s) could not be installed:", done.failed.len()),
        &done.failed,
    );
    section(
        &mut lines,
        format!(
            "{} Mod(s) wait for your answers; `raul modlist choices {called} --mod <id>` shows the questions and keeps \
             the answers, and this command then goes on:",
            done.waiting.len()
        ),
        &done.waiting,
    );
    section(
        &mut lines,
        format!(
            "{} Mod(s) are left as they are; `raul mods adopt` lists one in the Profile, and `--only <id> --again` puts \
             the one of the list in its place:",
            done.left.len()
        ),
        &done.left,
    );
    section(
        &mut lines,
        format!(
            "{} Mod(s) have no archive in {}; `raul modlist fetch {called}` gets them or says where they are:",
            done.missing.len(),
            done.downloads.display()
        ),
        &done.missing,
    );
    section(
        &mut lines,
        format!(
            "{} Mod(s) are not installed from an archive:",
            done.elsewhere.len()
        ),
        &done.elsewhere,
    );
    if let Some(grouped) = done
        .groups
        .filter(|grouped| grouped.made + grouped.moved > 0)
    {
        lines.push(format!(
            "the groups of the list: {} made, {} Mod(s) put into one",
            grouped.made, grouped.moved
        ));
    }
    if done.sorted {
        lines.push("the Load order is sorted".to_owned());
    }
    lines.extend(done.remarks.iter().cloned());
    if done.unfinished {
        lines.push("the Mods stay, and the same command tries the rest again".to_owned());
    }
    lines.extend(done.by_hand.iter().cloned());
    if !done.went_in.is_empty() {
        lines.push(format!(
            "each Mod is a change of its own; `{UNDO}` takes back the last one"
        ));
    }
    if lines.is_empty() {
        lines.push("nothing to install".to_owned());
    }
    lines.join("\n")
}

/// A Mod that failed, and groups or a sort that did not come, are a problem. What waits for a person is none.
pub(super) fn went(done: &Installed) -> Verdict {
    if done.failed.is_empty() && !done.unfinished {
        Verdict::Clean
    } else {
        Verdict::Problem
    }
}

/// `modlist install`.
pub(super) fn install(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<InstallListRequest, ListInstalled>(
        &["modlist", "install"],
        "Install the Mods of a Mod list whose archives are there.",
        "Installs each Mod of a list that the Profile lacks and whose archive is in the downloads folder, in the order of \
         the list. An archive that does not have the size and the checksum of the list is not used. The installers get the \
         answers that `raul modlist choices` shows; a Mod whose installer asks something else waits, and the rest goes on. \
         Then the Mods go into the groups of the list and the Load order is sorted. A Mod that is in the Instance is left \
         alone; --only with --again installs one again. Ctrl-C ends the run at the next safe point, and the same command \
         goes on, also after the program was cut off. It shows what it would do and asks first; --yes does not ask and \
         --dry-run only shows. Exit code 1 when a Mod could not be installed, or the groups or the sort did not come.",
        PAGE,
    ))
    .path_param("downloads")
    .path_param("masterlist")
    .param_faces("downloads", WITH_PATHS)
    .param_faces("masterlist", WITH_PATHS)
    .changes(true)
    .report(true)
    .finish()?;
    let (planning, installing) = (env.clone(), env.clone());
    let installers = Arc::new(Installers::default());
    let known = Arc::clone(&installers);
    on_instance(
        env,
        spec,
        move |instance, request: &InstallListRequest, progress, cancel| {
            if request.again && request.only.is_none() {
                return Outcome::Failed(Failure::refused(
                    "say with --only which Mod to install again, by its id in the list",
                ));
            }
            let (folder, how) = (&instance.folder, request.how());
            let found = look(&planning, folder, request, &how, &known, (progress, cancel));
            let (_, todo) = completed!(found);
            let mut changes = todo.lines();
            // A plan that changes nothing has no line, so nobody is asked. The answer then says what stays out.
            if !changes.is_empty() {
                changes.extend(todo.notes());
                changes.extend(todo.without_archive());
            }
            Outcome::Completed(Planned {
                changes,
                data: todo,
            })
        },
        move |instance, request: InstallListRequest, _: Todo, progress, cancel| {
            let (folder, how) = (&instance.folder, request.how());
            let ran = (progress, cancel);
            let ended = run(&installing, folder, &request, &how, &installers, ran);
            Outcome::Completed(ListInstalled {
                called: called(&request),
                installed: completed!(ended),
            })
        },
        |done| said(&done.installed, &done.called),
        |done| went(&done.installed),
    )
}
