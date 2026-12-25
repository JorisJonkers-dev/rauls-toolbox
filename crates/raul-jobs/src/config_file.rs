// SPDX-License-Identifier: GPL-3.0-only

//! Raul's settings file as an [`Env`]. This is the edge: it reads the environment and the file. What the file means
//! is decided by pure functions ([`parse`], [`config_folder`], [`env_from`]) that the tests call with text.
//!
//! The file is `config.toml` in Raul's configuration folder, the one `raul config set` writes. Only the keys that
//! a job reads are read here: `game.newvegas`, `game.fallout3`, `storage.root`, `backup.automatic` (true without the
//! key) and the list of Instances:
//!
//! ```toml
//! [instances]
//! current = "modded"
//!
//! [instances.folders]
//! modded = "/games/modded"
//! ```
//!
//! The keys of `[instances]` and `[backup]` are optional and came after version 1 of the file, which stays version 1: a build that does not know them
//! leaves them alone. The Instance in `storage.root` is always in the list, by the name `default`, and is the current
//! one as long as `current` does not name another. Which Profile is active is not here but in the Instance's own file.
//!
//! [`NewInstance`] adds an Instance to the list, for a job that makes one in a folder that it is told. It changes lines of
//! the text and leaves the others as they are, because the file is the player's: their comments, their order and the keys
//! that this build does not know stay.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use nvbase_files::{Atomic, OsFs, SystemLock};
use nvbase_jobs::Failure;
use nvmod_instance::NvmodInstance;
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

/// How long a change of the file waits for another program that changes it. That takes a moment only.
const PATIENCE: Duration = Duration::from_secs(5);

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
    /// `backup.automatic`: whether a backup is made by itself before a change of the lists of a Profile.
    pub automatic_backup: Option<bool>,
}

/// Reads the keys of a settings file from its text.
///
/// # Errors
///
/// A sentence when the text is not TOML, has a `schema_version` that is not one this build reads, holds a key that is
/// not a path or a switch, or has a list of Instances with a name that cannot be typed or a folder that is not absolute.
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
    let automatic_backup = match table.get("backup").map(toml::Value::as_table) {
        None => None,
        Some(None) => return Err("[backup] is not a table".to_owned()),
        Some(Some(section)) => match section.get("automatic") {
            None => None,
            Some(toml::Value::Boolean(on)) => Some(*on),
            Some(_) => return Err("backup.automatic is neither true nor false".to_owned()),
        },
    };
    let (instances, current_instance) = instances(&table)?;
    Ok(Settings {
        new_vegas: key("game", "newvegas")?,
        fallout3: key("game", "fallout3")?,
        storage_root: key("storage", "root")?,
        instances,
        current_instance,
        automatic_backup,
    })
}

