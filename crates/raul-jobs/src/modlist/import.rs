// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist import`: a list from a file, or a Profile of Mod Organizer 2, as a list of this machine. No Instance is made
//! and no Mod is copied.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::import_mo2::{Mo2ProfileRead, read_profile};
use nvmod_api::uniform::failure_of;
use raul_job::{ChangingEntry, Job, JobSpec, Planned, SpecError};
use raul_modlist::difference::on_top_of;
use raul_modlist::layer::Layer;
use raul_modlist::library::{Library, read_layer, write_text};
use raul_modlist::stack::Stack;
use raul_modlist::{
    ExportOptions, Game, Meta, ModList, ProfileFiles, Source, Target, export_profile,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::export::another_id;
use super::{PAGE, library};
use crate::env::Env;
use crate::instance::{WITH_PATHS, clean};
use crate::packages::some_of;

/// What `modlist import` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ImportListRequest {
    /// The file with the list, as `raul modlist export` writes it.
    pub file: Option<PathBuf>,
    /// The folder of a Mod Organizer 2 instance, in the place of a file. It is only read.
    pub from_mo2: Option<PathBuf>,
    /// The Profile of Mod Organizer 2. Without it, the one that is selected there, or the only one.
    pub profile: Option<String>,
    /// The name of a list that the new one is based on. The new list then only holds what the Profile of Mod Organizer 2 has
    /// otherwise.
    pub based_on: Option<String>,
    /// The name that the commands take: small letters, digits and `-`. Without it, that of the file, or one that is made from
    /// the name of the Profile.
    pub id: Option<String>,
    /// The name for a person. Without it, that of the file, or the name of the Profile.
    pub name: Option<String>,
    /// The file to write. Without it, the list is saved on this machine, beside the settings.
    pub output: Option<PathBuf>,
}

/// A list that came in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListImported {
    /// The name that the commands take.
    pub id: String,
    /// The name for a person.
    pub name: String,
    /// The Profile of Mod Organizer 2 that it was made from.
    pub profile: Option<String>,
    /// The lists that it is based on.
    pub based_on: Vec<String>,
    /// How many mods the whole list has, with those of the lists that it is based on.
    pub mods: usize,
    /// The mods of the list below that the new one takes out, because the Profile does not have them.
    pub takes_out: Vec<String>,
    /// What the list does not say, because nothing where it came from says it. One sentence each.
    pub unknown: Vec<String>,
    /// The file that has it.
    pub file: PathBuf,
    /// Whether it is saved among the lists of this machine, so that the commands take its name.
    pub saved: bool,
    /// The list, as the file holds it.
    pub text: String,
}

/// A list that came in, before it is written.
struct Found {
    layer: Layer,
    whole: Stack,
    profile: Option<String>,
    unknown: Vec<String>,
}

fn refused(why: &impl ToString) -> Failure {
    Failure::refused(why.to_string())
}

/// The list in `file`.
fn from_file(
    library: &Library,
    file: &Path,
    request: &ImportListRequest,
) -> Result<Found, Failure> {
    if request.profile.is_some() || request.based_on.is_some() {
        return Err(Failure::refused(
            "a Profile and a list to be based on belong to --from-mo2. A list in a file says itself what it is based on",
        ));
    }
    let mut layer = read_layer(file).map_err(|error| refused(&error))?;
    layer.id = request.id.clone().unwrap_or(layer.id);
    layer.name = request.name.clone().unwrap_or(layer.name);
    let whole = library.whole(&layer).map_err(|error| refused(&error))?;
    Ok(Found {
        layer,
        whole,
        profile: None,
        unknown: Vec::new(),
    })
}

/// The Profile of the Mod Organizer 2 instance in `folder` that `request` names.
fn from_mo2(
    library: &Library,
    folder: &Path,
    request: &ImportListRequest,
) -> Result<Found, Failure> {
    let read = read_profile(folder, request.profile.as_deref());
    let read = read.map_err(|error| failure_of(&error))?;
    let game = match read.game {
        Some(game) => Game::of(game),
        None if read.game_name.is_empty() => Game::Fnv,
        None => {
            let known = Game::ALL.map(|game| game.values().name).join(" and ");
            return Err(Failure::refused(format!(
                "the Mod Organizer 2 instance is for `{}`, and a mod list can only be for {known}",
                read.game_name
            )));
        }
    };
    let options = ExportOptions {
        profile: Some(read.profile.clone()),
        id: request.id.clone(),
        name: request.name.clone(),
        game,
        target: if read.both_games {
            Target::Ttw
        } else {
            Target::Vanilla
        },
    };
    let files = ProfileFiles {
        mods: &read.mods,
        profiles: &read.profiles,
        meta: &|folder| meta_of(&read, folder),
    };
    let mut list = export_profile(&files, &options).map_err(|error| refused(&error))?;
    list.description = Some(format!(
        "From the Profile `{}` of Mod Organizer 2: {}.",
        read.profile,
        crate::instance::plural(list.mods.len(), "mod")
    ));
    // The list below can know more about a Mod than Mod Organizer 2 does.
    let folders = list.mods.iter().map(|entry| entry.name.clone());
    let folders: BTreeMap<String, String> = folders
        .map(|name| (name.to_ascii_lowercase(), name))
        .collect();
    let layer = match &request.based_on {
        None => Layer::from(list),
        Some(name) => {
            let base = library.stack(name).map_err(|error| refused(&error))?;
            let (of_list, here) = (base.list.game.values(), game.values());
            if of_list.game != here.game {
                return Err(Failure::refused(format!(
                    "the list `{name}` is for {}, and this Profile is one of {}",
                    of_list.name, here.name
                )));
            }
            let why = format!("the Profile `{}` does not have it", read.profile);
            let layer = on_top_of(&base, list, &why);
            another_id(&base, &layer.id).map_err(Failure::refused)?;
            layer
        }
    };
    let whole = library.whole(&layer).map_err(|error| refused(&error))?;
    Ok(Found {
        unknown: unknown(&whole.list, &folders, &read),
        whole,
        layer,
        profile: Some(read.profile),
    })
}

