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
use raul_modlist::installed::add_choices;
use raul_modlist::library::write_text;
use raul_modlist::picks::export_picks;
use raul_modlist::{ExportOptions, Game, Target as BaseGame, export_modlist};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{PAGE, done, fits_the_game, library, mods_of, refused};
use crate::env::{Env, KnownInstance};
use crate::instance::{Ran, WITH_PATHS, clean, game_of_instance, names_instance};
use crate::nvmod::carry;
use crate::on_instance::on_instance;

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
    /// How many Mods it names.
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
    let notes = request.notes.as_deref().map(|name| library(env).get(name));
    let notes = notes
        .transpose()
        .map_err(|error| refused(error.to_string()))?;
    let folder = &instance.folder;
    if let Some(notes) = &notes {
        fits_the_game(notes, folder)?;
    }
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
    let damaged = add_choices(&mut list, folder, notes.as_ref());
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
    let by_hand = list
        .mods
        .iter()
        .filter(|entry| matches!(entry.source, raul_modlist::Source::Manual { .. }));
    Ok(Outcome::Done(Exported {
        profile: rows.profile,
        by_hand: by_hand.map(|entry| entry.name.clone()).collect(),
        damaged,
        written: request.output.clone(),
        text: list
            .to_toml()
            .map_err(|why| JobError::new(ErrorKind::Internal, "modlist.export", why))?,
        mods: list.mods.len(),
        picks: list.picks.len(),
        id: list.id,
    }))
}

impl Exported {
    /// What the list holds, in a few words.
    fn holds(&self) -> String {
        match self.picks {
            0 => format!("{} Mods", self.mods),
            picks => format!("{} Mods and {picks} pick(s) of a group of files", self.mods),
        }
    }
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
         list holds names, numbers and pages, and no file of a Mod. Without --output it prints the list. The Instance is only read. When the file is there already, the \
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
                        .map(|file| {
                            let there = if file.exists() {
                                ", in the place of the file that is there"
                            } else {
                                ""
                            };
                            format!(
                                "write the Profile `{}` as the list `{}` with {} to {}{there}{}",
                                data.profile,
                                data.id,
                                data.holds(),
                                file.display(),
                                damaged_note(&data.damaged)
                                    .map_or_else(String::new, |note| format!("; {note}"))
                            )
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
