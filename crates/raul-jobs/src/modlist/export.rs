// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist export`: a Profile as a Mod list.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{Event, Outcome as Ended};
use nvmod_api::picks::{self, Target};
use nvmod_api::{ErrorKind, JobError, Outcome};
use nvmod_instance::is_new_vegas;
use raul_drivers::ttw::MOD_NAME;
use raul_job::{Job, JobSpec, Planned, SpecError};
use raul_modlist::difference::on_top_of;
use raul_modlist::installed::add_choices;
use raul_modlist::layer::Layer;
use raul_modlist::library::write_text;
use raul_modlist::picks::export_picks;
use raul_modlist::stack::Stack;
use raul_modlist::{ExportOptions, Game, ModEntry, Source, Target as BaseGame, export_modlist};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{PAGE, done, fits_the_game, library, mods_of, refused};
use crate::env::{Env, KnownInstance};
use crate::instance::{Ran, WITH_PATHS, clean, game_of_instance, names_instance};
use crate::nvmod::carry;
use crate::on_instance::on_instance;
use crate::packages::some_of;

/// What `modlist export` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ExportRequest {
    /// The file to write. Without it, the command prints the list.
    pub output: Option<PathBuf>,
    /// The name that the commands take: small letters, digits and `-`. Without it, it is made from the name of the
    /// Profile.
    pub id: Option<String>,
    /// The name for a person. Without it, the name of the Profile.
    pub name: Option<String>,
    /// The name of a list that the Profile was installed from. The new list keeps what it says about the choices of
    /// installers.
    pub notes: Option<String>,
    /// The name of a list that the new one is based on. The new list then only holds what the Profile has otherwise: the Mods
    /// that it adds, those that it does not have, and what is changed.
    pub based_on: Option<String>,
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

names_instance!(ExportRequest);

/// A Profile as a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Exported {
    /// The Profile.
    pub profile: String,
    /// The name of the list.
    pub id: String,
    /// The list that it is based on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub based_on: Option<String>,
    /// The Mods of that list that the new one takes out, because the Profile does not have them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub takes_out: Vec<String>,
    /// How many Mods it names. In a list that is based on another one, those that it adds or changes.
    pub mods: usize,
    /// How many picks it has: a group of files, and the Mod of the list that wins it.
    pub picks: usize,
    /// The Mods that a person has to find, because nothing in the Instance says where they came from.
    pub by_hand: Vec<String>,
    /// The Mods whose installer was answered and whose answers cannot be read. The list has no answers for them.
    pub damaged: Vec<String>,
    /// The file that was written.
    pub written: Option<PathBuf>,
    /// The list, as the file holds it.
    pub text: String,
}

fn exported(
    env: &Env,
    instance: &KnownInstance,
    request: &ExportRequest,
    progress: &mut dyn nvmod_api::Progress,
    cancel: &nvbase_jobs::CancelToken,
) -> Ran<Exported> {
    let folder = &instance.folder;
    let named = |name: &Option<String>| {
        let stack = name.as_deref().map(|name| library(env).stack(name));
        let stack = stack
            .transpose()
            .map_err(|error| refused(error.to_string()))?;
        if let Some(stack) = &stack {
            fits_the_game(&stack.list, folder)?;
        }
        Ok::<_, JobError>(stack)
    };
    let base = named(&request.based_on)?;
    // The answers of a list that it is based on keep what that one says of them.
    let notes = named(&request.notes)?.or_else(|| base.clone());
    let rows = done!(mods_of(
        folder,
        request.profile.as_deref(),
        progress,
        cancel
    )?);
    let game = game_of_instance(instance);
    // It is played in New Vegas, so a Mod of that name in another game is not it.
    let ttw = is_new_vegas(&game)
        && rows
            .mods
            .iter()
            .any(|mods| mods.row.name == MOD_NAME && mods.row.state == "enabled");
    let options = ExportOptions {
        profile: Some(rows.profile.clone()),
        id: request.id.clone(),
        name: request.name.clone(),
        game: Game::of(game),
        target: if ttw {
            BaseGame::Ttw
        } else {
            BaseGame::Vanilla
        },
    };
    let mut list = export_modlist(folder, &options).map_err(|error| refused(error.to_string()))?;
    let damaged = add_choices(&mut list, folder, notes.as_ref().map(|notes| &notes.list));
    let picks = picks::now(&Target {
        instance: folder.clone(),
        profile: Some(rows.profile.clone()),
    })?;
    export_picks(&mut list, &picks.picks).map_err(|why| {
        refused(format!(
            "the picks of the Profile do not fit its Mods: {why}. `raul picks list` shows them, and `raul picks clear` \
             takes one away"
        ))
    })?;
    let whole = list.to_toml();
    let list = match &base {
        Some(base) => {
            let why = format!("the Profile `{}` does not have it", rows.profile);
            on_top_of(base, list, &why)
        }
        None => Layer::from(list),
    };
    if let Some(base) = &base {
        another_id(base, &list.id).map_err(refused)?;
        // The list has to work together with the one that it is based on.
        library(env).whole(&list).map_err(|error| {
            refused(format!(
                "this Profile does not go on `{}`: {error}",
                base.list.id
            ))
        })?;
    }
    let by_hand = list.mods.iter().map(|entry| &entry.item);
    let by_hand = by_hand.filter(|entry| matches!(entry.source, Source::Manual { .. }));
    Ok(Outcome::Done(Exported {
        profile: rows.profile,
        by_hand: by_hand.map(|entry| entry.name.clone()).collect(),
        damaged,
        written: request.output.clone(),
        text: match &base {
            Some(_) => list.to_toml(),
            None => whole,
        }
        .map_err(|why| JobError::new(ErrorKind::Internal, "modlist.export", why))?,
        takes_out: takes_out(base.as_ref(), &list),
        based_on: request.based_on.clone(),
        mods: list.mods.len() + list.overrides.len(),
        picks: list.picks.len(),
        id: list.id,
    }))
}

