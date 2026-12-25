// SPDX-License-Identifier: GPL-3.0-only

//! Whether the game copies can be used, and whether an install stopped halfway: `raul ttw verify`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvplay_install::Game;
use raul_job::{Entry, Face, Faces, Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ttwright_api::{GameKind, missing_game_files};

use super::{game_name, only_copy};
use crate::env::Env;

/// What `ttw verify` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub(super) struct VerifyRequest {
    /// The name of the Instance to look at. Without it, the current Instance, if there is one.
    pub instance: Option<String>,
    /// The Fallout 3 folder. Without it, the one copy that this machine has.
    pub fallout3: Option<PathBuf>,
    /// The Fallout: New Vegas folder. Without it, the game of the Instance, or the one copy that this machine has.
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
pub(super) struct Unfinished {
    /// The Instance it is in.
    pub instance: String,
    /// How many files it made.
    pub files: u64,
    /// How many archives it made.
    pub archives: u64,
    /// Why it stopped, when it could still say so.
    pub reason: Vec<String>,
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

/// The install that stopped in the Instance `name` in `folder`.
pub(super) fn unfinished(name: &str, folder: &Path) -> Option<Unfinished> {
    raul_drivers::ttw::unfinished(folder).map(|found| Unfinished {
        instance: name.to_owned(),
        files: found.assets.done,
        archives: found.archives.done,
        reason: found.messages,
    })
}

fn look(env: &Env, request: VerifyRequest) -> Result<VerifyOutcome, Failure> {
    // The games can be checked before there is an Instance.
    let instance = match env.resolve_instance(request.instance.as_deref()) {
        Ok(instance) => Some(instance),
        Err(why) if request.instance.is_some() => return Err(why),
        Err(_) => None,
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
        unfinished: instance.and_then(|known| unfinished(&known.name, &known.folder)),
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
            "an install in the Instance `{}` stopped after {} files and {} archives; `raul ttw install --resume` goes \
             on with it",
            stopped.instance, stopped.files, stopped.archives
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

const HELP: &str = "Looks whether Tale of Two Wastelands can be installed: the copies of Fallout 3 and of Fallout: New \
Vegas have their main files, and no earlier install stopped halfway in the Instance. It reads only names, so it says \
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
    .path_param("fallout3")
    .path_param("new_vegas")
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