/// Whether a person can type `name` for an Instance.
fn can_be_a_name(name: &str) -> bool {
    !name.is_empty() && name.trim() == name && !name.contains(char::is_control)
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
            if !can_be_a_name(name) {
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
        automatic_backup: settings.automatic_backup.unwrap_or(true),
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

/// `text` with `key = value` in the table `table`: the line of the key is changed, or one is added under the header of
/// the table, or the table is added at the end. `key` and `value` are TOML. It knows only the usual way to write a
/// file, so the caller checks the result.
fn put(text: &str, table: &str, key: &str, value: &str) -> String {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let header = format!("[{table}]");
    let of_header = |line: &String| line.split('#').next().map(str::trim) == Some(&header);
    if let Some(at) = lines.iter().position(of_header) {
        let body = &lines[at + 1..];
        let length = body
            .iter()
            .position(|line| line.trim_start().starts_with('['))
            .unwrap_or(body.len());
        let found = body[..length].iter().position(|line| {
            line.split_once('=')
                .is_some_and(|(name, _)| name.trim() == key)
        });
        if let Some(found) = found {
            let line = &mut lines[at + 1 + found];
            // The comment begins at the first `#` that has a whole value before it.
            let comment = line
                .match_indices('#')
                .map(|(from, _)| from)
                .find(|from| line[..*from].parse::<toml::Table>().is_ok())
                .map_or_else(String::new, |from| format!(" {}", &line[from..]));
            *line = format!("{key} = {value}{comment}");
        } else {
            lines.insert(at + 1, format!("{key} = {value}"));
        }
    } else {
        if lines.last().is_some_and(|line| !line.is_empty()) {
            lines.push(String::new());
        }
        lines.extend([header, format!("{key} = {value}")]);
    }
    lines.join(end) + end
}

/// Whether both paths lead to one folder. Folders that are not there are compared by their paths.
fn same_folder(one: &Path, other: &Path) -> bool {
    one == other
        || std::fs::canonicalize(one)
            .is_ok_and(|one| std::fs::canonicalize(other).is_ok_and(|other| one == other))
}

/// Whether `folder` is `other` or lies in it. Links are followed where the folders exist.
fn is_in(folder: &Path, other: &Path) -> bool {
    folder.ancestors().any(|above| same_folder(above, other))
}

/// Why a new Instance cannot go to `folder`, seen from the Instances that are there: two that share files would break each
/// other. What else a folder has to be, such as not there yet and not in the game, the jobs that make an Instance check.
fn taken(instances: &[KnownInstance], folder: &Path) -> Option<String> {
    for other in instances {
        let name = &other.name;
        let at = folder.display();
        // Two names for one Instance would make it look like two.
        if same_folder(&other.folder, folder) {
            return Some(format!(
                "{at} is already the Instance `{name}`; use that name"
            ));
        }
        if is_in(folder, &other.folder) {
            return Some(format!(
                "{at} is inside the Instance `{name}`; choose another folder"
            ));
        }
        if is_in(&other.folder, folder) {
            return Some(format!(
                "the Instance `{name}` is inside {at}; choose another folder"
            ));
        }
    }
    let above = folder.ancestors().skip(1);
    above
        .into_iter()
        .find(|above| NvmodInstance::is_instance(above))
        .map(|above| {
            format!(
                "{} is inside the Instance in {}; choose another folder",
                folder.display(),
                above.display()
            )
        })
}

/// `folder` from the root of the disk, as the settings hold it. A `..` is followed, because everything else compares
/// folders by their parts.
///
/// # Errors
///
/// A refusal when a `..` comes after a folder that is not there.
pub(crate) fn whole(folder: &Path) -> Result<PathBuf, Failure> {
    let refused = |error: std::io::Error| {
        Failure::refused(format!("{} is no folder: {error}", folder.display()))
    };
    let absolute = std::path::absolute(folder).map_err(refused)?;
    let parts: Vec<_> = absolute.components().collect();
    let up = parts
        .iter()
        .rposition(|part| *part == std::path::Component::ParentDir);
    let Some(up) = up else {
        return Ok(parts.iter().collect());
    };
    let there: PathBuf = parts[..=up].iter().collect();
    let there = std::fs::canonicalize(there).map_err(refused)?;
    Ok(there.join(parts[up + 1..].iter().collect::<PathBuf>()))
}

/// The settings `text` with the Instance `name` in `folder` in the list, and as the current one.
fn with_instance(text: &str, name: &str, folder: &Path) -> Result<String, String> {
    let settings = parse(text)?;
    if !can_be_a_name(name) {
        return Err(format!("{name:?} cannot be the name of an Instance"));
    }
    let path = folder
        .to_str()
        .filter(|_| folder.is_absolute())
        .ok_or_else(|| {
            format!(
                "{} is not a whole path that the settings can hold",
                folder.display()
            )
        })?;
    let instances = env_from(&settings, None, None, None).instances;
    let known = instances.iter().find(|instance| instance.name == name);
    if let Some(other) = known.filter(|instance| !same_folder(&instance.folder, folder)) {
        return Err(format!(
            "there is already an Instance `{name}`, in {}; choose another name",
            other.folder.display()
        ));
    }
    if known.is_none()
        && let Some(why) = taken(&instances, folder)
    {
        return Err(why);
    }
    let value = |text: &str| toml::Value::String(text.to_owned());
    let mut wanted: toml::Table = text.parse().map_err(|error| format!("{error}"))?;
    let mut changed = text.to_owned();
    let section = wanted
        .entry("instances")
        .or_insert_with(|| toml::Table::new().into())
        .as_table_mut()
        .ok_or("[instances] is not a table")?;
    if known.is_none() {
        let list = section
            .entry("folders")
            .or_insert_with(|| toml::Table::new().into())
            .as_table_mut()
            .ok_or("[instances.folders] is not a table")?;
        list.insert(name.to_owned(), value(path));
        let (key, path) = (value(name).to_string(), value(path).to_string());
        changed = put(&changed, "instances.folders", &key, &path);
    }
    if settings.current_instance.as_deref() != Some(name) {
        section.insert("current".to_owned(), value(name));
        changed = put(&changed, "instances", "current", &value(name).to_string());
    }
    // The text may be written in a way that `put` does not know. Only the change that was meant may come out of it.
    if changed.parse::<toml::Table>().ok().as_ref() != Some(&wanted) {
        return Err(format!(
            "the list of Instances is written in a way that cannot be added to; add {} = {} under [instances.folders] yourself",
            value(name),
            value(path)
        ));
    }
    Ok(changed)
}

/// The text of `file`, or nothing when there is no such file.
fn text_of(file: &Path) -> Result<Option<String>, Failure> {
    match std::fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Failure::failed(format!("{}: {error}", file.display()))),
    }
}

