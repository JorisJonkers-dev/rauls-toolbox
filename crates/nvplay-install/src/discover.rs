// SPDX-License-Identifier: GPL-3.0-only

//! Looking for installs in the usual places of this machine. This file reads the disk and the environment; the
//! decisions of where to look are in `places.rs`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::locate::{Install, inspect_folder};
use crate::places::{
    Candidate, Places, Platform, candidates_in_prefix, parse_epic_location, parse_library_folders,
};

impl Places {
    /// The places of the machine this runs on, from the environment (`HOME` or `USERPROFILE`, `ProgramFiles(x86)`
    /// and `ProgramData`).
    #[must_use]
    pub fn from_environment() -> Self {
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let home = var("HOME")
            .or_else(|| var("USERPROFILE"))
            .unwrap_or_default();
        let platform = if cfg!(windows) {
            Platform::Windows
        } else if cfg!(target_os = "macos") {
            Platform::MacOs
        } else {
            Platform::Linux
        };
        let mut places = Self::new(platform, &home);
        places.program_files_x86 = var("ProgramFiles(x86)");
        places.program_data = var("ProgramData");
        places
    }
}

/// The folders to look at in `places`, with the library folders of each Steam root and the locations of Epic's
/// manifests read from disk, and last the folders of the stores in the Wine prefixes.
fn candidates(places: &Places) -> Vec<Candidate> {
    let libraries: Vec<PathBuf> = places
        .steam_roots()
        .iter()
        .filter_map(|root| std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")).ok())
        .flat_map(|text| parse_library_folders(&text))
        .collect();
    let epic: Vec<PathBuf> = places
        .epic_manifests()
        .and_then(|folder| std::fs::read_dir(folder).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "item"))
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .filter_map(|text| parse_epic_location(&text))
        .collect();
    let mut folders = places.candidates(&libraries, &epic);
    folders.extend(
        places
            .prefixes(&libraries)
            .iter()
            .flat_map(|prefix| candidates_in_prefix(prefix)),
    );
    folders
}

/// Every install in the usual places of `places`, each folder once, in the order of [`Places::candidates`]. Only
/// reads. A folder is an install by the same rule as everywhere else ([`inspect_folder`]): the game's executable
/// next to its `Data` folder; the store is the one whose place it was found in.
#[must_use]
pub fn discover(places: &Places) -> Vec<Install> {
    installs_in(candidates(places))
}

/// Every install in the Wine prefix `prefix`, where the stores put a game ([`candidates_in_prefix`]). Nothing else of the
/// prefix is read. A folder that is no prefix has none.
#[must_use]
pub fn in_prefix(prefix: &Path) -> Vec<Install> {
    installs_in(candidates_in_prefix(prefix))
}

