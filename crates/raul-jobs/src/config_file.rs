// SPDX-License-Identifier: GPL-3.0-only

//! Raul's settings file as an [`Env`]. This is the edge: it reads the environment and the file. What the file means
//! is decided by pure functions ([`parse`], [`config_folder`], [`env_from`]) that the tests call with text.
//!
//! The file is `config.toml` in Raul's configuration folder, the one `raul-legacy config` writes. Only the keys that
//! a job reads are read here: `game.newvegas`, `game.fallout3`, `storage.root` and the list of Instances:
//!
//! ```toml
//! [instances]
//! current = "modded"
//!
//! [instances.folders]
//! modded = "/games/modded"
//! ```
//!
//! Both keys are optional and came after version 1 of the file, which stays version 1: a build that does not know them
//! leaves them alone. The Instance in `storage.root` is always in the list, by the name `default`, and is the current
//! one as long as `current` does not name another. Which Profile is active is not here but in the Instance's own file.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use nvplay_install::{Places, Platform};

use crate::env::{Env, KnownInstance};

/// The file's name inside the configuration folder.
pub const FILE_NAME: &str = "config.toml";

/// The variable that names the configuration folder instead of the platform's own.
pub const FOLDER_ENV: &str = "RAUL_CONFIG_DIR";

/// The name of the Instance that lives in `storage.root`.
pub const INSTANCE_NAME: &str = "default";

/// The folder under `storage.root` that holds the Instance.
const INSTANCE_FOLDER: &str = "instance";

/// The newest version of the file this build reads.
const SCHEMA_VERSION: i64 = 1;

/// The keys of the file that jobs read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// `game.newvegas`.
    pub new_vegas: Option<PathBuf>,
    /// `game.fallout3`.
    pub fallout3: Option<PathBuf>,
    /// `storage.root`.
    pub storage_root: Option<PathBuf>,
    /// `instances.folders`: the folder of each Instance by its name.
    pub instances: BTreeMap<String, PathBuf>,
    /// `instances.current`: the name of the current Instance.
    pub current_instance: Option<String>,
}

/// Reads the keys of a settings file from its text.
///
/// # Errors
///
/// A sentence when the text is not TOML, has a `schema_version` that is not one this build reads, holds a key that is
/// not a path, or has a list of Instances with a name that cannot be typed or a folder that is not absolute.
pub fn parse(text: &str) -> Result<Settings, String> {
    let table: toml::Table = text.parse().map_err(|error| format!("{error}"))?;
    match table.get("schema_version") {
        None => {}
        Some(toml::Value::Integer(version)) if *version == SCHEMA_VERSION => {}
        Some(toml::Value::Integer(version)) if *version > SCHEMA_VERSION => {
            return Err(format!(
                "schema_version {version} is newer than this raul reads ({SCHEMA_VERSION})"
            ));
        }
        Some(other) => {
            return Err(format!(
                "schema_version {other} is not a version this raul knows"
            ));
        }
    }
    let key = |section: &str, field: &str| -> Result<Option<PathBuf>, String> {
        let Some(found) = table.get(section) else {
            return Ok(None);
        };
        let section_table = found
            .as_table()
            .ok_or_else(|| format!("[{section}] is not a table"))?;
        match section_table.get(field) {
            None => Ok(None),
            Some(toml::Value::String(path)) => Ok(Some(PathBuf::from(path))),
            Some(_) => Err(format!("{section}.{field} is not a path")),
        }
    };
    let (instances, current_instance) = instances(&table)?;
    Ok(Settings {
        new_vegas: key("game", "newvegas")?,
        fallout3: key("game", "fallout3")?,
        storage_root: key("storage", "root")?,
        instances,
        current_instance,
    })
}

