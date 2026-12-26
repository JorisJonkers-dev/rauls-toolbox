// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! Importing one Mod Organizer 2 profile into a new nvmod Instance. The MO2 instance is only read.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress, init};
use nvbase_files::{FileSystem as _, OsFs};
use nvdata_vfs::limited::read_limited;
pub use nvmod_core::Finding;
use nvmod_core::Game;
use nvmod_core::games::of_organizer;
use nvmod_doctor::TTW_MASTER;
use nvmod_mo2::metaini::{MetaFields, MetaIni};
use nvmod_mo2::{ImportError, Mo2Instance, ModState};
pub use nvmod_mo2::{Plan, Report};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const IMPORT: &str = "import_mo2.import";
const READ: &str = "import_mo2.read_profile";

/// What [`import`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportRequest {
    /// The MO2 instance folder (read only).
    pub mo2: PathBuf,
    /// The folder of the new nvmod Instance (must not exist, must not lie inside the MO2 instance).
    pub instance: PathBuf,
    /// The base copy of the game the new Instance points at.
    pub base: PathBuf,
    /// The profile to import; MO2's selected profile (or the only one) when `None`.
    #[serde(default)]
    pub profile: Option<String>,
    /// Copy every file instead of hard-linking.
    #[serde(default)]
    pub copy_only: bool,
}

/// How an import ended.
#[derive(Debug, Clone, Serialize)]
pub enum ImportOutput {
    /// The profile was imported.
    Imported(Report),
    /// The profile files contradict each other; nothing was written.
    Disagreements(Vec<Finding>),
}

/// What [`import`] would do.
#[derive(Debug, Clone, Serialize)]
pub enum PlanOutput {
    /// It would import this profile.
    Ready {
        /// The new Instance and the base copy.
        folders: init::PlanOutput,
        /// What would be brought over, and what would not.
        plan: Box<Plan>,
    },
    /// The profile files contradict each other, so nothing would be written.
    Disagreements(Vec<Finding>),
}

/// Say what [`import`] would do for `request`, and write nothing. It reads the MO2 profile and the folders of its Mods.
///
/// # Errors
/// [`ErrorKind::Refused`] for what [`import`] refuses, and what `init::plan` does about the two folders;
/// [`ErrorKind::Failed`] when a folder cannot be read.
pub fn plan(
    request: &ImportRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<PlanOutput>, JobError> {
    let _scope = cancel.scope();
    let wanted = init::CreateRequest {
        instance: request.instance.clone(),
        base: request.base.clone(),
    };
    let folders = match init::plan(&wanted, progress, cancel)? {
        Outcome::Done(folders) => folders,
        Outcome::Cancelled => return Ok(Outcome::Cancelled),
    };
    progress.report(&Event::step("read-mo2", "import_mo2.plan.reading"));
    let read = nvmod_mo2::plan(&request.inner());
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    match read {
        Ok(plan) => Ok(Outcome::Done(PlanOutput::Ready {
            folders,
            plan: Box::new(plan),
        })),
        Err(ImportError::Disagree(found)) => Ok(Outcome::Done(PlanOutput::Disagreements(found))),
        Err(e) => Err(import_error(e)),
    }
}

impl ImportRequest {
    fn inner(&self) -> nvmod_mo2::Request<'_> {
        nvmod_mo2::Request {
            mo2: &self.mo2,
            instance: &self.instance,
            base: &self.base,
            profile: self.profile.as_deref(),
            copy_only: self.copy_only,
        }
    }
}

fn import_error(e: ImportError) -> JobError {
    match e {
        ImportError::Refused(why) => JobError::new(ErrorKind::Refused, IMPORT, why),
        ImportError::Failed(why) => JobError::new(ErrorKind::Failed, IMPORT, why),
        ImportError::Disagree(_) => JobError::new(
            ErrorKind::Refused,
            IMPORT,
            "the files of the profile contradict each other",
        ),
    }
}

/// Import the MO2 profile of `request` into a new nvmod Instance. The first event with a count comes as soon as the
/// Instance is there, and one more after each Mod folder.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written; [`ErrorKind::Failed`] when a step failed and the new
/// Instance was removed again.
pub fn import(
    request: &ImportRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ImportOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let importing = Event::step("import", "import_mo2.import.importing");
    progress.report(&importing);
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let mut count = |done: usize, total: usize| {
        progress.report(&Event {
            done: Some(done as u64),
            total: Some(total as u64),
            ..importing.clone()
        });
    };
    match nvmod_mo2::import_with(&request.inner(), &mut count) {
        Ok(report) => Ok(Outcome::Done(ImportOutput::Imported(report))),
        Err(ImportError::Disagree(findings)) => {
            Ok(Outcome::Done(ImportOutput::Disagreements(findings)))
        }
        Err(e) => Err(import_error(e)),
    }
}

/// A profile of Mod Organizer 2, for one who writes down what it has. [`read_profile`] reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mo2ProfileRead {
    /// The profile.
    pub profile: String,
    /// What Mod Organizer 2 calls the game. Empty when its settings do not say it.
    pub game_name: String,
    /// The same as a game that nvmod knows.
    pub game: Option<Game>,
    /// Whether it is played with Tale of Two Wastelands.
    pub both_games: bool,
    /// The folder with the folders of the Mods, wherever its settings put it.
    pub mods: PathBuf,
    /// The folder with the folders of the profiles.
    pub profiles: PathBuf,
    /// What the `meta.ini` of each Mod says, by the name of its folder. A Mod without one is not here.
    pub metas: BTreeMap<String, MetaFields>,
    /// The entries that Mod Organizer 2 does not manage, such as an add-on of the game.
    pub unmanaged: Vec<String>,
    /// Whether the overwrite folder has files. They belong to no Mod.
    pub overwrite: bool,
    /// The folders for Mods and profiles in the settings that do not lead to one of this machine. The usual ones beside the
    /// settings were read in their place.
    pub issues: Vec<String>,
}

