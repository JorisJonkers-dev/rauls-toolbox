// SPDX-License-Identifier: GPL-3.0-only
//! What an import would bring over, read from the MO2 instance before anything is written. The import itself starts
//! from the same reading, so a plan and an import cannot differ about a Profile that nobody changed in between.

use crate::{
    EntryKind, ImportError, Mo2Instance, Mo2Profile, ModState, Request, count, disagreements,
    is_inside, map_mo2, names_in, refuse,
};
use nvmod_core::games::of_organizer;
use nvmod_core::{Finding, Severity};
use nvmod_instance::{game_of, values};
use serde::Serialize;
use std::path::Path;

/// The lists of a profile. The import copies them; the other files of the folder stay behind.
pub(crate) const LISTS: [&str; 3] = ["modlist.txt", "plugins.txt", "loadorder.txt"];

/// The profile that is imported, checked, and what is not.
pub(crate) struct Reading {
    pub(crate) mo2: Mo2Instance,
    pub(crate) profile: Mo2Profile,
    /// The folders of Mods and separators to bring over, highest priority first.
    pub(crate) folders: Vec<String>,
    /// What is left out of the profile and of the instance.
    pub(crate) left_out: Vec<Finding>,
}

/// Opens the MO2 instance of `request`, reads the profile and checks that its files agree. Writes nothing.
///
/// # Errors
/// `Refused` for a folder that is not an MO2 instance or is one for another game than the copy, a profile that is missing or
/// ambiguous, and a new Instance inside the MO2 instance; `Disagree` when the files of the profile contradict each other; `Failed` when a folder cannot be
/// read.
pub(crate) fn read(request: &Request<'_>) -> Result<Reading, ImportError> {
    let mo2 = Mo2Instance::open(request.mo2).map_err(|e| map_mo2(&e))?;
    same_game(&mo2, request.base)?;
    let name = pick_profile(&mo2, request.profile)?;
    let profile = mo2.load_profile(&name).map_err(|e| map_mo2(&e))?;
    let bad = disagreements(&mo2, &profile);
    if !bad.is_empty() {
        return Err(ImportError::Disagree(bad));
    }
    if is_inside(request.instance, request.mo2) {
        return Err(refuse(
            "the new Instance would lie inside the MO2 instance; choose another folder",
        ));
    }
    let (folders, left_out) = folders(&mo2, &profile).map_err(ImportError::Failed)?;
    Ok(Reading {
        mo2,
        profile,
        folders,
        left_out,
    })
}

/// Refuses an instance of one game for a copy of the other: its lists name the main file of the other game, and its Mods
/// are made for it. An instance of a game that Raul does not know is taken as it is.
fn same_game(mo2: &Mo2Instance, base: &Path) -> Result<(), ImportError> {
    let Some(theirs) = of_organizer(&mo2.game_name).filter(|_| base.is_dir()) else {
        return Ok(());
    };
    let ours = game_of(base);
    if theirs == ours {
        return Ok(());
    }
    let (theirs, ours) = (values(theirs).name, values(ours).name);
    Err(refuse(&format!(
        "the MO2 instance is for {theirs} and the copy of the game is {ours}; nothing was brought over. Choose a copy of {theirs}, or another MO2 instance"
    )))
}

fn pick_profile(mo2: &Mo2Instance, wanted: Option<&str>) -> Result<String, ImportError> {
    if let Some(name) = wanted {
        return Ok(name.to_owned());
    }
    let names = mo2.profile_names().map_err(|e| map_mo2(&e))?;
    match (&mo2.selected_profile, names.as_slice()) {
        (Some(sel), _) if names.contains(sel) => Ok(sel.clone()),
        (_, [only]) => Ok(only.clone()),
        (_, []) => Err(refuse("the MO2 instance has no profile")),
        _ => Err(refuse(&format!(
            "the MO2 instance has several profiles ({}); name one with --profile",
            names.join(", ")
        ))),
    }
}

