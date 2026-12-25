// SPDX-License-Identifier: GPL-3.0-only

//! Finding installs.
//!
//! A folder is an install of the game only when the game's executable is in it, next to the
//! `Data` folder. The executable's file version is read as data and reported with the install.

use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which game an install is.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Game {
    /// Fallout: New Vegas.
    NewVegas,
    /// Fallout 3.
    Fallout3,
}

/// The executable of each game, in the order they are looked for. A folder that holds both is
/// taken as the first.
const EXECUTABLES: [(Game, &str); 2] = [
    (Game::NewVegas, "FalloutNV.exe"),
    (Game::Fallout3, "Fallout3.exe"),
];

/// The main file of each DLC of New Vegas.
const NEW_VEGAS_DLC: [&str; 9] = [
    "DeadMoney.esm",
    "HonestHearts.esm",
    "OldWorldBlues.esm",
    "LonesomeRoad.esm",
    "GunRunnersArsenal.esm",
    "CaravanPack.esm",
    "ClassicPack.esm",
    "MercenaryPack.esm",
    "TribalPack.esm",
];

/// The main file of each DLC of Fallout 3.
const FALLOUT3_DLC: [&str; 5] = [
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
];

impl Game {
    /// The main files of this game's DLC.
    #[must_use]
    pub fn dlc(self) -> &'static [&'static str] {
        match self {
            Self::NewVegas => &NEW_VEGAS_DLC,
            Self::Fallout3 => &FALLOUT3_DLC,
        }
    }

    /// The file name of this game's executable.
    #[must_use]
    pub fn executable_name(self) -> &'static str {
        EXECUTABLES
            .iter()
            .find(|(game, _)| *game == self)
            .map_or("", |(_, name)| name)
    }
}

/// Where an install came from.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum StoreKind {
    /// A Steam library.
    Steam,
    /// A GOG install.
    Gog,
    /// An Epic Games install.
    Epic,
    /// A folder the player pointed to. The store is not known.
    Folder,
}

/// One install of the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Install {
    /// Where the install came from.
    pub store: StoreKind,
    /// The folder that holds the game.
    pub root: PathBuf,
    /// The folder that holds the game's data files, inside `root`.
    pub data_folder: PathBuf,
    /// Which game it is, from the executable that was found.
    pub game: Game,
    /// The game's executable, inside `root`.
    pub executable: PathBuf,
    /// The file version of the executable, as `a.b.c.d`, when it has a version resource.
    pub version: Option<String>,
}

/// Something that can find installs.
///
/// A locator reports what it finds and nothing more: it does not verify the files and it does
/// not check ownership.
pub trait InstallLocator {
    /// The installs found, in a stable order. A locator that finds nothing returns an empty
    /// list; a folder it cannot read is not an install.
    fn locate(&self) -> Vec<Install>;
}

/// The data folder of `root`: its child folder named `Data`, compared without regard to case.
///
/// An entry spelled `Data` wins; among other spellings the one that sorts first by name is taken, so the answer
/// does not depend on the order the file system lists them in.
#[must_use]
pub fn data_folder_of(root: &Path) -> Option<PathBuf> {
    nvbase_files::find_ci(
        &nvbase_files::OsFs,
        root,
        "Data",
        nvbase_files::Want::Dir,
        nvbase_files::CaseFold::Ascii,
    )
}

/// The game's executable in `root`: a file named like one of the games' executables, compared without regard to
/// case. Which game it is follows from the name.
#[must_use]
pub fn executable_of(root: &Path) -> Option<(Game, PathBuf)> {
    EXECUTABLES.iter().find_map(|(game, name)| {
        nvbase_files::find_ci(
            &nvbase_files::OsFs,
            root,
            name,
            nvbase_files::Want::File,
            nvbase_files::CaseFold::Ascii,
        )
        .map(|path| (*game, path))
    })
}