/// An Instance for the list in the settings, where it is also the current one: worked out by [`NewInstance::plan`],
/// written by [`NewInstance::write`], and taken back by [`NewInstance::undo`] when the Instance could not be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewInstance {
    file: PathBuf,
    before: Option<String>,
    after: String,
    line: String,
}

impl NewInstance {
    /// Works out how the settings file of `env` lists the Instance `name` in `folder`. It writes nothing. An Instance
    /// that is in the list already with this folder only becomes the current one.
    ///
    /// # Errors
    ///
    /// A refusal when the machine has no place for the settings, when the file cannot be read or added to, when the
    /// name is of an Instance in another folder or cannot be a name, and when the folder is not absolute, is in the
    /// list under another name, or lies in another Instance or around one.
    pub fn plan(env: &Env, name: &str, folder: &Path) -> Result<Self, Failure> {
        let file = env.settings_file.as_ref().ok_or_else(|| {
            Failure::refused(
                "this machine has no place for Raul's settings, so no Instance can be listed",
            )
        })?;
        // A link to the file stays a link: what it points to is replaced.
        let file = std::fs::canonicalize(file).unwrap_or_else(|_| file.clone());
        let before = text_of(&file)?;
        let text = before.as_deref().unwrap_or("schema_version = 1\n");
        let after = with_instance(text, name, folder)
            .map_err(|why| Failure::refused(format!("{}: {why}", file.display())))?;
        let is_listed = parse(text).is_ok_and(|settings| {
            let known = env_from(&settings, None, None, None).instances;
            known.iter().any(|instance| instance.name == name)
        });
        let line = if is_listed {
            format!(
                "make the Instance `{name}` the current one in the settings ({})",
                file.display()
            )
        } else {
            format!(
                "add the Instance `{name}` in {} to the settings ({}), as the current one",
                folder.display(),
                file.display()
            )
        };
        Ok(Self {
            file,
            before,
            after,
            line,
        })
    }

    /// What [`NewInstance::write`] would do, for a plan. None when the settings say it all already.
    #[must_use]
    pub fn line(&self) -> Option<&str> {
        self.changes().then_some(self.line.as_str())
    }

    fn changes(&self) -> bool {
        self.before.as_ref() != Some(&self.after)
    }

    /// Writes the settings file, in one step. It writes nothing when there is nothing to change.
    ///
    /// # Errors
    ///
    /// A refusal when the file has changed since the plan or another program is changing it, and a failure when it
    /// cannot be written.
    pub fn write(&self) -> Result<(), Failure> {
        if !self.changes() {
            return Ok(());
        }
        self.replace(self.before.as_deref(), Some(&self.after), PATIENCE, || ())
    }

