// SPDX-License-Identifier: GPL-3.0-only

//! Tale of Two Wastelands: `raul ttw`.

pub(crate) mod install;
mod package;
pub(crate) mod verify;

use std::path::{Path, PathBuf};

use nvbase_jobs::{CancelToken, Failure, NoProgress, Outcome};
use nvplay_install::{FindRequest, Game, find_installs};
use raul_drivers::ttw::package::{Package, inspect as package_at};
use raul_job::SpecError;
use ttwright_api::InstallError;
use ttwright_api::package::Inspected;
use ttwright_contract::{ErrorCode, VersionSupport};

use crate::env::Env;
use crate::family::Family;

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(&["ttw"], "Install and check Tale of Two Wastelands.")
        .job(install::install(env)?)
        .job(package::inspect()?)
        .job(package::extract()?)
        .job(verify::verify(env.clone())?))
}

/// The copy of `game` that the settings name, or else the one copy in the usual places of this machine. `option` is what
/// a person names another one with.
///
/// # Errors
/// A refusal when there is none, or more than one: the job does not choose.
pub(crate) fn only_copy(env: &Env, game: Game, option: &str) -> Result<PathBuf, Failure> {
    let name = game_name(game);
    let copies = |known: &[PathBuf], places| match find_installs(
        &FindRequest::default(),
        known,
        places,
        &mut NoProgress,
        &CancelToken::new(),
    ) {
        Outcome::Completed(found) => found
            .installs
            .into_iter()
            .filter(|install| install.game == game)
            .map(|install| install.root)
            .collect::<Vec<_>>(),
        // There is nowhere to look.
        Outcome::Cancelled | Outcome::Failed(_) => Vec::new(),
    };
    let mut found = copies(&env.known_game_folders, None);
    if found.is_empty() {
        found = copies(&[], env.places.as_ref());
    }
    match (found.pop(), found.len()) {
        (Some(only), 0) => Ok(only),
        (Some(_), others) => Err(Failure::refused(format!(
            "there are {} copies of {name}; name one with {option} (`raul game find` lists them)",
            others + 1
        ))),
        (None, _) => Err(Failure::refused(format!(
            "no copy of {name} was found; name its folder with {option}"
        ))),
    }
}

/// The name of `game` for a person.
fn game_name(game: Game) -> &'static str {
    match game {
        Game::NewVegas => "Fallout: New Vegas",
        Game::Fallout3 => "Fallout 3",
    }
}

/// The name of the file or the folder at `path`, for a sentence.
fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// The failure of a job for an error of `ttwright`: what is damaged fails a check, everything else is a refusal.
fn failure_of(error: &InstallError) -> Failure {
    match error.code {
        ErrorCode::MpiInvalid | ErrorCode::ManifestInvalid | ErrorCode::ManifestMissing => {
            Failure::new(nvbase_jobs::FailureKind::Corrupt, &error.message)
        }
        ErrorCode::Io => Failure::failed(&error.message),
        _ => Failure::refused(&error.message),
    }
}

/// What the package at `path` says about itself. The download that a package comes in is told apart: it has to be
/// unpacked to be read. `locations` are the folders and archives given for what it asks for by name.
///
/// # Errors
/// A refusal for something else than a package, and a failed check for a damaged one.
fn inspected(path: &Path, locations: &[String]) -> Result<Inspected, Failure> {
    if !path.is_dir()
        && let Package::Archive { entry, .. } =
            package_at(path).map_err(|why| Failure::refused(why.to_string()))?
    {
        return Err(Failure::refused(format!(
            "{} is the download that holds the package `{entry}`; unpack it to look into the package. `raul ttw \
             install` takes the download as it is",
            name_of(path)
        )));
    }
    raul_drivers::ttw::inspect(path, locations).map_err(|error| failure_of(&error))
}

/// Why Raul does not install the package: its version, or a feature.
fn why_not(package: &Inspected) -> Vec<String> {
    let mut found = Vec::new();
    if let VersionSupport::Unsupported(version) = &package.support {
        let supported = ttwright_contract::TTW_VERSIONS.join(", ");
        found.push(format!(
            "version {version} is not one that Raul installs (it installs {supported})"
        ));
    }
    found.extend(
        package
            .needs
            .as_ref()
            .err()
            .map(|error| error.message.clone()),
    );
    found
}

#[cfg(test)]
mod tests;