/// The DLC that the copy of `game` with `data_folder` lacks, by main file. A copy without a data folder lacks all.
#[must_use]
pub fn missing_dlc(game: Game, data_folder: Option<&Path>) -> Vec<String> {
    let has = |file: &str| {
        data_folder.is_some_and(|data| {
            nvbase_files::find_ci(
                &nvbase_files::OsFs,
                data,
                file,
                nvbase_files::Want::File,
                nvbase_files::CaseFold::Ascii,
            )
            .is_some()
        })
    };
    game.dlc()
        .iter()
        .filter(|file| !has(file))
        .map(|file| (*file).to_owned())
        .collect()
}

/// The install in `root`, or `None` when it is not one.
///
/// `root` is an install only when it has the game's executable and, next to it, the `Data` folder. The version
/// of the executable is read from its version resource; an executable without one, or that cannot be read as a
/// program file, is still an install, with no version.
#[must_use]
pub fn inspect_folder(root: &Path) -> Option<Install> {
    let data_folder = data_folder_of(root)?;
    let (game, executable) = executable_of(root)?;
    let version = nvdata_pe::inspect_file(&executable)
        .ok()
        .and_then(|report| report.file_version)
        .map(|version| version.to_string());
    Some(Install {
        store: StoreKind::Folder,
        root: root.to_owned(),
        data_folder,
        game,
        executable,
        version,
    })
}

/// A locator that looks only at the folders it is given.
#[derive(Debug, Clone, Default)]
pub struct FolderLocator {
    candidates: Vec<PathBuf>,
}

impl FolderLocator {
    /// A locator with no folders.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a folder to look at. Folders are reported in the order they are added.
    #[must_use]
    pub fn candidate(mut self, root: impl Into<PathBuf>) -> Self {
        self.candidates.push(root.into());
        self
    }
}

impl InstallLocator for FolderLocator {
    fn locate(&self) -> Vec<Install> {
        let mut installs: Vec<Install> = Vec::new();
        for root in &self.candidates {
            if installs.iter().any(|install| install.root == *root) {
                continue;
            }
            installs.extend(inspect_folder(root));
        }
        installs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::PeBuilder;
    use std::fs;

    fn game_folder(root: &Path, exe_name: &str, exe: Option<Vec<u8>>) {
        fs::create_dir_all(root.join("Data")).unwrap();
        if let Some(bytes) = exe {
            fs::write(root.join(exe_name), bytes).unwrap();
        }
    }

    fn exe_with(version: [u16; 4]) -> Vec<u8> {
        PeBuilder::exe().versions(version, version).build()
    }

    #[test]
    fn data_folder_and_executable_together_are_an_install_and_the_version_is_reported() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("game");
        game_folder(&root, "FalloutNV.exe", Some(exe_with([1, 2, 3, 4])));
        let install = inspect_folder(&root).unwrap();
        assert_eq!(install.game, Game::NewVegas);
        assert_eq!(install.store, StoreKind::Folder);
        assert_eq!(install.root, root);
        assert_eq!(install.data_folder, root.join("Data"));
        assert_eq!(install.executable, root.join("FalloutNV.exe"));
        assert_eq!(install.version.as_deref(), Some("1.2.3.4"));
    }