/// The list of Instances and the name of the current one.
fn instances(table: &toml::Table) -> Result<(BTreeMap<String, PathBuf>, Option<String>), String> {
    let Some(section) = table.get("instances") else {
        return Ok((BTreeMap::new(), None));
    };
    let section = section.as_table().ok_or("[instances] is not a table")?;
    let current = match section.get("current") {
        None => None,
        Some(toml::Value::String(name)) => Some(name.clone()),
        Some(_) => return Err("instances.current is not a name".to_owned()),
    };
    let mut folders = BTreeMap::new();
    if let Some(list) = section.get("folders") {
        let list = list
            .as_table()
            .ok_or("[instances.folders] is not a table")?;
        for (name, folder) in list {
            if name.trim() != name || name.is_empty() || name.contains(char::is_control) {
                return Err(format!(
                    "instances.folders: {name:?} cannot be the name of an Instance"
                ));
            }
            let folder = folder
                .as_str()
                .map(PathBuf::from)
                .ok_or_else(|| format!("instances.folders.{name} is not a path"))?;
            if !folder.is_absolute() {
                return Err(format!("instances.folders.{name} is not an absolute path"));
            }
            folders.insert(name.clone(), folder);
        }
    }
    Ok((folders, current))
}

/// The configuration folder, from the value of `var` for a name: `RAUL_CONFIG_DIR`, else `raul` under the
/// platform's own folder. Only an absolute folder counts.
#[must_use]
pub fn config_folder(
    var: impl Fn(&str) -> Option<OsString>,
    platform: Platform,
) -> Option<PathBuf> {
    let get = |name: &str| {
        var(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    if let Some(folder) = get(FOLDER_ENV) {
        return Some(folder).filter(|folder| folder.is_absolute());
    }
    let base = match platform {
        Platform::Windows => get("APPDATA"),
        Platform::MacOs => get("HOME").map(|home| home.join("Library/Application Support")),
        Platform::Linux => get("XDG_CONFIG_HOME")
            .filter(|folder| folder.is_absolute())
            .or_else(|| get("HOME").map(|home| home.join(".config"))),
    };
    base.filter(|folder| folder.is_absolute())
        .map(|folder| folder.join("raul"))
}

/// The [`Env`] that `settings` mean. `file` is where they were read from, `places` where to look for the game.
#[must_use]
pub fn env_from(
    settings: &Settings,
    file: Option<PathBuf>,
    problem: Option<String>,
    places: Option<Places>,
) -> Env {
    let mut env = Env {
        settings_file: file,
        settings_problem: problem,
        known_game_folders: [&settings.new_vegas, &settings.fallout3]
            .into_iter()
            .flatten()
            .cloned()
            .collect(),
        places,
        ..Env::default()
    };
    let mut instances = settings.instances.clone();
    let mut current = settings.current_instance.clone();
    if let Some(root) = &settings.storage_root {
        // An entry of the list with this name says where the Instance is; `storage.root` is the older way to say it.
        instances
            .entry(INSTANCE_NAME.to_owned())
            .or_insert_with(|| root.join(INSTANCE_FOLDER));
        current.get_or_insert_with(|| INSTANCE_NAME.to_owned());
    }
    env.current_instance = current;
    env.instances = instances
        .into_iter()
        .map(|(name, folder)| KnownInstance { name, folder })
        .collect();
    env
}

fn platform() -> Platform {
    if cfg!(windows) {
        Platform::Windows
    } else if cfg!(target_os = "macos") {
        Platform::MacOs
    } else {
        Platform::Linux
    }
}

/// Reads `file`. A missing file is empty settings.
fn read(file: &Path) -> Result<Settings, String> {
    match std::fs::read_to_string(file) {
        Ok(text) => parse(&text).map_err(|why| format!("{}: {why}", file.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(error) => Err(format!("{}: {error}", file.display())),
    }
}

/// The [`Env`] of this machine: its settings file, read now, and its usual places for the game.
#[must_use]
pub fn load_env() -> Env {
    let file = config_folder(|name| std::env::var_os(name), platform()).map(|f| f.join(FILE_NAME));
    let (settings, problem) = match file.as_deref().map(read) {
        Some(Ok(settings)) => (settings, None),
        Some(Err(problem)) => (Settings::default(), Some(problem)),
        None => (Settings::default(), None),
    };
    Env {
        logs: Some(nvdiag_api::default_folder()),
        ..env_from(&settings, file, problem, Some(Places::from_environment()))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let map: BTreeMap<String, OsString> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), OsString::from(v)))
            .collect();
        move |name| map.get(name).cloned()
    }

    #[test]
    fn the_three_keys_are_read_and_unknown_keys_are_ignored() {
        let settings = parse(
            "schema_version = 1\nfuture = 3\n[game]\nnewvegas = \"/g/nv\"\nfallout3 = \"/g/f3\"\n[storage]\nroot = \"/s\"\n[ttw]\npackage = \"/p\"\n",
        )
        .unwrap();
        assert_eq!(
            settings,
            Settings {
                new_vegas: Some(PathBuf::from("/g/nv")),
                fallout3: Some(PathBuf::from("/g/f3")),
                storage_root: Some(PathBuf::from("/s")),
                ..Settings::default()
            }
        );
        assert_eq!(parse("").unwrap(), Settings::default());
    }

    #[test]
    fn a_newer_or_odd_schema_version_and_a_key_that_is_not_a_path_are_refused() {
        assert!(parse("schema_version = 2").unwrap_err().contains("newer"));
        assert!(
            parse("schema_version = 0")
                .unwrap_err()
                .contains("not a version")
        );
        assert!(
            parse("schema_version = \"1\"")
                .unwrap_err()
                .contains("not a version")
        );
        assert_eq!(
            parse("[game]\nnewvegas = 3").unwrap_err(),
            "game.newvegas is not a path"
        );
        assert_eq!(parse("game = 3").unwrap_err(), "[game] is not a table");
        assert!(parse("this is not toml").is_err());
    }

    #[test]
    fn the_configuration_folder_follows_the_environment_of_each_platform() {
        // "Absolute" is the host's own rule: `/x` is absolute on Unix and has no drive on Windows, so the
        // folders here are built under a root that is absolute wherever the test runs.
        let root = if cfg!(windows) { r"C:\" } else { "/" };
        let text = |rest: &str| {
            PathBuf::from(root)
                .join(rest)
                .to_string_lossy()
                .into_owned()
        };
        let abs = |rest: &str| PathBuf::from(root).join(rest);
        let (x, h, xdg, ad) = (text("x"), text("h"), text("xdg"), text("ad"));
        let dir = |pairs: &[(&str, &str)], platform| config_folder(vars(pairs), platform);
        assert_eq!(
            dir(
                &[("RAUL_CONFIG_DIR", x.as_str()), ("HOME", h.as_str())],
                Platform::Linux
            ),
            Some(abs("x"))
        );
        assert_eq!(dir(&[("RAUL_CONFIG_DIR", "rel")], Platform::Linux), None);
        assert_eq!(
            dir(
                &[("XDG_CONFIG_HOME", xdg.as_str()), ("HOME", h.as_str())],
                Platform::Linux
            ),
            Some(abs("xdg").join("raul"))
        );
        assert_eq!(
            dir(&[("HOME", h.as_str())], Platform::Linux),
            Some(abs("h").join(".config").join("raul"))
        );
        assert_eq!(
            dir(&[("HOME", h.as_str())], Platform::MacOs),
            Some(
                abs("h")
                    .join("Library")
                    .join("Application Support")
                    .join("raul")
            )
        );
        assert_eq!(
            dir(&[("APPDATA", ad.as_str())], Platform::Windows),
            Some(abs("ad").join("raul"))
        );
        if cfg!(windows) {
            // The Windows rule itself: a rooted folder without a drive is not absolute there, so it is refused.
            assert_eq!(dir(&[("RAUL_CONFIG_DIR", "/x")], Platform::Windows), None);
            assert_eq!(dir(&[("APPDATA", "/ad")], Platform::Windows), None);
        }
        assert_eq!(dir(&[], Platform::Linux), None);
        assert_eq!(dir(&[("HOME", "")], Platform::Linux), None);
    }

    #[test]
    fn the_settings_become_known_game_folders_and_one_instance_that_is_current() {
        let settings = Settings {
            new_vegas: Some(PathBuf::from("/g/nv")),
            fallout3: None,
            storage_root: Some(PathBuf::from("/s")),
            ..Settings::default()
        };
        let env = env_from(&settings, Some(PathBuf::from("/c/config.toml")), None, None);
        assert_eq!(env.known_game_folders, [PathBuf::from("/g/nv")]);
        assert_eq!(
            env.instances,
            [KnownInstance {
                name: "default".to_owned(),
                folder: PathBuf::from("/s/instance")
            }]
        );
        assert_eq!(env.current_instance.as_deref(), Some("default"));
        assert_eq!(env.settings_file, Some(PathBuf::from("/c/config.toml")));
        let empty = env_from(&Settings::default(), None, Some("bad".to_owned()), None);
        assert_eq!(empty.instances, Vec::new());
        assert_eq!(empty.current_instance, None);
        assert_eq!(empty.settings_problem.as_deref(), Some("bad"));
    }

    /// A folder that is absolute on the machine that runs the test.
    fn abs(rest: &str) -> PathBuf {
        PathBuf::from(if cfg!(windows) { r"C:\" } else { "/" }).join(rest)
    }

    /// A settings file with `head`, and the folders of `list` as the list of Instances.
    fn listed(head: &str, list: &[(&str, &Path)]) -> Result<Settings, String> {
        use std::fmt::Write as _;
        let mut text = format!("{head}\n[instances.folders]\n");
        for (name, folder) in list {
            writeln!(text, "'{name}' = '{}'", folder.display()).unwrap();
        }
        parse(&text)
    }

    fn known(settings: &Settings) -> (Vec<(String, PathBuf)>, Option<String>) {
        let env = env_from(settings, None, None, None);
        let instances = env.instances.into_iter().map(|i| (i.name, i.folder));
        (instances.collect(), env.current_instance)
    }

    #[test]
    fn the_list_of_instances_is_read_with_the_current_one_and_stays_version_1() {
        let (a, b) = (abs("a"), abs("b"));
        let settings = listed(
            "schema_version = 1\n[instances]\ncurrent = 'Two of Them'",
            &[("one", &a), ("Two of Them", &b)],
        )
        .unwrap();
        assert_eq!(
            known(&settings),
            (
                vec![("Two of Them".to_owned(), b), ("one".to_owned(), a)],
                Some("Two of Them".to_owned())
            )
        );
    }

    #[test]
    fn the_instance_in_the_storage_root_stays_known_and_current_next_to_a_list() {
        let (a, s) = (abs("a"), abs("s"));
        let root = format!("[storage]\nroot = '{}'", s.display());
        let default = ("default".to_owned(), s.join("instance"));
        let more = ("more".to_owned(), a.clone());
        let settings = listed(&root, &[("more", &a)]).unwrap();
        assert_eq!(
            known(&settings),
            (vec![default, more], Some("default".to_owned()))
        );
        // The list may say that `default` is somewhere else.
        let settings = listed(&root, &[("default", &a)]).unwrap();
        assert_eq!(known(&settings).0, [("default".to_owned(), a.clone())]);
        // Without a storage root there is no `default`, and one that is not chosen is not the current one.
        let settings = listed("", &[("more", &a)]).unwrap();
        assert_eq!(known(&settings), (vec![("more".to_owned(), a)], None));
    }

    #[test]
    fn a_list_of_instances_that_makes_no_sense_is_refused() {
        for (text, why) in [
            ("instances = 3", "[instances] is not a table"),
            (
                "[instances]\ncurrent = 3",
                "instances.current is not a name",
            ),
            (
                "[instances]\nfolders = 3",
                "[instances.folders] is not a table",
            ),
            (
                "[instances.folders]\na = 3",
                "instances.folders.a is not a path",
            ),
            (
                "[instances.folders]\na = 'rel'",
                "instances.folders.a is not an absolute path",
            ),
            (
                "[instances.folders]\n'' = 'rel'",
                "instances.folders: \"\" cannot be the name of an Instance",
            ),
            (
                "[instances.folders]\n' a' = 'rel'",
                "instances.folders: \" a\" cannot be the name of an Instance",
            ),
        ] {
            assert_eq!(parse(text).unwrap_err(), why, "{text}");
        }
    }

    #[test]
    fn a_settings_file_is_read_from_disk_and_a_missing_one_is_empty() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join(FILE_NAME);
        assert_eq!(read(&file).unwrap(), Settings::default());
        std::fs::write(&file, "[storage]\nroot = \"/s\"\n").unwrap();
        assert_eq!(read(&file).unwrap().storage_root, Some(PathBuf::from("/s")));
        std::fs::write(&file, "[storage]\nroot = 4\n").unwrap();
        let problem = read(&file).unwrap_err();
        assert!(
            problem.starts_with(&file.display().to_string()),
            "{problem}"
        );
        assert!(
            read(temp.path()).is_err(),
            "a folder is not a settings file"
        );
    }
}
