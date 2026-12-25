// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Reading the settings file: an on-disk document with an integer `schema_version` (ADR-0009). A file with a newer
//! version is refused. [`super::SettingsText`] writes it.

use std::fmt;
use std::path::{Path, PathBuf};

use nvplay_install::{Game, inspect_folder};

use super::{Key, SCHEMA_VERSION};

/// The file's name inside the configuration folder.
pub const FILE_NAME: &str = "config.toml";

/// The variable that names the configuration folder instead of the platform's own (for tests and portable setups).
pub const FOLDER_ENV: &str = "RAUL_CONFIG_DIR";

/// The Toolbox's configuration folder: `$RAUL_CONFIG_DIR`, else `raul` under the platform's configuration folder
/// (`$XDG_CONFIG_HOME` or `~/.config`, `%APPDATA%`, `~/Library/Application Support`). `None` when the environment
/// names no absolute folder (a relative fallback would scatter files across working folders).
#[must_use]
pub fn folder() -> Option<PathBuf> {
    crate::sandbox::guard_env(unchecked_folder())
}

fn unchecked_folder() -> Option<PathBuf> {
    let env = |k| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = env(FOLDER_ENV) {
        return Some(dir).filter(|d| d.is_absolute());
    }
    let base = if cfg!(windows) {
        env("APPDATA")
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        env("XDG_CONFIG_HOME")
            .filter(|d| d.is_absolute())
            .or_else(|| env("HOME").map(|h| h.join(".config")))
    };
    base.filter(|b| b.is_absolute()).map(|b| b.join("raul"))
}

/// The configuration file under [`folder`].
#[must_use]
pub fn default_file() -> Option<PathBuf> {
    folder().map(|f| f.join(FILE_NAME))
}

/// Why the configuration could not be read, changed or written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// The file's `schema_version` is newer than this build reads.
    NewerSchema {
        /// The file.
        file: PathBuf,
        /// Its version.
        found: i64,
    },
    /// The file cannot be read or is not a configuration file.
    Unreadable(String),
    /// The file could not be written.
    WriteFailed(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::NewerSchema { file, found } => write!(
                f,
                "{} has schema_version {found}; this raul reads {SCHEMA_VERSION}. Update raul; the file was left as it is",
                file.display()
            ),
            ConfigError::Unreadable(why) | ConfigError::WriteFailed(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for ConfigError {}

/// The configuration as read from its file.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    file: PathBuf,
    table: toml::Table,
}

/// The folder under `storage.root` that holds the Instance.
pub const INSTANCE_FOLDER: &str = "instance";

impl Config {
    /// Read `file`. A missing file is an empty configuration (no key set).
    ///
    /// # Errors
    ///
    /// [`ConfigError::NewerSchema`] when the file's `schema_version` is newer than this build reads, and
    /// [`ConfigError::Unreadable`] when it cannot be read, is not TOML, or holds a known key that is not a path.
    pub fn load(file: &Path) -> Result<Config, ConfigError> {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => {
                return Err(ConfigError::Unreadable(format!("{}: {e}", file.display())));
            }
        };
        let table: toml::Table = text
            .parse()
            .map_err(|e| ConfigError::Unreadable(format!("{}: {e}", file.display())))?;
        // Version 1 is the first: a file without a version is read as version 1, a newer one is refused, and
        // anything else (0, a negative number, a string) is not a file this raul wrote.
        match table.get("schema_version") {
            None => {}
            Some(toml::Value::Integer(v)) if *v == i64::from(SCHEMA_VERSION) => {}
            Some(toml::Value::Integer(v)) if *v > i64::from(SCHEMA_VERSION) => {
                return Err(ConfigError::NewerSchema {
                    file: file.to_path_buf(),
                    found: *v,
                });
            }
            Some(other) => {
                return Err(ConfigError::Unreadable(format!(
                    "{}: schema_version {other} is not a version this raul knows",
                    file.display()
                )));
            }
        }
        let config = Config {
            file: file.to_path_buf(),
            table,
        };
        for key in Key::ALL {
            config.stored(key)?;
        }
        Ok(config)
    }

    fn stored(&self, key: Key) -> Result<Option<PathBuf>, ConfigError> {
        let (table, field) = key.location();
        let Some(section) = self.table.get(table) else {
            return Ok(None);
        };
        let not_a_path = || {
            ConfigError::Unreadable(format!(
                "{}: {} is not a path",
                self.file.display(),
                key.name()
            ))
        };
        let section = section.as_table().ok_or_else(|| {
            ConfigError::Unreadable(format!("{}: [{table}] is not a table", self.file.display()))
        })?;
        match section.get(field) {
            None => Ok(None),
            Some(toml::Value::String(s)) => Ok(Some(PathBuf::from(s))),
            Some(_) => Err(not_a_path()),
        }
    }

    /// The Instance folder, `<storage.root>/instance`, when the file names a storage folder.
    #[must_use]
    pub fn instance(&self) -> Option<PathBuf> {
        Some(self.get(Key::StorageRoot)?.join(INSTANCE_FOLDER))
    }

    /// The folder of `key`, when the file names one.
    #[must_use]
    pub fn get(&self, key: Key) -> Option<PathBuf> {
        self.stored(key).ok().flatten()
    }
}

