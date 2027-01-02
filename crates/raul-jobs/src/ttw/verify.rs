// SPDX-License-Identifier: GPL-3.0-only

//! Whether the game copies can be used, and whether an install stopped halfway: `raul ttw verify`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvplay_install::Game;
use raul_drivers::ttw::Target;
use raul_job::{Entry, Face, Faces, Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ttwright_api::{GameKind, missing_game_files};

use super::{game_name, only_copy};
use crate::env::{Env, KnownInstance};

/// What `ttw verify` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub(super) struct VerifyRequest {
    /// The name of the Instance to look at. Without it, the current Instance, if there is one.
    pub instance: Option<String>,
    /// Look for an install that stopped in this folder, instead of in an Instance.
    pub folder: Option<PathBuf>,
    /// The Fallout 3 folder. Without it, the copy that the settings name, or the only one of this machine.
    pub fallout3: Option<PathBuf>,
    /// The Fallout: New Vegas folder. Without it, the game of the Instance, or else as for Fallout 3.
    pub new_vegas: Option<PathBuf>,
}

/// A game copy that was looked at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(super) struct GameCopy {
    /// Which game it is.
    pub game: String,
    /// Its folder. None when no copy could be chosen.
    pub folder: Option<PathBuf>,
    /// What is wrong with it: one line for each missing file, or why no copy was chosen. Empty when nothing is.
    pub problems: Vec<String>,
}

/// An install that stopped before its end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct Unfinished {
    /// The Instance it is in. None for an install into a folder.
    pub instance: Option<String>,
    /// The folder it is in. None for an install into an Instance.
    pub folder: Option<PathBuf>,
    /// How many files it made.
    pub files: u64,
    /// How many archives it made.
    pub archives: u64,
    /// Why it stopped, when it could still say so.
    pub reason: Vec<String>,
}

impl Unfinished {
    /// Where it is, for a sentence.
    fn place(&self) -> String {
        match (&self.instance, &self.folder) {
            (_, Some(folder)) => folder.display().to_string(),
            (name, None) => format!("the Instance `{}`", name.as_deref().unwrap_or_default()),
        }
    }
}

/// Where an install puts its files: an Instance with its name, or a folder.
pub(crate) struct Place {
    pub instance: Option<String>,
    pub target: Target,
}

impl Place {
    /// The Instance, with the Profile that is named.
    pub fn of(instance: &KnownInstance, profile: Option<&str>) -> Self {
        Self {
            instance: Some(instance.name.clone()),
            target: Target::Instance {
                folder: instance.folder.clone(),
                profile: profile.map(str::to_owned),
            },
        }
    }

    /// The folder, from the root of the disk, so that it means the same later.
    ///
    /// # Errors
    /// The path is empty.
    pub fn folder(folder: &Path) -> Result<Self, Failure> {
        let folder = std::path::absolute(folder)
            .map_err(|why| Failure::invalid(format!("a path cannot be used: {why}")))?;
        Ok(Self {
            instance: None,
            target: Target::Folder(folder),
        })
    }
}

/// What `ttw verify` found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(super) struct VerifyOutcome {
    /// The two games that the package is made of.
    pub games: Vec<GameCopy>,
    /// The install that stopped, if there is one.
    pub unfinished: Option<Unfinished>,
}

fn copy(game: Game, folder: Result<PathBuf, Failure>) -> GameCopy {
    let kind = match game {
        Game::NewVegas => GameKind::FalloutNewVegas,
        Game::Fallout3 => GameKind::Fallout3,
    };
    let (folder, problems) = match folder {
        Ok(folder) => {
            let missing = missing_game_files(kind, &folder)
                .into_iter()
                .map(|file| format!("{file} is missing"))
                .collect();
            (Some(folder), missing)
        }
        Err(why) => (None, vec![why.summary]),
    };
    GameCopy {
        game: game_name(game).to_owned(),
        folder,
        problems,
    }
}

/// The install that stopped in `place`.
pub(crate) fn unfinished(place: &Place) -> Option<Unfinished> {
    raul_drivers::ttw::unfinished(&place.target).map(|found| Unfinished {
        instance: place.instance.clone(),
        folder: match &place.target {
            Target::Folder(folder) => Some(folder.clone()),
            Target::Instance { .. } => None,
        },
        files: found.assets.done,
        archives: found.archives.done,
        reason: found.messages,
    })
}

