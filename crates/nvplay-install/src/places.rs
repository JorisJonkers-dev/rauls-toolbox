// SPDX-License-Identifier: GPL-3.0-only

//! The places an install of the game is usually in, as plain values.
//!
//! Which folders to look at is a decision, so it is a function of values: the platform, the player's home folder,
//! the library folders that Steam names and the places that Epic's manifests name. Reading those files is the edge
//! (`discover.rs`); the rules that turn them into folders to look at are here and need no disk.

use std::path::{Path, PathBuf};

use crate::locate::StoreKind;

/// The operating system whose usual install folders are looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Linux, including Steam Deck.
    Linux,
    /// Windows.
    Windows,
    /// macOS.
    MacOs,
}

/// The folder names the games have in a Steam library, under `steamapps/common`.
const STEAM_FOLDERS: [&str; 3] = ["Fallout New Vegas", "Fallout 3 goty", "Fallout 3"];

/// The folder names the games have in a GOG, Heroic or plain games folder.
const PLAIN_FOLDERS: [&str; 3] = ["Fallout New Vegas", "Fallout 3 GOTY", "Fallout 3"];

/// The folder names of the prefixes that Steam makes for the games, under `steamapps/compatdata`: the numbers that the
/// Steam store has for New Vegas and for the two editions of Fallout 3.
const STEAM_APPS: [&str; 3] = ["22380", "22300", "22370"];

/// Where to look for installs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    /// Which platform's usual folders to try.
    pub platform: Platform,
    /// The player's home folder. Empty means unknown, and then nothing is looked at.
    pub home: PathBuf,
    /// Windows `Program Files (x86)`.
    pub program_files_x86: Option<PathBuf>,
    /// Windows `ProgramData`, where Epic keeps its manifests.
    pub program_data: Option<PathBuf>,
    /// Further folders: each may hold a game directly or be a Steam library.
    pub extra: Vec<PathBuf>,
}

/// One folder to look at, and the store it would belong to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The folder.
    pub folder: PathBuf,
    /// The store whose usual place it is.
    pub store: StoreKind,
}

impl Places {
    /// The places of `platform` under `home`, with no Windows system folders and no extra folders.
    #[must_use]
    pub fn new(platform: Platform, home: &Path) -> Self {
        Self {
            platform,
            home: home.to_path_buf(),
            program_files_x86: None,
            program_data: None,
            extra: Vec::new(),
        }
    }