/// Check `value` for `key` and return it as an absolute path (a relative one is taken against the working folder).
///
/// - `game.newvegas` and `game.fallout3`: a folder that [`inspect_folder`] finds that game in.
/// - `storage.root`: not an existing file (the folder is created when something is stored in it).
///
/// # Errors
///
/// Why the value is refused, for people.
pub fn check(key: Key, value: &Path) -> Result<PathBuf, String> {
    if value.as_os_str().is_empty() {
        return Err(format!("{} needs a path", key.name()));
    }
    let path = std::path::absolute(value).map_err(|e| format!("{}: {e}", value.display()))?;
    match key {
        Key::GameNewVegas | Key::GameFallout3 => {
            let (wanted, title) = if key == Key::GameNewVegas {
                (Game::NewVegas, "Fallout: New Vegas")
            } else {
                (Game::Fallout3, "Fallout 3")
            };
            match inspect_folder(&path) {
                Some(copy) if copy.game == wanted => Ok(path),
                Some(_) => Err(format!(
                    "{} holds the other game, not {title}",
                    path.display()
                )),
                None => Err(format!(
                    "{} is not a {title} folder: there is no game in it",
                    path.display()
                )),
            }
        }
        Key::StorageRoot if path.exists() && !path.is_dir() => Err(format!(
            "{} is a file; storage.root must be a folder",
            path.display()
        )),
        Key::StorageRoot => Ok(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_key_is_read_from_its_own_place_and_one_that_is_not_there_has_no_folder() {
        let dir = nvdata_testkit::TempDir::new("config-keys");
        let file = dir.path().join("config.toml");
        let text = "schema_version = 1\n[game]\nnewvegas = \"nv\"\n[storage]\nroot = \"store\"\n";
        std::fs::write(&file, text).unwrap();
        let config = Config::load(&file).unwrap();
        assert_eq!(config.get(Key::GameNewVegas), Some(PathBuf::from("nv")));
        assert_eq!(config.get(Key::GameFallout3), None);
        assert_eq!(config.get(Key::StorageRoot), Some(PathBuf::from("store")));
    }

    #[test]
    fn a_relative_folder_is_kept_as_an_absolute_one() {
        let folder = Path::new("made-up").join("storage");
        let kept = check(Key::StorageRoot, &folder).unwrap();
        assert!(kept.is_absolute() && kept.ends_with(&folder), "{kept:?}");
        assert!(check(Key::StorageRoot, Path::new("")).is_err());
        assert!(check(Key::GameNewVegas, &folder).is_err());
    }
}