/// Reads the profile `profile` of the MO2 instance in `folder`, or without a name the one that is selected there, or the only
/// one. It writes nothing and makes no Instance.
///
/// # Errors
/// [`ErrorKind::Refused`] when `folder` is not an MO2 instance, or it has no such profile, or several and none is chosen;
/// [`ErrorKind::Failed`] when a file cannot be read.
pub fn read_profile(folder: &Path, profile: Option<&str>) -> Result<Mo2ProfileRead, JobError> {
    let refused = |why: String| JobError::new(ErrorKind::Refused, READ, why);
    let unread = |why: nvmod_mo2::Mo2Error| match why {
        nvmod_mo2::Mo2Error::Io(why) => JobError::new(ErrorKind::Failed, READ, why),
        why => refused(why.to_string()),
    };
    let mo2 = Mo2Instance::open(folder).map_err(unread)?;
    let names = mo2.profile_names().map_err(unread)?;
    let selected = mo2.selected_profile.as_ref();
    let name = match (profile, names.as_slice()) {
        (Some(wanted), _) => names
            .iter()
            .find(|name| *name == wanted)
            .or_else(|| names.iter().find(|name| name.eq_ignore_ascii_case(wanted))),
        (None, [only]) => Some(only),
        (None, _) => names.iter().find(|name| Some(*name) == selected),
    };
    let there = match names.as_slice() {
        [] => "it has none".to_owned(),
        names => format!("it has: {}", names.join(", ")),
    };
    let name = name.ok_or_else(|| match profile {
        Some(wanted) => refused(format!(
            "the MO2 instance has no profile `{wanted}`; {there}"
        )),
        None => refused(format!(
            "the MO2 instance says no profile that is selected; name one with --profile ({there})"
        )),
    })?;
    let read = mo2.load_profile(name).map_err(unread)?;
    let entries = &read.modlist.entries;
    let mut metas = BTreeMap::new();
    for entry in entries {
        if let Ok(bytes) = read_limited(&mo2.mod_dir(&entry.name).join("meta.ini")) {
            metas.insert(entry.name.clone(), MetaIni::parse(&bytes).fields());
        }
    }
    let decides = ["base_directory", "mod_directory", "profiles_directory"];
    let mut issues = mo2.issues;
    issues.retain(|issue| decides.iter().any(|key| issue.starts_with(key)));
    let unmanaged = entries.iter().filter(|one| one.state == ModState::Foreign);
    let active = read.plugins.iter().flatten();
    Ok(Mo2ProfileRead {
        game: of_organizer(&mo2.game_name),
        both_games: mo2.game_name.eq_ignore_ascii_case("ttw")
            || active
                .into_iter()
                .any(|plugin| plugin.eq_ignore_ascii_case(TTW_MASTER)),
        unmanaged: unmanaged.map(|one| one.name.clone()).collect(),
        overwrite: OsFs
            .list(&mo2.overwrite_dir)
            .is_ok_and(|files| !files.is_empty()),
        profile: read.name,
        game_name: mo2.game_name,
        mods: mo2.mods_dir,
        profiles: mo2.profiles_dir,
        metas,
        issues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::{Mo2Builder, ModSpec, snapshot};

    fn made_up() -> Mo2Builder {
        Mo2Builder::new(Path::new("game"))
            .game_name("New Vegas")
            .mod_dir(ModSpec::new("Lamps").nexus(7, "1.2"))
            .mod_dir(ModSpec::new("Paint"))
            .profile("Default", &["+Lamps", "*DLC: Far", "-Paint"], &[])
            .profile("Both", &["+Paint"], &["taleoftwowastelands.ESM"])
    }

    #[test]
    fn a_profile_is_read_with_what_each_mod_says_and_nothing_is_written() {
        let temp = TempDir::new("mo2-read");
        made_up().write(temp.path());
        std::fs::create_dir(temp.path().join("overwrite")).unwrap();
        std::fs::write(temp.path().join("overwrite").join("made.txt"), b"x").unwrap();
        let before = snapshot(temp.path());
        let read = read_profile(temp.path(), None).unwrap();
        assert_eq!(read.profile, "Default");
        assert_eq!((read.game, read.both_games), (Some(Game::NewVegas), false));
        assert_eq!(read.metas["Lamps"].modid, Some(7));
        assert!(!read.metas.contains_key("Paint"));
        assert_eq!(read.unmanaged, ["DLC: Far"]);
        assert!(read.overwrite);
        assert_eq!(read.mods, temp.path().join("mods"));
        assert_eq!(snapshot(temp.path()), before);
        let both = read_profile(temp.path(), Some("both")).unwrap();
        assert_eq!((both.profile.as_str(), both.both_games), ("Both", true));
    }

    #[test]
    fn a_folder_or_a_profile_that_is_not_there_is_refused_with_what_is_there() {
        let temp = TempDir::new("mo2-read");
        let why = |profile| {
            let error = read_profile(temp.path(), profile).unwrap_err();
            assert_eq!(error.kind, ErrorKind::Refused);
            error.summary
        };
        assert!(why(None).contains("ModOrganizer.ini"), "{}", why(None));
        made_up().selected("Gone").write(temp.path());
        assert!(
            why(None).ends_with("(it has: Both, Default)"),
            "{}",
            why(None)
        );
        assert!(why(Some("Nobody")).ends_with("`Nobody`; it has: Both, Default"));
    }
}