    /// Puts the settings file back as it was before [`NewInstance::write`].
    ///
    /// # Errors
    ///
    /// A refusal when the file has changed since it was written or another program is changing it, and a failure when
    /// it cannot be written.
    pub fn undo(&self) -> Result<(), Failure> {
        if !self.changes() {
            return Ok(());
        }
        self.replace(Some(&self.after), self.before.as_deref(), PATIENCE, || ())
    }

    /// Replaces the text `from` by `to`. Between the look at the file and the change no other program changes it: they
    /// take the same lock, for which this waits up to `limit`. A test acts as another program in `meanwhile`.
    fn replace(
        &self,
        from: Option<&str>,
        to: Option<&str>,
        limit: Duration,
        meanwhile: impl FnOnce(),
    ) -> Result<(), Failure> {
        let failed = |error: String| Failure::failed(format!("{}: {error}", self.file.display()));
        if let Some(folder) = self.file.parent() {
            std::fs::create_dir_all(folder).map_err(|error| failed(error.to_string()))?;
        }
        let lock = self.file.with_file_name(format!(".{FILE_NAME}.lock"));
        let taken = SystemLock::take_within(&lock, limit)
            .map_err(|error| Failure::failed(format!("{}: {error}", lock.display())))?;
        let Some(_alone) = taken else {
            return Err(Failure::refused(format!(
                "{} is being changed by another program, so it was left as it is; try again",
                self.file.display()
            )));
        };
        if text_of(&self.file)?.as_deref() != from {
            return Err(Failure::refused(format!(
                "{} was changed in the meantime, so it was left as it is",
                self.file.display()
            )));
        }
        meanwhile();
        match to {
            Some(text) => Atomic::new()
                .sync_dir()
                .write(&OsFs, &self.file, text.as_bytes())
                .map(|_| ())
                .map_err(|error| failed(error.io().to_string())),
            None => std::fs::remove_file(&self.file).map_err(|error| failed(error.to_string())),
        }
    }
}

/// The [`Env`] of this machine: its settings file, read now, and its usual places for the game.
#[must_use]
pub fn load_env() -> Env {
    let file = config_folder(|name| std::env::var_os(name), platform()).map(|f| f.join(FILE_NAME));
    load(file)
}