/// The folders to bring over, and a finding for each thing of the profile that is left out.
fn folders(mo2: &Mo2Instance, profile: &Mo2Profile) -> Result<(Vec<String>, Vec<Finding>), String> {
    let mut left_out: Vec<Finding> = names_in(&profile.dir)?
        .into_iter()
        .filter(|n| !LISTS.contains(&n.as_str()))
        .map(|file| {
            Finding::new(
                "import.profile-file-not-imported",
                Severity::Info,
                file,
                "a profile file nvmod does not use yet; it stays in the MO2 instance",
            )
        })
        .collect();
    let mut folders = Vec::new();
    for entry in &profile.modlist.entries {
        if entry.state == ModState::Foreign {
            left_out.push(Finding::new(
                "import.foreign-entry",
                Severity::Info,
                &entry.name,
                "an unmanaged MO2 entry (such as a DLC); it has no folder and is not imported",
            ));
        } else if mo2.mod_dir(&entry.name).is_dir() {
            folders.push(entry.name.clone());
        } else {
            left_out.push(Finding::new(
                "import.mod-folder-missing",
                Severity::Warning,
                &entry.name,
                "listed in modlist.txt but has no folder in the MO2 mods folder; not imported",
            ));
        }
    }
    if names_in(&mo2.overwrite_dir).is_ok_and(|names| !names.is_empty()) {
        left_out.push(Finding::new(
            "import.overwrite-not-imported",
            Severity::Warning,
            "overwrite",
            "the MO2 overwrite folder holds files (generated output); move them into a Mod first if they matter",
        ));
    }
    Ok((folders, left_out))
}

impl Reading {
    /// The paths of `ModOrganizer.ini` that do not map to this machine.
    pub(crate) fn issues(&self) -> impl Iterator<Item = Finding> + '_ {
        self.mo2.issues.iter().map(|issue| {
            Finding::new(
                "import.unmapped-path",
                Severity::Warning,
                "ModOrganizer.ini",
                issue.clone(),
            )
        })
    }

    /// The enabled Mods, highest priority first.
    pub(crate) fn enabled_mods(&self) -> Vec<String> {
        self.profile
            .modlist
            .entries
            .iter()
            .filter(|e| e.kind == EntryKind::Mod && e.state == ModState::Enabled)
            .map(|e| e.name.clone())
            .collect()
    }
}

/// What an import would do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plan {
    /// The profile that would be imported.
    pub profile: String,
    /// The Mods that `modlist.txt` lists, without separators and foreign entries.
    pub listed_mods: usize,
    /// The enabled Mods, highest priority first.
    pub enabled_mods: Vec<String>,
    /// The active plugins in `plugins.txt` order.
    pub plugins: Vec<String>,
    /// All plugins in `loadorder.txt` order.
    pub load_order: Vec<String>,
    /// The folders of Mods and separators that would be brought over, highest priority first.
    pub mods: Vec<String>,
    /// The files in them.
    pub files: usize,
    /// The size of these files in bytes.
    pub bytes: u64,
    /// What would be left out, one finding each.
    pub unmapped: Vec<Finding>,
}