/// What Mod Organizer 2 wrote down about the Mod in `folder`.
fn meta_of(read: &Mo2ProfileRead, folder: &Path) -> Meta {
    let name = folder.file_name().map(|name| name.to_string_lossy());
    let mut metas = read.metas.iter();
    let meta = metas.find(|(of, _)| {
        name.as_ref()
            .is_some_and(|name| name.eq_ignore_ascii_case(of))
    });
    let Some((_, meta)) = meta else {
        return Meta::default();
    };
    let of_nexus = |place: &String| place.is_empty() || place.eq_ignore_ascii_case("nexus");
    let mod_id = meta
        .modid
        .filter(|_| meta.repository.as_ref().is_none_or(of_nexus));
    // A Mod that was made from several files is none of them.
    let file = match meta.installed_files.as_slice() {
        [only] if Some(only.modid) == mod_id => Some(only.fileid),
        _ => None,
    };
    Meta {
        game: meta.game_name.clone(),
        mod_id,
        file,
        archive: meta.installation_file.clone(),
        version: meta.version.clone(),
    }
}

/// What `list` does not say of the Mods in `folders`, because nothing in the Mod Organizer 2 instance says it. `folders` are
/// the names of the folders by the same names in lower case.
fn unknown(
    list: &ModList,
    folders: &BTreeMap<String, String>,
    read: &Mo2ProfileRead,
) -> Vec<String> {
    let (mut no_page, mut no_folder, mut no_file) = (Vec::new(), Vec::new(), Vec::new());
    for entry in &list.mods {
        let Some(folder) = folders.get(&entry.name.to_ascii_lowercase()) else {
            continue;
        };
        match &entry.source {
            Source::Manual { .. } if read.mods.join(folder).is_dir() => {
                no_page.push(entry.name.clone());
            }
            Source::Manual { .. } => no_folder.push(entry.name.clone()),
            Source::Nexus {
                file: None,
                uploaded: None,
                ..
            } => no_file.push(entry.name.clone()),
            _ => {}
        }
    }
    // What is said of one Mod, and what is said of several.
    let named = |names: &[String], of_one: &str, of_several: &str| {
        (!names.is_empty()).then(|| {
            let says = if names.len() == 1 { of_one } else { of_several };
            format!(
                "{} {says}: {}",
                crate::instance::plural(names.len(), "mod"),
                some_of(names)
            )
        })
    };
    let mut lines = Vec::new();
    if read.game_name.is_empty() {
        lines.push(format!(
            "Mod Organizer 2 does not say which game it is for, so the list is one for {}",
            list.game.values().name
        ));
    }
    lines.extend(named(
        &no_page,
        "has no page at Nexus Mods in Mod Organizer 2, so you have to find it yourself",
        "have no page at Nexus Mods in Mod Organizer 2, so you have to find them yourself",
    ));
    lines.extend(named(
        &no_folder,
        "is on the list of the Profile and has no folder, so nothing says where it came from",
        "are on the list of the Profile and have no folder, so nothing says where they came from",
    ));
    lines.extend(named(
        &no_file,
        "has a page but no exact file: the page can have several files",
        "have a page but no exact file: a page can have several files",
    ));
    lines.extend(named(
        &read.unmanaged,
        "is not managed by Mod Organizer 2, such as an add-on of the game, and is not in the list",
        "are not managed by Mod Organizer 2, such as the add-ons of the game, and are not in the list",
    ));
    if read.overwrite {
        lines.push(
            "the overwrite folder has files that belong to no mod, and they are not in the list"
                .to_owned(),
        );
    }
    lines.extend(read.issues.iter().map(|issue| {
        format!("a folder of the settings of Mod Organizer 2 is not one of this machine: {issue}")
    }));
    lines.push(
        "the list has no Load order and not what you answered to the installers: Raul sorts the plugins, and asks the \
         installers again"
            .to_owned(),
    );
    lines
}