/// The installs among `candidates`, each folder once, also when two lead to it.
fn installs_in(candidates: Vec<Candidate>) -> Vec<Install> {
    let mut seen = BTreeSet::new();
    candidates
        .into_iter()
        .filter_map(|candidate| {
            let key = std::fs::canonicalize(&candidate.folder).ok()?;
            if !seen.insert(key) {
                return None;
            }
            inspect_folder(&candidate.folder).map(|install| Install {
                store: candidate.store,
                ..install
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use nvdata_testkit::PeBuilder;

    use super::*;
    use crate::locate::{Game, StoreKind};

    fn install_at(folder: &Path, game_exe: &str, version: [u16; 4]) {
        fs::create_dir_all(folder.join("Data")).unwrap();
        fs::write(
            folder.join(game_exe),
            PeBuilder::exe().versions(version, version).build(),
        )
        .unwrap();
    }

    #[test]
    fn a_steam_library_named_in_the_library_file_is_looked_in() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("home");
        let library = temp.path().join("disk");
        let steam = home.join(".local/share/Steam");
        fs::create_dir_all(steam.join("steamapps")).unwrap();
        fs::write(
            steam.join("steamapps/libraryfolders.vdf"),
            format!(
                "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
                library.display()
            ),
        )
        .unwrap();
        install_at(
            &library.join("steamapps/common/Fallout New Vegas"),
            "FalloutNV.exe",
            [1, 4, 0, 525],
        );
        let found = discover(&Places::new(Platform::Linux, &home));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].game, Game::NewVegas);
        assert_eq!(found[0].store, StoreKind::Steam);
        assert_eq!(found[0].version.as_deref(), Some("1.4.0.525"));
    }

    #[test]
    fn the_games_folders_of_the_home_and_a_data_folder_without_an_executable() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        install_at(
            &home.join("GOG Games/Fallout 3"),
            "Fallout3.exe",
            [1, 7, 0, 3],
        );
        install_at(
            &home.join("Games/Fallout 3 GOTY"),
            "Fallout3.exe",
            [1, 7, 0, 3],
        );
        fs::create_dir_all(home.join("Games/Fallout New Vegas/Data")).unwrap();
        let found = discover(&Places::new(Platform::Linux, home));
        let stores: Vec<(StoreKind, Game)> = found.iter().map(|i| (i.store, i.game)).collect();
        assert_eq!(
            stores,
            [
                (StoreKind::Folder, Game::Fallout3),
                (StoreKind::Gog, Game::Fallout3)
            ]
        );
    }

    #[test]
    fn a_folder_reached_twice_is_one_install() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("copy");
        install_at(&game, "FalloutNV.exe", [1, 0, 0, 1]);
        let mut places = Places::new(Platform::Linux, Path::new(""));
        places.extra = vec![game.clone(), game];
        assert_eq!(discover(&places).len(), 1);
    }

    #[test]
    fn epic_manifests_name_an_install_location() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("pd");
        let manifests = data.join("Epic/EpicGamesLauncher/Data/Manifests");
        fs::create_dir_all(&manifests).unwrap();
        let game = temp.path().join("epic-game");
        install_at(&game, "FalloutNV.exe", [1, 4, 0, 525]);
        fs::write(
            manifests.join("a.item"),
            format!(
                r#"{{"InstallLocation":{}}}"#,
                serde_json::to_string(&game).unwrap()
            ),
        )
        .unwrap();
        fs::write(manifests.join("b.txt"), "ignored").unwrap();
        let mut places = Places::new(Platform::Windows, Path::new(""));
        places.program_data = Some(data);
        let found = discover(&places);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].store, StoreKind::Epic);
    }

    #[test]
    fn no_place_at_all_finds_nothing_and_the_environment_gives_a_home() {
        assert_eq!(
            discover(&Places::new(Platform::Linux, Path::new(""))),
            Vec::new()
        );
        let places = Places::from_environment();
        assert_eq!(places.extra, Vec::<PathBuf>::new());
    }

    #[test]
    fn a_game_in_a_prefix_of_steam_or_of_wine_is_found_and_one_that_two_folders_lead_to_once() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let steam = home.join(".local").join("share").join("Steam");
        let app = steam.join("steamapps").join("compatdata").join("22380");
        let gog = Path::new("drive_c")
            .join("GOG Games")
            .join("Fallout New Vegas");
        let in_steam = app.join("pfx").join(&gog);
        let in_wine = home.join(".wine").join(&gog);
        install_at(&in_steam, "FalloutNV.exe", [1, 4, 0, 525]);
        install_at(&in_wine, "FalloutNV.exe", [1, 4, 0, 525]);
        // A program that is somewhere else in a prefix is not looked for.
        let elsewhere = home.join(".wine").join("drive_c").join("Fallout New Vegas");
        install_at(&elsewhere, "FalloutNV.exe", [1, 4, 0, 525]);
        let found = discover(&Places::new(Platform::Linux, home));
        let roots: Vec<_> = found.iter().map(|one| (&one.root, one.store)).collect();
        assert_eq!(
            roots,
            [(&in_steam, StoreKind::Gog), (&in_wine, StoreKind::Gog)]
        );
        // The folder that Proton is given, and the prefix in it, are the same prefix.
        for prefix in [app.clone(), app.join("pfx")] {
            let found = in_prefix(&prefix);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].root, in_steam);
        }
        assert_eq!(in_prefix(&in_steam), vec![]);
    }
}