    /// The folders where Steam itself is installed.
    #[must_use]
    pub fn steam_roots(&self) -> Vec<PathBuf> {
        let home = &self.home;
        let known_home = !home.as_os_str().is_empty();
        match self.platform {
            Platform::Linux if known_home => vec![
                home.join(".local/share/Steam"),
                home.join(".steam/steam"),
                home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
            ],
            Platform::MacOs if known_home => {
                vec![home.join("Library/Application Support/Steam")]
            }
            Platform::Windows => self
                .program_files_x86
                .iter()
                .map(|folder| folder.join("Steam"))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The Wine prefixes that may have the game in them: the one that Steam makes for it in each library, and the usual
    /// one of Wine. Windows has none.
    #[must_use]
    pub fn prefixes(&self, steam_libraries: &[PathBuf]) -> Vec<PathBuf> {
        if self.platform == Platform::Windows {
            return Vec::new();
        }
        let mut prefixes: Vec<PathBuf> = self
            .steam_roots()
            .iter()
            .chain(steam_libraries)
            .chain(&self.extra)
            .flat_map(|library| {
                STEAM_APPS.map(|app| library.join("steamapps").join("compatdata").join(app))
            })
            .collect();
        if !self.home.as_os_str().is_empty() {
            prefixes.push(self.home.join(".wine"));
        }
        prefixes
    }

    /// The folder that holds Epic's manifests, on Windows.
    #[must_use]
    pub fn epic_manifests(&self) -> Option<PathBuf> {
        self.program_data
            .as_ref()
            .map(|data| data.join("Epic/EpicGamesLauncher/Data/Manifests"))
    }

    /// The folders to look at, in a fixed order: the Steam libraries first, then the GOG and plain games folders,
    /// the extra folders, and last the places Epic's manifests name.
    ///
    /// `steam_libraries` are the library folders found in `libraryfolders.vdf` of each Steam root; `epic` are the
    /// install locations of Epic's manifests. A home folder that is empty gives no folder of the home.
    #[must_use]
    pub fn candidates(&self, steam_libraries: &[PathBuf], epic: &[PathBuf]) -> Vec<Candidate> {
        let mut out = Vec::new();
        let mut libraries = self.steam_roots();
        libraries.extend(steam_libraries.iter().cloned());
        libraries.extend(self.extra.iter().cloned());
        for library in &libraries {
            for name in STEAM_FOLDERS {
                out.push(Candidate {
                    folder: library.join("steamapps/common").join(name),
                    store: StoreKind::Steam,
                });
            }
        }
        let has_home = !self.home.as_os_str().is_empty();
        let mut parents: Vec<(PathBuf, StoreKind)> = Vec::new();
        if has_home {
            parents.push((self.home.join("Games"), StoreKind::Folder));
            parents.push((self.home.join("Games/Heroic"), StoreKind::Folder));
            parents.push((self.home.join("GOG Games"), StoreKind::Gog));
        }
        if let Some(files) = &self.program_files_x86 {
            parents.push((files.join("GOG Galaxy/Games"), StoreKind::Gog));
        }
        if self.platform == Platform::Windows {
            parents.push((PathBuf::from(r"C:\GOG Games"), StoreKind::Gog));
        }
        for (parent, store) in parents {
            for name in PLAIN_FOLDERS {
                out.push(Candidate {
                    folder: parent.join(name),
                    store,
                });
            }
        }
        out.extend(self.extra.iter().map(|folder| Candidate {
            folder: folder.clone(),
            store: StoreKind::Folder,
        }));
        out.extend(epic.iter().map(|folder| Candidate {
            folder: folder.clone(),
            store: StoreKind::Epic,
        }));
        out
    }
}

/// The folders of the Wine prefix `prefix` where a store puts the game. `prefix` is the folder that Proton is given,
/// which has the prefix in `pfx`, or the prefix itself. Nothing else in a prefix is of interest: it holds the settings
/// and the saves of the player.
#[must_use]
pub fn candidates_in_prefix(prefix: &Path) -> Vec<Candidate> {
    let program_files = Path::new("Program Files (x86)");
    let stores = [
        (
            program_files.join("Steam").join("steamapps").join("common"),
            StoreKind::Steam,
            STEAM_FOLDERS,
        ),
        (PathBuf::from("GOG Games"), StoreKind::Gog, PLAIN_FOLDERS),
        (
            program_files.join("GOG Galaxy").join("Games"),
            StoreKind::Gog,
            PLAIN_FOLDERS,
        ),
    ];
    [prefix.join("pfx"), prefix.to_path_buf()]
        .iter()
        .flat_map(|prefix| {
            let drive = prefix.join("drive_c");
            stores.iter().flat_map(move |(parent, store, names)| {
                let parent = drive.join(parent);
                names.map(|name| Candidate {
                    folder: parent.join(name),
                    store: *store,
                })
            })
        })
        .collect()
}

/// The library folders that the text of a Steam `libraryfolders.vdf` names: the value of each `path` line, with the
/// doubled backslashes of Windows made single.
#[must_use]
pub fn parse_library_folders(text: &str) -> Vec<PathBuf> {
    text.lines()
        .filter_map(|line| {
            let mut quoted = line.split('"').skip(1).step_by(2);
            if quoted.next()? == "path" {
                quoted.next()
            } else {
                None
            }
        })
        .map(|value| PathBuf::from(value.replace(r"\\", r"\")))
        .collect()
}

/// The install location that the text of an Epic manifest names, when it names one.
#[must_use]
pub fn parse_epic_location(text: &str) -> Option<PathBuf> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    value["InstallLocation"]
        .as_str()
        .filter(|location| !location.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders(candidates: &[Candidate]) -> Vec<&Path> {
        candidates.iter().map(|c| c.folder.as_path()).collect()
    }

    #[test]
    fn a_prefix_is_searched_in_the_folders_of_the_stores_only() {
        let found = candidates_in_prefix(Path::new("p"));
        assert_eq!(found.len(), 18);
        let drive = Path::new("p").join("pfx").join("drive_c");
        assert_eq!(
            found[3].folder,
            drive.join("GOG Games").join("Fallout New Vegas")
        );
        assert_eq!(found[3].store, StoreKind::Gog);
        for candidate in &found {
            let inside = candidate
                .folder
                .strip_prefix(&drive)
                .or_else(|_| candidate.folder.strip_prefix("p/drive_c"))
                .unwrap();
            assert!(
                inside.starts_with("Program Files (x86)") || inside.starts_with("GOG Games"),
                "{inside:?}"
            );
        }
        let linux = Places::new(Platform::Linux, Path::new("/h"));
        let prefixes = linux.prefixes(&[PathBuf::from("/lib")]);
        assert_eq!(prefixes.len(), 13);
        assert!(prefixes.contains(&PathBuf::from("/lib/steamapps/compatdata/22380")));
        assert_eq!(prefixes.last(), Some(&PathBuf::from("/h/.wine")));
        let windows = Places::new(Platform::Windows, Path::new("C:"));
        assert_eq!(windows.prefixes(&[PathBuf::from("D:")]).len(), 0);
    }

    #[test]
    fn linux_looks_in_the_three_steam_roots_and_the_games_folders_of_the_home() {
        let places = Places::new(Platform::Linux, Path::new("/h"));
        assert_eq!(
            places.steam_roots(),
            [
                Path::new("/h/.local/share/Steam"),
                Path::new("/h/.steam/steam"),
                Path::new("/h/.var/app/com.valvesoftware.Steam/.local/share/Steam"),
            ]
        );
        let all = places.candidates(&[], &[]);
        let found = folders(&all);
        assert!(found.contains(&Path::new(
            "/h/.local/share/Steam/steamapps/common/Fallout New Vegas"
        )));
        assert!(found.contains(&Path::new("/h/Games/Fallout 3 GOTY")));
        assert!(found.contains(&Path::new("/h/Games/Heroic/Fallout New Vegas")));
        assert!(found.contains(&Path::new("/h/GOG Games/Fallout 3")));
        assert!(!found.iter().any(|f| f.starts_with(r"C:\GOG Games")));
    }

    #[test]
    fn macos_and_windows_have_their_own_steam_roots() {
        let mac = Places::new(Platform::MacOs, Path::new("/home-of-p"));
        assert_eq!(
            mac.steam_roots(),
            [Path::new("/home-of-p/Library/Application Support/Steam")]
        );
        let mut windows = Places::new(Platform::Windows, Path::new("C:/home-of-p"));
        assert_eq!(windows.steam_roots(), Vec::<PathBuf>::new());
        windows.program_files_x86 = Some(PathBuf::from("/pf"));
        assert_eq!(windows.steam_roots(), [Path::new("/pf/Steam")]);
        let all = windows.candidates(&[], &[]);
        assert!(folders(&all).contains(&Path::new("/pf/GOG Galaxy/Games/Fallout New Vegas")));
        assert!(folders(&all).contains(&Path::new(r"C:\GOG Games/Fallout New Vegas")));
    }

    #[test]
    fn each_candidate_says_which_store_its_place_belongs_to() {
        let mut places = Places::new(Platform::Linux, Path::new("/h"));
        places.extra.push(PathBuf::from("/lib"));
        let all = places.candidates(&[PathBuf::from("/vdf")], &[PathBuf::from("/epic/fo")]);
        let store_of = |folder: &str| {
            all.iter()
                .find(|c| c.folder == Path::new(folder))
                .map(|c| c.store)
        };
        assert_eq!(
            store_of("/vdf/steamapps/common/Fallout 3"),
            Some(StoreKind::Steam)
        );
        assert_eq!(
            store_of("/lib/steamapps/common/Fallout 3 goty"),
            Some(StoreKind::Steam)
        );
        assert_eq!(store_of("/h/GOG Games/Fallout 3"), Some(StoreKind::Gog));
        assert_eq!(store_of("/h/Games/Fallout 3"), Some(StoreKind::Folder));
        assert_eq!(store_of("/lib"), Some(StoreKind::Folder));
        assert_eq!(store_of("/epic/fo"), Some(StoreKind::Epic));
    }

    #[test]
    fn the_order_is_steam_then_plain_folders_then_extra_then_epic() {
        let mut places = Places::new(Platform::Linux, Path::new("/h"));
        places.extra.push(PathBuf::from("/lib"));
        let all = places.candidates(&[], &[PathBuf::from("/epic")]);
        let position = |store: StoreKind| all.iter().position(|c| c.store == store);
        assert!(position(StoreKind::Steam) < position(StoreKind::Gog));
        assert_eq!(all.last().unwrap().store, StoreKind::Epic);
        assert_eq!(all[all.len() - 2].folder, Path::new("/lib"));
    }

    #[test]
    fn an_unknown_home_looks_at_no_folder_of_the_home() {
        let places = Places::new(Platform::Linux, Path::new(""));
        assert_eq!(places.steam_roots(), Vec::<PathBuf>::new());
        assert_eq!(places.candidates(&[], &[]), Vec::new());
        let mut with_extra = places.clone();
        with_extra.extra.push(PathBuf::from("/lib"));
        assert!(
            folders(&with_extra.candidates(&[], &[])).contains(&Path::new("/lib")),
            "an extra folder is still looked at"
        );
    }

    #[test]
    fn epic_manifests_are_under_program_data() {
        let mut places = Places::new(Platform::Windows, Path::new("/h"));
        assert_eq!(places.epic_manifests(), None);
        places.program_data = Some(PathBuf::from("/pd"));
        assert_eq!(
            places.epic_manifests(),
            Some(PathBuf::from("/pd/Epic/EpicGamesLauncher/Data/Manifests"))
        );
    }

    #[test]
    fn the_library_file_gives_each_path_line_and_unescapes_windows_paths() {
        let text = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"/mnt/a\"\n\t\t\"label\"\t\t\"x\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\Games\\\\Steam\"\n\t}\n}\n";
        assert_eq!(
            parse_library_folders(text),
            [Path::new("/mnt/a"), Path::new(r"D:\Games\Steam")]
        );
        assert_eq!(parse_library_folders("nothing here"), Vec::<PathBuf>::new());
    }

    #[test]
    fn an_epic_manifest_gives_its_install_location_when_it_has_one() {
        assert_eq!(
            parse_epic_location(r#"{"InstallLocation":"/e/Fallout"}"#),
            Some(PathBuf::from("/e/Fallout"))
        );
        assert_eq!(parse_epic_location(r#"{"InstallLocation":""}"#), None);
        assert_eq!(parse_epic_location(r#"{"Other":1}"#), None);
        assert_eq!(parse_epic_location("not json"), None);
    }
}
