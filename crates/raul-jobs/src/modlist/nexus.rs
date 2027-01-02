// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist nexus`: a collection of Nexus Mods as a Mod list.

use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use raul_core::nexus::collection::{self, CollectionError};
use raul_core::nexus::fetched::FetchedTransport;
use raul_job::{ChangingEntry, Job, JobSpec, Planned, SpecError};
use raul_modlist::library::all_enabled;
use raul_modlist::{ModList, Target};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::scope::nexus_key;
use super::{PAGE, library};
use crate::env::Env;
use crate::instance::clean;
use crate::packages::size;

/// What `modlist nexus` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NexusRequest {
    /// The address of the collection: `https://www.nexusmods.com/newvegas/collections/<name>`, with `/revisions/<n>`
    /// for one revision.
    pub link: String,
    /// Save it as a mod list, so the other commands take its name.
    #[serde(default)]
    pub save: bool,
    /// Switch on the mods that the collection calls optional too, as a list beside the other one.
    #[serde(default)]
    pub all_enabled: bool,
}

/// A file of a collection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NexusFile {
    /// The number of the mod on Nexus Mods, as text.
    pub mod_id: String,
    /// The number of the file, as text.
    pub file_id: String,
    /// The name of the mod.
    pub r#mod: String,
    /// The name of the archive.
    pub name: String,
    /// Its size in bytes.
    pub size: u64,
    /// Its version.
    pub version: String,
    /// Whether the collection calls it optional. An optional mod is switched off in the list.
    pub optional: bool,
}

/// A collection of Nexus Mods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NexusCollection {
    /// The name that it has as a mod list.
    pub id: String,
    /// The name for a person.
    pub name: String,
    /// The revision.
    pub revision: u32,
    /// How large its files are together, in bytes.
    pub total_size: u64,
    /// Whether it needs Tale of Two Wastelands.
    pub ttw: bool,
    /// Its files, in the order in which they go in.
    pub files: Vec<NexusFile>,
    /// Whether it is saved as a list.
    pub saved: bool,
}

/// What a plan holds: the answer, and the list that is saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Plan {
    shown: NexusCollection,
    list: Option<String>,
}

fn unread(error: &CollectionError) -> Failure {
    Failure::refused(match error {
        CollectionError::NotALink => format!(
            "{}. It looks like https://www.nexusmods.com/newvegas/collections/<name>",
            collection::NOT_A_LINK
        ),
        CollectionError::Nexus(why) => format!("Nexus Mods gave no collection: {why}"),
        CollectionError::Api(why) => why.to_string(),
    })
}

fn plan(env: &Env, request: &NexusRequest) -> Result<Plan, Failure> {
    let link = collection::parse_link(&request.link).map_err(|error| unread(&error))?;
    // A collection can be read without a key. With one, the request counts for the account of the person.
    let key = nexus_key(env).map_err(|error| nvmod_api::uniform::failure_of(&error))?;
    let fetcher = env.fetcher()?;
    let found = collection::fetch(
        &FetchedTransport::new(fetcher),
        key.as_ref(),
        &link,
        env!("CARGO_PKG_VERSION"),
    )
    .map_err(|error| unread(&error))?;
    let mut list = collection::to_modlist(&found);
    if request.all_enabled {
        list = all_enabled(list);
    }
    if request.save {
        let place = library(env).place(&list);
        place.map_err(|error| Failure::refused(error.to_string()))?;
    }
    let files = found.files.into_iter().map(|file| NexusFile {
        mod_id: file.mod_id.to_string(),
        file_id: file.file_id.to_string(),
        r#mod: file.mod_name,
        name: file.name,
        size: file.size,
        version: file.version,
        optional: file.optional,
    });
    Ok(Plan {
        shown: NexusCollection {
            files: files.collect(),
            name: found.name,
            revision: found.revision,
            total_size: found.total_size,
            ttw: list.target == Target::Ttw,
            saved: request.save,
            id: list.id.clone(),
        },
        list: request.save.then(|| list.to_text()),
    })
}

fn text(shown: &NexusCollection) -> String {
    let mut lines = vec![format!(
        "{}, revision {}: {}, {}",
        shown.name,
        shown.revision,
        crate::instance::plural(shown.files.len(), "mod"),
        size(shown.total_size)
    )];
    if shown.ttw {
        lines.push("it needs Tale of Two Wastelands (`raul ttw install`)".to_owned());
    }
    for (at, file) in shown.files.iter().enumerate() {
        let optional = if file.optional { " (optional)" } else { "" };
        lines.push(format!(
            "{:>4}. {} {}{optional}",
            at + 1,
            file.r#mod,
            file.version
        ));
    }
    if shown.saved {
        lines.push(format!(
            "saved as the list `{id}`. `raul modlist plan {id}` compares it with a Profile",
            id = shown.id
        ));
    }
    lines.join("\n")
}

/// `modlist nexus`.
pub(super) fn nexus(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<NexusRequest, NexusCollection>(
        &["modlist", "nexus"],
        "Read a collection of Nexus Mods as a mod list.",
        "Asks Nexus Mods what a New Vegas collection holds and shows it. With --save the collection becomes a mod list on \
         this machine, which the other `raul modlist` commands take by its name; that is shown first and asks, --yes does \
         not ask and --dry-run only shows. No file of a mod is downloaded. An API key is not needed; when you saved one \
         (`raul account nexus-key set`), it is sent along.",
        PAGE,
    )
    .positional("link")
    .changes(true)
    .finish()?;
    let (planning, saving) = (env.clone(), env.clone());
    Ok(Arc::new(ChangingEntry::new(
        spec,
        move |request: &NexusRequest, _: &mut dyn ProgressSink, cancel: &CancelToken| {
            let _scope = cancel.scope();
            Outcome::from_result(plan(&planning, request).map(|data| {
                Planned {
                    changes: data
                        .list
                        .iter()
                        .map(|_| {
                            let taken = library(&planning).get(&data.shown.id).is_ok();
                            format!(
                                "save the collection `{}`, revision {}, as the list `{}`{}",
                                data.shown.name,
                                data.shown.revision,
                                data.shown.id,
                                if taken {
                                    ", in the place of the list that has this name"
                                } else {
                                    ""
                                }
                            )
                        })
                        .collect(),
                    data,
                }
            }))
        },
        move |_: NexusRequest, plan: Plan, _: &mut dyn ProgressSink, _: &CancelToken| {
            let saved = plan.list.as_deref().map(|text| {
                let list =
                    ModList::parse(text).map_err(|error| Failure::refused(error.to_string()))?;
                library(&saving)
                    .save(&list)
                    .map_err(|error| Failure::refused(error.to_string()))
            });
            Outcome::from_result(saved.transpose().map(|_| plan.shown))
        },
        text,
        clean,
    )))
}