fn look(env: &Env, request: VerifyRequest) -> Result<VerifyOutcome, Failure> {
    if request.folder.is_some() && request.instance.is_some() {
        return Err(Failure::invalid(NOT_BOTH));
    }
    // The games can be checked before there is an Instance.
    let instance = match env.resolve_instance(request.instance.as_deref()) {
        Ok(instance) => request.folder.is_none().then_some(instance),
        Err(why) if request.instance.is_some() => return Err(why),
        Err(_) => None,
    };
    let place = match &request.folder {
        Some(folder) => Some(Place::folder(folder)?),
        None => instance.map(|known| Place::of(known, None)),
    };
    let base = || instance.and_then(|known| raul_drivers::ttw::base_of(&known.folder));
    let fallout3 = request
        .fallout3
        .map_or_else(|| only_copy(env, Game::Fallout3, "--fallout3"), Ok);
    let new_vegas = request
        .new_vegas
        .or_else(base)
        .map_or_else(|| only_copy(env, Game::NewVegas, "--new-vegas"), Ok);
    Ok(VerifyOutcome {
        games: vec![
            copy(Game::Fallout3, fallout3),
            copy(Game::NewVegas, new_vegas),
        ],
        unfinished: place.as_ref().and_then(unfinished),
    })
}

fn text(found: &VerifyOutcome) -> String {
    let mut lines = Vec::new();
    for copy in &found.games {
        let folder = copy
            .folder
            .as_ref()
            .map_or_else(|| "-".to_owned(), |folder| folder.display().to_string());
        if copy.problems.is_empty() {
            lines.push(format!("{}\t{folder}\tits main files are there", copy.game));
        }
        for problem in &copy.problems {
            lines.push(format!("{}\t{folder}\t{problem}", copy.game));
        }
    }
    if let Some(stopped) = &found.unfinished {
        lines.push(format!(
            "an install in {} stopped after {} and {}; {} goes on with it",
            stopped.place(),
            crate::instance::plural(stopped.files, "file"),
            crate::instance::plural(stopped.archives, "archive"),
            if stopped.folder.is_some() {
                "`raul ttw install` with `--folder` and `--resume`"
            } else {
                "`raul ttw install --resume`"
            }
        ));
        lines.extend(stopped.reason.iter().map(|why| format!("  {why}")));
    }
    lines.join("\n")
}

fn verdict(found: &VerifyOutcome) -> Verdict {
    if found.unfinished.is_none() && found.games.iter().all(|copy| copy.problems.is_empty()) {
        Verdict::Clean
    } else {
        Verdict::Unverified
    }
}

/// Where an install goes is said once.
pub(super) const NOT_BOTH: &str = "name an Instance or a folder with `--folder`, not both";

const HELP: &str = "Looks whether Tale of Two Wastelands can be installed: the copies of Fallout 3 and of Fallout: New \
Vegas have their main files, and no earlier install stopped halfway in the Instance, or in --folder. It reads only names, so it says \
nothing about files that are damaged or changed; the package checks those itself, before it installs anything. The \
exit code is 0 when all of it is well, 3 when it is not, and 2 when the Instance is not known.";

/// `ttw verify`: the game copies, and an install that stopped.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub(super) fn verify(env: Env) -> Result<Arc<dyn Job>, SpecError> {
    let people = Faces::only(Face::Cli).with(Face::Window);
    let spec = JobSpec::of::<VerifyRequest, VerifyOutcome>(
        &["ttw", "verify"],
        "Check the game copies, and whether an install stopped halfway.",
        HELP,
        "ttw-install",
    )
    .path_param("folder")
    .path_param("fallout3")
    .path_param("new_vegas")
    .param_faces("folder", people)
    .param_faces("fallout3", people)
    .param_faces("new_vegas", people)
    .report(true)
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        move |request: VerifyRequest, _: &mut dyn ProgressSink, _: &CancelToken| match look(
            &env, request,
        ) {
            Ok(found) => Outcome::Completed(found),
            Err(failure) => Outcome::Failed(failure),
        },
        text,
        verdict,
    )))
}