/// Reads what [`crate::import`] would bring over for `request`, with the same refusals, and writes nothing. The folder of
/// the new Instance and the base copy are not checked here: `NvmodInstance::create` does that.
///
/// # Errors
/// As [`crate::import`], but for the two folders.
pub fn plan(request: &Request<'_>) -> Result<Plan, ImportError> {
    let reading = read(request)?;
    let (mut files, mut bytes) = (0, 0);
    for name in &reading.folders {
        nvmod_instance::cancel::step_point("read-mod").map_err(ImportError::Failed)?;
        let folder = reading.mo2.mod_dir(name);
        count(&folder, &mut files, &mut bytes)
            .map_err(|e| ImportError::Failed(format!("{}: {e}", folder.display())))?;
    }
    let mut unmapped = reading.left_out.clone();
    unmapped.extend(reading.issues());
    let profile = &reading.profile;
    let is_listed =
        |e: &&crate::ModlistEntry| e.kind == EntryKind::Mod && e.state != ModState::Foreign;
    Ok(Plan {
        profile: profile.name.clone(),
        listed_mods: profile.modlist.entries.iter().filter(is_listed).count(),
        enabled_mods: reading.enabled_mods(),
        plugins: profile.plugins.clone().unwrap_or_default(),
        load_order: profile.load_order.clone().unwrap_or_default(),
        mods: reading.folders,
        files,
        bytes,
        unmapped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import;
    use nvdata_testkit::TempDir;
    use nvmod_core::Game;
    use nvmod_instance::NvmodInstance;
    use nvmod_testkit::{BaseBuilder, Mo2Builder, ModSpec, snapshot};

    fn world(plugins: &[&str]) -> TempDir {
        let temp = TempDir::new("mo2-plan");
        let base = temp.path().join("game");
        BaseBuilder::steam().write(&base);
        let a_mod = |name: &str| ModSpec::new(name).file(&format!("{name}.esp"), b"made up");
        Mo2Builder::new(&base)
            .mod_dir(a_mod("Alpha").file("textures/a.txt", b"12345"))
            .mod_dir(a_mod("Beta"))
            .profile("Default", &["+Alpha", "-Beta", "+Gone"], plugins)
            .write(&temp.path().join("mo2"));
        temp
    }

    fn run<T>(
        temp: &TempDir,
        copy_only: bool,
        what: fn(&Request<'_>) -> Result<T, ImportError>,
    ) -> Result<T, ImportError> {
        what(&Request {
            mo2: &temp.path().join("mo2"),
            instance: &temp.path().join("new"),
            base: &temp.path().join("game"),
            profile: None,
            copy_only,
        })
    }

    #[test]
    fn the_plan_says_what_the_import_then_does_and_writes_nothing() {
        let temp = world(&["FalloutNV.esm", "Alpha.esp"]);
        std::fs::write(temp.path().join("mo2/categories.dat"), b"4|Roads||0\r\n").unwrap();
        let before = snapshot(temp.path());
        let planned = run(&temp, true, plan).unwrap();
        assert_eq!(snapshot(temp.path()), before);
        assert_eq!((planned.listed_mods, planned.enabled_mods.len()), (3, 2));
        assert_eq!(planned.mods, ["Alpha", "Beta"]);
        let missing = |f: &Finding| f.code == "import.mod-folder-missing" && f.subject == "Gone";
        assert!(planned.unmapped.iter().any(missing));
        let done = run(&temp, true, import).unwrap();
        assert_eq!(done.profile, planned.profile);
        assert_eq!(done.enabled_mods, planned.enabled_mods);
        assert_eq!(done.plugins, planned.plugins);
        assert_eq!(done.load_order, planned.load_order);
        assert_eq!(done.unmapped, planned.unmapped);
        assert_eq!(
            (done.mods, done.copied),
            (planned.mods.len(), planned.files)
        );
        assert_eq!(
            std::fs::read(temp.path().join("new/categories.dat")).unwrap(),
            b"4|Roads||0\r\n",
            "the numbers in the Mods keep their names"
        );
    }

    #[test]
    fn an_instance_for_one_game_is_not_brought_over_to_a_copy_of_the_other() {
        let temp = TempDir::new("mo2-games");
        let (one, other) = (temp.path().join("nv"), temp.path().join("f3"));
        BaseBuilder::steam().write(&one);
        BaseBuilder::steam().of(Game::Fallout3).write(&other);
        let mo2 = temp.path().join("mo2");
        let goes = |name: &str, base: &Path, main_file: &str| {
            let _ = std::fs::remove_dir_all(&mo2);
            let folder = Mo2Builder::new(base).game_name(name);
            folder.profile("Default", &[], &[main_file]).write(&mo2);
            let instance = temp.path().join("made");
            let request = Request {
                mo2: &mo2,
                instance: &instance,
                base,
                profile: None,
                copy_only: false,
            };
            let planned = plan(&request).map(|_| ());
            let made = import(&request).map(|_| ());
            assert_eq!(planned, made);
            assert_eq!(instance.exists(), made.is_ok());
            if made.is_ok() {
                let game = NvmodInstance::open(&instance).unwrap().config.game;
                assert_eq!(game, game_of(base));
                std::fs::remove_dir_all(&instance).unwrap();
            }
            made
        };
        for name in ["TTW", "New Vegas", "FalloutNV", "Something else"] {
            assert_eq!(goes(name, &one, "FalloutNV.esm"), Ok(()), "{name}");
        }
        assert_eq!(goes("Fallout 3", &other, "Fallout3.esm"), Ok(()));
        for (name, base) in [("Fallout 3", &one), ("TTW", &other)] {
            let Err(ImportError::Refused(why)) = goes(name, base, "Fallout3.esm") else {
                panic!("not refused");
            };
            assert!(
                why.contains("Fallout: New Vegas") && why.contains("Fallout 3"),
                "{why}"
            );
        }
    }

    #[test]
    fn an_mo2_instance_without_a_profile_is_refused_as_such() {
        let temp = world(&[]);
        std::fs::remove_dir_all(temp.path().join("mo2/profiles/Default")).unwrap();
        let Err(ImportError::Refused(why)) = run(&temp, false, plan) else {
            panic!("not refused");
        };
        assert!(why.contains("has no profile"), "{why}");
    }

    #[test]
    fn a_profile_that_contradicts_itself_has_no_plan() {
        let temp = world(&["FalloutNV.esm", "Beta.esp"]);
        let Err(ImportError::Disagree(found)) = run(&temp, false, plan) else {
            panic!("a plan");
        };
        assert_eq!(found[0].code, "import.plugin-in-disabled-mod");
        assert_eq!(
            Err(ImportError::Disagree(found)),
            run(&temp, false, import).map(|_| ())
        );
    }
}
