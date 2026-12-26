// SPDX-License-Identifier: GPL-3.0-only

//! What an engine starts from that reads the folders of the Mods itself: the lists of the launch plan of
//! `nvplay-contract`, worked out from a Profile. No Staging tree is built for it and nothing is written.
//!
//! Every list is lowest priority first, as the contract wants it: a later entry wins over an earlier one.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use nvmod_conflicts::{ConflictError, Kind, Layer};
use nvmod_instance::{NvmodInstance, find_ci};
use nvmod_plugins::PluginsError;
use nvmod_profile::Settings;
use std::path::{Path, PathBuf};

const PARTS: &str = "run.launch-parts";

/// The INI with the defaults of the game, in its own folder.
const DEFAULT_INI: &str = "Fallout_default.ini";

/// The INIs of the game in a Profile or in `My Games`, the weakest first. The other two that a Profile holds belong
/// to the editor.
const GAME_INIS: [&str; 3] = ["fallout.ini", "falloutprefs.ini", "falloutcustom.ini"];

/// What [`parts`] needs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartsRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The Profile, `None` for the active or the only one.
    pub profile: Option<String>,
    /// The Wine prefix with the INIs and saves of a Profile that has none of its own, `None` for that of the Instance.
    pub prefix: Option<PathBuf>,
}

/// The lists of a launch plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchParts {
    /// The Profile.
    pub profile: String,
    /// The `Data` folder of the game, then the folder of each enabled Mod.
    pub data_folders: Vec<PathBuf>,
    /// The archives that the game loads.
    pub archives: Vec<PathBuf>,
    /// The active plugins, in Load order.
    pub plugins: Vec<String>,
    /// The active plugins that no enabled Mod and not the game provides. An engine cannot load them.
    pub missing_plugins: Vec<String>,
    /// The INI files of the game that exist.
    pub inis: Vec<PathBuf>,
    /// Where the Profile saves.
    pub saves_folder: PathBuf,
    /// Where new files go.
    pub overwrite_folder: PathBuf,
    /// The picks of asset groups, as the group and the folder of the Mod that wins it, the strongest first. A pick of a
    /// Mod that is not enabled is left out, because its folder is not in the list.
    pub picks: Vec<(String, PathBuf)>,
}

fn refused(why: impl Into<String>) -> JobError {
    JobError::new(ErrorKind::Refused, PARTS, why)
}

/// The folder a layer of the merged view stands for.
fn folder_of(instance: &NvmodInstance, layer: &Layer) -> PathBuf {
    match layer.kind {
        Kind::Overwrite => instance.root.join(nvmod_deploy::OVERWRITE_DIR),
        Kind::Base => find_ci(&instance.config.base, "Data")
            .unwrap_or_else(|| instance.config.base.join("Data")),
        Kind::Mod => instance.mod_dir(&layer.name),
    }
}

/// The archives that the game loads, the weakest first. Of two archives the one that is loaded first wins, which
/// `nvdata-precedence` decides, so this is the load order from its end.
fn archives(instance: &NvmodInstance, profile: &str, layers: &[Layer]) -> Vec<PathBuf> {
    let found: Vec<(&str, &str)> = layers
        .iter()
        .flat_map(|l| l.files.iter().map(|f| (l.name.as_str(), f.as_str())))
        .collect();
    let mut loaded: Vec<PathBuf> = nvmod_conflicts::archives::load_order(instance, profile, &found)
        .into_iter()
        .filter_map(|archive| {
            let layer = layers.iter().find(|l| l.name == archive.provider)?;
            Some(folder_of(instance, layer).join(archive.name))
        })
        .collect();
    loaded.reverse();
    loaded
}

/// Where the INIs of the game are: in the Profile when it keeps its own, else in `My Games` of the prefix. Without a
/// prefix the ones of the Profile are all there is.
fn inis(
    instance: &NvmodInstance,
    profile: &str,
    settings: Settings,
    prefix: Option<&nvmod_profile::Target>,
) -> Vec<PathBuf> {
    let own = instance.profile_dir(profile);
    let folder = match prefix {
        Some(prefix) if !settings.local_settings => prefix.my_games.clone(),
        _ => own,
    };
    find_ci(&instance.config.base, DEFAULT_INI)
        .into_iter()
        .chain(GAME_INIS.iter().filter_map(|name| find_ci(&folder, name)))
        .collect()
}