/// The environment of the player's programs, with the settings of `file`.
fn load(file: Option<PathBuf>) -> Env {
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
        assert_eq!(
            parse("[backup]\nautomatic = \"off\"").unwrap_err(),
            "backup.automatic is neither true nor false"
        );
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

    /// A settings file with this list.
    fn listing(list: &[(&str, &Path)]) -> String {
        let line = |(name, folder): &(&str, &Path)| format!("{name} = '{}'\n", folder.display());
        let lines: String = list.iter().map(line).collect();
        format!("[instances.folders]\n{lines}")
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
    fn an_instance_is_added_and_the_rest_of_the_file_stays() {
        let (a, b) = (abs("a"), abs("b # c"));
        let text = "# mine\nfuture = 3 # keep\n\n[instances] # my games\nnew = 1\ncurrent = 'o#e' # last\n\n[instances.folders]\n# the first\n'o#e' = '@'\n\n[game]\n"
            .replace('@', &a.display().to_string());
        let added = with_instance(&text, "Two of Them", &b).unwrap();
        let mut left: Vec<&str> = text.lines().collect();
        left.retain(|line| !added.lines().any(|other| other == *line));
        assert_eq!(
            left,
            ["current = 'o#e' # last"],
            "the one line that changed"
        );
        assert!(added.contains("= \"Two of Them\" # last\n"), "{added}");
        let (listed, current) = known(&parse(&added).unwrap());
        assert_eq!(current.as_deref(), Some("Two of Them"));
        assert_eq!(
            listed,
            [("Two of Them".to_owned(), b.clone()), ("o#e".to_owned(), a)]
        );
        // The ends of the lines stay as well, and the same Instance again changes nothing.
        let windows = with_instance(&text.replace('\n', "\r\n"), "Two of Them", &b).unwrap();
        assert_eq!(windows, added.replace('\n', "\r\n"));
        assert_eq!(with_instance(&added, "Two of Them", &b).unwrap(), added);
    }

    #[test]
    fn an_instance_that_cannot_be_added_is_refused_with_the_reason() {
        let (a, s) = (abs("a"), abs("s"));
        let listed = format!(
            "[storage]\nroot = '{}'\n[instances.folders]\none = '{}'\n",
            s.display(),
            a.display()
        );
        let odd = "instances = { folders = {} }\n";
        for (text, name, folder, why) in [
            (listed.as_str(), "one", &s, "already an Instance `one`"),
            (&listed, "default", &a, "already an Instance `default`"),
            (&listed, "two", &a, "already the Instance `one`"),
            (
                &listed,
                "two",
                &s.join("instance"),
                "already the Instance `default`",
            ),
            (&listed, " two", &a, "cannot be the name"),
            (&listed, "two", &PathBuf::from("rel"), "not a whole path"),
            (odd, "two", &a, "add \"two\" = "),
            ("schema_version = 2", "two", &a, "newer"),
        ] {
            let said = with_instance(text, name, folder).unwrap_err();
            assert!(said.contains(why), "{name}: {said}");
        }
        // The Instance of `storage.root` is known without a line in the list, and gets none.
        let current = with_instance(&listed, "default", &s.join("instance")).unwrap();
        assert_eq!(known(&parse(&current).unwrap()), {
            let one = ("one".to_owned(), a);
            let default = ("default".to_owned(), s.join("instance"));
            (vec![default, one], Some("default".to_owned()))
        });
        assert!(!current.contains("\"default\" ="), "{current}");
    }

    #[test]
    fn a_new_instance_shares_no_folder_with_another_one() {
        let temp = tempfile::tempdir().unwrap();
        let at = |name: &str| temp.path().join(name);
        std::fs::create_dir_all(at("made").join("mods")).unwrap();
        let text = listing(&[("made", &at("made")), ("later", &at("a").join("later"))]);
        let refused = |folder: &Path| with_instance(&text, "new", folder).unwrap_err();
        let inside = refused(&at("made").join("mods").join("new"));
        assert!(inside.contains("inside the Instance `made`"), "{inside}");
        let not_made = refused(&at("a").join("later").join("new"));
        assert!(not_made.contains("the Instance `later`"), "{not_made}");
        let around = refused(&at("a"));
        assert!(around.contains("`later` is inside"), "{around}");
        // One that the settings do not know, as other tools of Raul make them.
        std::fs::create_dir(at("other")).unwrap();
        std::fs::write(at("other").join(nvmod_instance::INSTANCE_FILE), "{}").unwrap();
        let unknown = refused(&at("other").join("new"));
        assert!(unknown.contains("inside the Instance in"), "{unknown}");
        with_instance(&text, "new", &at("a").join("new")).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn a_link_into_another_instance_is_followed() {
        let temp = tempfile::tempdir().unwrap();
        let (made, link) = (temp.path().join("made"), temp.path().join("link"));
        std::fs::create_dir(&made).unwrap();
        std::os::unix::fs::symlink(&made, &link).unwrap();
        let text = listing(&[("made", &made)]);
        let why = with_instance(&text, "new", &link.join("new")).unwrap_err();
        assert!(why.contains("inside the Instance `made`"), "{why}");
    }

    #[test]
    fn a_folder_is_kept_whole_and_a_way_up_is_followed() {
        let temp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(temp.path()).unwrap();
        std::fs::create_dir(root.join("there")).unwrap();
        let same = |folder: &Path, wanted: &Path| {
            let found = whole(folder).unwrap();
            assert!(found.is_absolute() && same_folder(found.parent().unwrap(), wanted));
            assert_eq!(found.file_name().unwrap(), "new");
        };
        same(&root.join("new"), &root);
        same(&root.join("there").join("..").join("new"), &root);
        same(Path::new("new"), &std::env::current_dir().unwrap());
        // Windows takes a way up without a look at the disk.
        if cfg!(unix) {
            let why = whole(&root.join("gone").join("..").join("new")).unwrap_err();
            assert!(why.summary.contains("is no folder"), "{why}");
        }
        assert!(whole(Path::new("")).is_err());
    }

    #[test]
    fn a_new_instance_says_what_it_does_to_the_settings() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join(FILE_NAME);
        let env = Env {
            settings_file: Some(file.clone()),
            ..Env::default()
        };
        let new = |name: &str| NewInstance::plan(&env, name, &temp.path().join(name)).unwrap();
        let first = new("one");
        let line = first.line().unwrap();
        assert!(line.starts_with("add the Instance `one` in "), "{line}");
        first.write().unwrap();
        assert_eq!(new("one").line(), None, "it is there, and the current one");
        new("two").write().unwrap();
        let back = new("one");
        let line = back.line().unwrap();
        assert!(
            line.starts_with("make the Instance `one` the current"),
            "{line}"
        );
        // Without a change there is nothing to write and nothing to take back.
        back.write().unwrap();
        let before = std::fs::read_to_string(&file).unwrap();
        let same = new("one");
        same.write().unwrap();
        same.undo().unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
    }

    #[test]
    fn a_new_instance_is_written_and_undone_and_never_over_a_change_of_someone_else() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("config").join(FILE_NAME);
        let env = Env {
            settings_file: Some(file.clone()),
            ..Env::default()
        };
        let new = NewInstance::plan(&env, "one", temp.path()).unwrap();
        assert!(!file.exists(), "a plan writes nothing");
        new.write().unwrap();
        let (listed, current) = known(&read(&file).unwrap());
        assert_eq!(listed, [("one".to_owned(), temp.path().to_owned())]);
        assert_eq!(current.as_deref(), Some("one"));
        assert!(new.write().is_err(), "it is not the file of the plan now");
        new.undo().unwrap();
        assert!(!file.exists(), "there was none before");

        std::fs::write(&file, "# mine\n").unwrap();
        let new = NewInstance::plan(&env, "one", temp.path()).unwrap();
        new.write().unwrap();
        std::fs::write(&file, "# changed\n").unwrap();
        let refused = new.undo().unwrap_err();
        assert!(refused.summary.contains("in the meantime"), "{refused}");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "# changed\n");

        let nowhere = NewInstance::plan(&Env::default(), "one", temp.path()).unwrap_err();
        assert!(nowhere.summary.contains("no place"), "{nowhere}");
    }

    #[test]
    fn two_programs_that_add_an_instance_at_the_same_moment_keep_both() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join(FILE_NAME);
        let env = Env {
            settings_file: Some(file.clone()),
            ..Env::default()
        };
        let folder = |name: &str| temp.path().join(name);
        let plan = |name: &str| NewInstance::plan(&env, name, &folder(name)).unwrap();
        let (one, two) = (plan("one"), plan("two"));
        // The second one comes when the first has looked at the file and has not changed it yet.
        let mut met = None;
        one.replace(None, Some(&one.after), Duration::ZERO, || {
            met = Some(two.replace(None, Some(&two.after), Duration::ZERO, || ()));
        })
        .unwrap();
        let refused = met.unwrap().unwrap_err();
        assert!(refused.summary.contains("another program"), "{refused}");
        plan("two").write().unwrap();
        let (listed, _) = known(&read(&file).unwrap());
        assert_eq!(
            listed,
            ["one", "two"].map(|name| (name.to_owned(), folder(name)))
        );
        let left = std::fs::read_dir(temp.path()).unwrap().count();
        assert_eq!(left, 1, "the lock is gone");
    }

    #[test]
    #[cfg(unix)]
    fn a_settings_file_behind_a_link_is_changed_and_the_link_stays() {
        let temp = tempfile::tempdir().unwrap();
        let (real, link) = (temp.path().join("real.toml"), temp.path().join(FILE_NAME));
        std::fs::write(&real, "# mine\n").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let env = Env {
            settings_file: Some(link.clone()),
            ..Env::default()
        };
        let new = NewInstance::plan(&env, "one", temp.path()).unwrap();
        new.write().unwrap();
        assert!(link.is_symlink());
        assert!(std::fs::read_to_string(&real).unwrap().contains("one"));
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

    #[test]
    fn a_program_of_the_player_reads_the_run_logs_from_their_folder() {
        let temp = tempfile::tempdir().unwrap();
        let env = load(Some(temp.path().join(FILE_NAME)));
        assert_eq!(env.logs, Some(nvdiag_api::default_folder()));
    }
}