/// The list that `request` names, and the file that it goes to. It writes nothing.
fn plan(library: &Library, request: &ImportListRequest) -> Result<ListImported, Failure> {
    let found = match (&request.file, &request.from_mo2) {
        (Some(file), None) => from_file(library, file, request)?,
        (None, Some(folder)) => from_mo2(library, folder, request)?,
        _ => {
            return Err(Failure::refused(
                "say what comes in: a file with a list, or --from-mo2 with the folder of a Mod Organizer 2 instance",
            ));
        }
    };
    let Found {
        layer,
        whole,
        profile,
        unknown,
    } = found;
    let place = library.file_for(&layer.id);
    let place =
        place.map_err(|error| Failure::refused(format!("{error}; --id gives it another name")))?;
    let text = layer.to_toml().map_err(Failure::internal)?;
    // What is written is read again by every command, so it has to pass.
    Layer::parse(&text).map_err(|error| refused(&error))?;
    let taken = whole.layers.last().map(|own| own.removes.iter());
    let taken = taken.into_iter().flatten().map(|out| out.name.clone());
    Ok(ListImported {
        takes_out: taken.collect(),
        id: layer.id,
        name: layer.name,
        profile,
        based_on: layer.based_on,
        mods: whole.list.mods.len(),
        unknown,
        saved: request.output.is_none(),
        file: request.output.clone().unwrap_or(place),
        text,
    })
}

impl ListImported {
    /// What the list is, in a few words, with `place` for where it goes.
    fn is(&self, place: &str) -> String {
        let from = match &self.profile {
            Some(profile) => format!("the Profile `{profile}` of Mod Organizer 2"),
            None => format!("`{}`", self.name),
        };
        let on = match self.based_on.as_slice() {
            [] => String::new(),
            lists => format!(", based on {}", lists.join(" and ")),
        };
        let out = match self.takes_out.as_slice() {
            [] => String::new(),
            out => format!(
                ". It takes out {}: {}",
                crate::instance::plural(out.len(), "mod"),
                some_of(out)
            ),
        };
        format!(
            "{from} as the list `{}` with {}{on}{place}{out}",
            self.id,
            crate::instance::plural(self.mods, "mod")
        )
    }

    /// The lines of the plan.
    fn changes(&self) -> Vec<String> {
        let is_there = self.file.exists();
        let first = if self.saved {
            let there = ", in the place of the list that has this name";
            format!("save {}", self.is(if is_there { there } else { "" }))
        } else {
            let to = format!(", to {}", self.file.display());
            let there = ", in the place of the file that is there";
            format!(
                "write {}",
                self.is(&(to + if is_there { there } else { "" }))
            )
        };
        std::iter::once(first)
            .chain(self.unknown.iter().cloned())
            .collect()
    }
}

fn text(done: &ListImported) -> String {
    let mut lines = vec![if done.saved {
        format!("saved {}", done.is(""))
    } else {
        format!(
            "wrote {}",
            done.is(&format!(", to {}", done.file.display()))
        )
    }];
    lines.extend(done.unknown.iter().cloned());
    if done.saved {
        lines.push(format!(
            "`raul modlist show {id}` shows it, and `raul modlist install {id}` installs it",
            id = done.id
        ));
    }
    lines.join("\n")
}

/// Writes the list.
fn write(library: &Library, done: &ListImported) -> Result<(), Failure> {
    let written = if done.saved {
        library.save_text(&done.id, &done.text).map(|_| ())
    } else {
        write_text(&done.file, &done.text)
    };
    written.map_err(|error| Failure::failed(error.to_string()))
}

/// `modlist import`.
pub(super) fn import(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ImportListRequest, ListImported>(
        &["modlist", "import"],
        "Bring in a mod list from a file or from Mod Organizer 2.",
        "Reads a list that another person wrote with `raul modlist export`, or a Profile of Mod Organizer 2, and saves it \
         among the lists of this machine, so that the other `raul modlist` commands take its name. No Instance is made, no \
         mod is copied, and Mod Organizer 2 is only read. The answer names what the list could not find out, such as the \
         mods without a page. With --based-on the list holds only what the Profile has otherwise than that one. With \
         --output it goes to a file. The command shows what it would do and asks first; --yes does not ask and --dry-run \
         only shows.",
        PAGE,
    )
    .positional("file")
    .path_param("file")
    .path_param("from_mo2")
    .path_param("output")
    .faces(WITH_PATHS)
    .changes(true)
    .finish()?;
    let (planning, saving) = (env.clone(), env.clone());
    Ok(Arc::new(ChangingEntry::new(
        spec,
        move |request: &ImportListRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            Outcome::from_result(plan(&library(&planning), request).map(|data| Planned {
                changes: data.changes(),
                data,
            }))
        },
        move |_: ImportListRequest,
              plan: ListImported,
              _: &mut dyn ProgressSink,
              _: &CancelToken| {
            Outcome::from_result(write(&library(&saving), &plan).map(|()| plan))
        },
        text,
        clean,
    )))
}