/// Where the first INI of the game is for a Profile, `Fallout.ini`, which has the settings that belong to no computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameIni {
    /// Where the game reads it in the Wine prefix of the Instance, also when it is not there yet. None without a
    /// prefix.
    pub placed: Option<PathBuf>,
    /// Where it is between two games: in the Profile when it keeps its own INIs, else in the prefix. None when it is in
    /// neither, because there is no prefix yet.
    pub kept: Option<PathBuf>,
    /// The game's own values, `Fallout_default.ini` in its folder.
    pub defaults: Option<PathBuf>,
}

/// Where the `Fallout.ini` of the Profile `profile` is. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, the Profile cannot be chosen, or its switches cannot be
/// read.
pub fn game_ini(instance: &Path, profile: &str) -> Result<GameIni, JobError> {
    let instance = crate::open(instance, false, PARTS)?;
    let profile = crate::profile(&instance, Some(profile), PARTS)?;
    let own = instance.profile_dir(&profile);
    let settings = Settings::read(&own).map_err(refused)?;
    let in_folder = |folder: PathBuf| {
        let there = find_ci(&folder, GAME_INIS[0]);
        there.unwrap_or_else(|| folder.join("Fallout.ini"))
    };
    let prefix =
        nvmod_profile::Target::from_prefix(&instance.root.join("compatdata"), instance.config.game);
    let placed = prefix.ok().map(|prefix| in_folder(prefix.my_games));
    Ok(GameIni {
        kept: if settings.local_settings {
            Some(in_folder(own))
        } else {
            placed.clone()
        },
        placed,
        defaults: find_ci(&instance.config.base, DEFAULT_INI),
    })
}

/// The lists of the launch plan of a Profile. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, the Profile cannot be chosen, one of its lists cannot be
/// read, the base copy has no `Data` folder, or nothing says where the Profile saves.
pub fn parts(
    request: &PartsRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<LaunchParts>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("plan", "run.launch-parts.reading"));
    let instance = crate::open(&request.instance, false, PARTS)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), PARTS)?;
    let prefix = request
        .prefix
        .clone()
        .unwrap_or_else(|| instance.root.join("compatdata"));
    let prefix = nvmod_profile::Target::from_prefix(&prefix, instance.config.game).ok();
    let settings = Settings::read(&instance.profile_dir(&profile)).map_err(refused)?;
    let location = nvmod_saves::locate(&instance, &profile, prefix.as_ref())
        .map_err(|_| {
            refused(format!(
                "nothing says where the Profile `{profile}` saves: it has no saves of its own, and the Instance has no \
                 Wine prefix yet. Give the Profile its own saves with `raul profile set local-saves on`"
            ))
        })?;
    if find_ci(&instance.config.base, "Data").is_none() {
        return Err(refused(format!(
            "the copy of the game in {} has no `Data` folder",
            instance.config.base.display()
        )));
    }
    let layers = nvmod_conflicts::scan(&instance, &profile, true)
        .map_err(|ConflictError::Refused(why)| refused(why))?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let listed = nvmod_plugins::list(&instance, &profile).map_err(|e| match e {
        PluginsError::Refused(why) | PluginsError::Failed(why) => refused(why),
    })?;
    let picks =
        nvmod_instance::picks::load_picks(&nvbase_files::OsFs, &instance.profile_dir(&profile))
            .map_err(|e| {
                refused(format!(
                    "the picks of the Profile `{profile}` cannot be read: {e}"
                ))
            })?;
    let enabled = |name: &str| layers.iter().any(|l| l.kind == Kind::Mod && l.name == name);
    let active = || listed.plugins.iter().filter(|p| p.active || p.forced);
    Ok(Outcome::Done(LaunchParts {
        data_folders: layers
            .iter()
            .rev()
            .filter(|l| l.kind != Kind::Overwrite)
            .map(|l| folder_of(&instance, l))
            .collect(),
        archives: archives(&instance, &profile, &layers),
        plugins: active().map(|p| p.name.clone()).collect(),
        missing_plugins: active()
            .filter(|p| !p.installed)
            .map(|p| p.name.clone())
            .collect(),
        inis: inis(&instance, &profile, settings, prefix.as_ref()),
        saves_folder: location.dir,
        overwrite_folder: instance.root.join(nvmod_deploy::OVERWRITE_DIR),
        picks: picks
            .picks()
            .iter()
            .filter(|p| enabled(p.mod_id.as_str()))
            .map(|p| {
                let folder = instance.mod_dir(p.mod_id.as_str());
                (p.group.as_str().to_owned(), folder)
            })
            .collect(),
        profile,
    }))
}