    #[test]
    fn the_dlc_that_a_copy_lacks_are_named_by_their_main_file() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("Data");
        assert_eq!(missing_dlc(Game::Fallout3, Some(&data)).len(), 5);
        assert_eq!(missing_dlc(Game::NewVegas, None).len(), 9);
        fs::create_dir_all(&data).unwrap();
        for file in Game::NewVegas.dlc().iter().skip(1) {
            fs::write(data.join(file.to_lowercase()), b"made up").unwrap();
        }
        assert_eq!(
            missing_dlc(Game::NewVegas, Some(&data)),
            [Game::NewVegas.dlc()[0]]
        );
    }

    #[test]
    fn a_data_folder_without_the_executable_is_not_an_install() {
        let temp = tempfile::tempdir().unwrap();
        game_folder(temp.path(), "FalloutNV.exe", None);
        assert_eq!(inspect_folder(temp.path()), None);
    }

    #[test]
    fn the_executable_without_a_data_folder_is_not_an_install() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("FalloutNV.exe"), exe_with([1, 0, 0, 1])).unwrap();
        assert_eq!(inspect_folder(temp.path()), None);
    }

    #[test]
    fn a_folder_named_like_the_executable_is_not_the_executable() {
        let temp = tempfile::tempdir().unwrap();
        game_folder(temp.path(), "FalloutNV.exe", None);
        fs::create_dir(temp.path().join("FalloutNV.exe")).unwrap();
        assert_eq!(inspect_folder(temp.path()), None);
    }

    #[test]
    fn the_names_are_matched_without_regard_to_case_and_decide_the_game() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("three");
        fs::create_dir_all(root.join("DATA")).unwrap();
        fs::write(root.join("FALLOUT3.EXE"), exe_with([1, 7, 0, 3])).unwrap();
        let install = inspect_folder(&root).unwrap();
        assert_eq!(install.game, Game::Fallout3);
        assert_eq!(install.data_folder, root.join("DATA"));
        assert_eq!(install.executable, root.join("FALLOUT3.EXE"));
        assert_eq!(install.version.as_deref(), Some("1.7.0.3"));
    }

    #[test]
    fn a_folder_with_both_executables_is_new_vegas() {
        let temp = tempfile::tempdir().unwrap();
        game_folder(temp.path(), "Fallout3.exe", Some(exe_with([1, 0, 0, 1])));
        fs::write(temp.path().join("FalloutNV.exe"), exe_with([2, 0, 0, 2])).unwrap();
        let install = inspect_folder(temp.path()).unwrap();
        assert_eq!(install.game, Game::NewVegas);
        assert_eq!(install.version.as_deref(), Some("2.0.0.2"));
    }

    #[test]
    fn an_executable_with_no_version_resource_or_not_a_program_has_no_version() {
        let temp = tempfile::tempdir().unwrap();
        let plain = temp.path().join("plain");
        game_folder(&plain, "FalloutNV.exe", Some(PeBuilder::exe().build()));
        assert_eq!(inspect_folder(&plain).unwrap().version, None);
        let broken = temp.path().join("broken");
        game_folder(&broken, "FalloutNV.exe", Some(b"not a program".to_vec()));
        let install = inspect_folder(&broken).unwrap();
        assert_eq!(install.version, None);
        assert_eq!(install.game, Game::NewVegas);
    }

    #[test]
    fn game_names_their_executables() {
        assert_eq!(Game::NewVegas.executable_name(), "FalloutNV.exe");
        assert_eq!(Game::Fallout3.executable_name(), "Fallout3.exe");
        assert_eq!(
            serde_json::to_string(&Game::NewVegas).unwrap(),
            "\"new-vegas\""
        );
        assert_eq!(
            serde_json::to_string(&StoreKind::Folder).unwrap(),
            "\"folder\""
        );
    }

    #[test]
    fn the_locator_keeps_the_order_and_lists_a_root_once() {
        let temp = tempfile::tempdir().unwrap();
        let (one, two, bare) = (
            temp.path().join("one"),
            temp.path().join("two"),
            temp.path().join("bare"),
        );
        game_folder(&one, "FalloutNV.exe", Some(exe_with([1, 0, 0, 1])));
        game_folder(&two, "Fallout3.exe", Some(exe_with([1, 0, 0, 2])));
        game_folder(&bare, "FalloutNV.exe", None);
        let found = FolderLocator::new()
            .candidate(&two)
            .candidate(&bare)
            .candidate(&one)
            .candidate(&two)
            .candidate(temp.path().join("missing"))
            .locate();
        let roots: Vec<&Path> = found.iter().map(|install| install.root.as_path()).collect();
        assert_eq!(roots, [two.as_path(), one.as_path()]);
    }
}