/// Why a list on top of `base` cannot have the id `id`: a list that it is based on has it.
pub(super) fn another_id(base: &Stack, id: &str) -> Result<(), String> {
    if base.layers.iter().any(|below| below.id == id) {
        return Err(format!(
            "the new list would be called `{id}`, and so is a list that it is based on; --id gives it another name"
        ));
    }
    Ok(())
}

/// The names of the Mods of `base` that `list` takes out.
fn takes_out(base: Option<&Stack>, list: &Layer) -> Vec<String> {
    let mods = base.map_or(&[][..], |base| &base.list.mods);
    let is_out = |entry: &&ModEntry| list.removes.iter().any(|out| out.mod_id == entry.id);
    let out = mods.iter().filter(is_out);
    out.map(|entry| entry.name.clone()).collect()
}

impl Exported {
    /// What the list holds, in a few words.
    fn holds(&self) -> String {
        let mods = match &self.based_on {
            Some(base) => format!(
                "{} that `{base}` has not or has otherwise",
                crate::instance::plural(self.mods, "Mod")
            ),
            None => crate::instance::plural(self.mods, "Mod"),
        };
        match self.picks {
            0 => mods,
            picks => format!(
                "{mods} and {} of a group of files",
                crate::instance::plural(picks, "pick")
            ),
        }
    }
}

/// What a person has to know when the list takes Mods out.
fn out_note(data: &Exported) -> Option<String> {
    let base = data.based_on.as_ref()?;
    (!data.takes_out.is_empty()).then(|| {
        format!(
            "it takes out {} of `{base}` that the Profile does not have: {}",
            crate::instance::plural(data.takes_out.len(), "Mod"),
            some_of(&data.takes_out)
        )
    })
}

/// What a person has to know when the answers of some Mods cannot be read.
fn damaged_note(mods: &[String]) -> Option<String> {
    (!mods.is_empty()).then(|| {
        format!(
            "the saved answers of these installers cannot be read, so the list has none for them: {}",
            mods.join(", ")
        )
    })
}

fn text(done: &Exported) -> String {
    let Some(file) = &done.written else {
        return done.text.trim_end().to_owned();
    };
    let mut lines = vec![format!(
        "wrote the Profile `{}` as the list `{}` with {} to {}",
        done.profile,
        done.id,
        done.holds(),
        file.display()
    )];
    if !done.by_hand.is_empty() {
        lines.push(format!(
            "nothing in the Instance says where these came from, so the list cannot either: {}",
            done.by_hand.join(", ")
        ));
    }
    lines.extend(out_note(done));
    lines.extend(damaged_note(&done.damaged));
    lines.join("\n")
}

/// `modlist export`.
pub(super) fn export(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ExportRequest, Exported>(
        &["modlist", "export"],
        "Write a Profile as a Mod list.",
        "Writes the Mods of a Profile as a list that another person can install: their order, whether they are on, where \
         each one came from, what its installer was answered, and which of them is picked to win a group of files. The \
         list holds names, numbers and pages, and no file of a Mod. With --based-on it holds only what the Profile has \
         otherwise than that list, which stays as it is. Without --output it prints the list. The Instance is only read. When the file is there already, the \
         command says so and asks first; --yes does not ask and --dry-run only shows.",
        PAGE,
    )
    .path_param("output")
    .param_faces("output", WITH_PATHS)
    .changes(true)
    .finish()?;
    let planning = env.clone();
    on_instance(
        env,
        spec,
        move |instance, request: &ExportRequest, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| exported(&planning, instance, request, progress, cancel),
                |data| Planned {
                    changes: data
                        .written
                        .iter()
                        .flat_map(|file| {
                            let there = if file.exists() {
                                ", in the place of the file that is there"
                            } else {
                                ""
                            };
                            let write = format!(
                                "write the Profile `{}` as the list `{}` with {} to {}{there}{}",
                                data.profile,
                                data.id,
                                data.holds(),
                                file.display(),
                                damaged_note(&data.damaged)
                                    .map_or_else(String::new, |note| format!("; {note}"))
                            );
                            std::iter::once(write).chain(out_note(&data))
                        })
                        .collect(),
                    data,
                },
            )
        },
        |_, _: ExportRequest, data: Exported, progress, _| {
            if let (Some(note), None) = (damaged_note(&data.damaged), &data.written) {
                // The text is the list and nothing else, so this goes beside it.
                progress.report(&Event::new(note, 0, 0));
            }
            let written = data
                .written
                .iter()
                .try_for_each(|file| write_text(file, &data.text));
            Ended::from_result(
                written
                    .map(|()| data)
                    .map_err(|error| nvbase_jobs::Failure::failed(error.to_string())),
            )
        },
        text,
        clean,
    )
}
