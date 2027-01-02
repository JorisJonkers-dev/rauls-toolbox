// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-instance
//! The Instance skeleton: a folder holding `nvmod-instance.json`, `mods/` and `profiles/`, separate from the base
//! copy it points at.

use crate::{detect_storefront, game_of};
use nvbase_files::{Atomic, FileSystem, OsFs};
use nvmod_core::games::{GameValues, values};
use nvmod_core::{Executable, Instance, LoadError, LoadedInstance, Target, load_instance};
use std::fmt;
use std::path::{Path, PathBuf};

/// The file that marks a folder as an nvmod Instance.
pub const INSTANCE_FILE: &str = "nvmod-instance.json";
/// The file in a profile folder that holds the Profile record (see `nvmod_core::Profile`).
pub const PROFILE_FILE: &str = "profile.json";
/// A profile has no Staging tree. Whoever knows a way to build one adds it to the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotStaged {
    /// The profile.
    pub profile: String,
}

impl std::fmt::Display for NotStaged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the Profile `{}` has no prepared mods, which the plugins are read from",
            self.profile
        )
    }
}

impl std::error::Error for NotStaged {}

/// The kind of journal that a schema migration writes: `raul instance undo` restores the old Instance file from it.
pub const KIND_MIGRATE: &str = "migrate";

/// Why an Instance could not be made or opened.
#[derive(Debug, PartialEq, Eq)]
pub enum InstanceError {
    /// The command is refused for a stated reason (exit code 2): nothing was written.
    Refused(String),
    /// The folder is not an Instance, or its file is unreadable.
    Invalid(String),
    /// A write failed; whatever was started has been removed.
    Io(String),
}

impl fmt::Display for InstanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InstanceError::Refused(s) | InstanceError::Invalid(s) | InstanceError::Io(s) => {
                f.write_str(s)
            }
        }
    }
}

impl std::error::Error for InstanceError {}

/// An nvmod Instance on disk.
#[derive(Debug, Clone)]
pub struct NvmodInstance {
    /// The Instance folder.
    pub root: PathBuf,
    /// Its configuration: the Instance record of `nvmod-instance.json`, at the current schema.
    pub config: Instance,
}

/// `path` made absolute, with the part that exists resolved through symbolic links.
fn resolve(path: &Path) -> PathBuf {
    let abs = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut rest = Vec::new();
    let mut head = abs.as_path();
    loop {
        if let Ok(real) = head.canonicalize() {
            let real = nvmod_core::plain_path(&real);
            return rest.iter().rev().fold(real, |p, name| p.join(name));
        }
        match (head.parent(), head.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_owned());
                head = parent;
            }
            _ => return abs,
        }
    }
}

impl NvmodInstance {
    /// Make an Instance skeleton at `root` for the base copy `base`, whose program says which game it is for.
    ///
    /// # Errors
    /// `Refused` when the base is not a folder, is not a Steam or GOG copy, when `root` exists or lies inside the
    /// base copy; `Io` when writing fails (the folder is removed again).
    pub fn create(root: &Path, base: &Path) -> Result<NvmodInstance, InstanceError> {
        if !base.is_dir() {
            return Err(InstanceError::Refused(format!(
                "{} is not a folder",
                base.display()
            )));
        }
        let storefront = detect_storefront(base);
        if let Some(reason) = storefront.refusal() {
            return Err(InstanceError::Refused(reason.to_owned()));
        }
        let base = resolve(base);
        let root_abs = resolve(root);
        if root_abs.starts_with(&base) {
            return Err(InstanceError::Refused(
                "the Instance would lie inside the base copy; choose another folder".to_owned(),
            ));
        }
        if root.exists() {
            return Err(InstanceError::Refused(format!(
                "{} already exists; nvmod does not overwrite it",
                root.display()
            )));
        }
        let config = Instance::new(base.clone(), storefront).of(game_of(&base));
        let io = |e: std::io::Error| InstanceError::Io(format!("{}: {e}", root.display()));
        let build = || -> Result<(), InstanceError> {
            std::fs::create_dir_all(root_abs.join("mods")).map_err(io)?;
            std::fs::create_dir_all(root_abs.join("profiles")).map_err(io)?;
            write_json(&OsFs, &root_abs.join(INSTANCE_FILE), &config)
        };
        if let Err(why) = build() {
            let _ = std::fs::remove_dir_all(&root_abs);
            return Err(why);
        }
        Ok(NvmodInstance {
            root: root_abs,
            config,
        })
    }

    /// What the mod manager knows of the game that the Instance is for.
    #[must_use]
    pub const fn game(&self) -> &'static GameValues {
        values(self.config.game)
    }

    /// The folder the installed nv-rs files (`capabilities.json`, `install.json`) are read from.
    #[must_use]
    pub fn nv_rs_dir(&self) -> PathBuf {
        self.root.join("nv-rs")
    }

    /// Where the installed nv-rs's `capabilities.json` is read from.
    #[must_use]
    pub fn nv_rs_capabilities(&self) -> PathBuf {
        self.nv_rs_dir().join("capabilities.json")
    }

    /// Change the target the Instance runs on and write `nvmod-instance.json` (to a temporary file, then a rename).
    ///
    /// # Errors
    /// `Io` when writing fails; the old file is then still in place.
    pub fn set_target(&mut self, target: Target) -> Result<(), InstanceError> {
        let mut config = self.config.clone();
        config.target = target;
        self.write_config(config)
    }

    /// Replace the executables registry and write `nvmod-instance.json` (temporary file, then a rename).
    ///
    /// # Errors
    /// `Io` when writing fails; the old file is then still in place.
    pub fn set_executables(&mut self, executables: Vec<Executable>) -> Result<(), InstanceError> {
        let mut config = self.config.clone();
        config.executables = executables;
        self.write_config(config)
    }

    /// Record `name` as the active Profile (or none) and write `nvmod-instance.json` (temporary file, then a rename).
    ///
    /// # Errors
    /// `Io` when writing fails; the old file is then still in place.
    pub fn set_selected_profile(&mut self, name: Option<&str>) -> Result<(), InstanceError> {
        let mut config = self.config.clone();
        config.selected_profile = name.map(str::to_owned);
        self.write_config(config)
    }

    /// The active Profile: the recorded one when its folder exists, else the only Profile there is, else `None`. Also
    /// `None` while the Profiles cannot be read; [`NvmodInstance::resolve_profile`] says why.
    #[must_use]
    pub fn active_profile(&self) -> Option<String> {
        let names = self.profile_names().ok()?;
        if let Some(chosen) = &self.config.selected_profile
            && names.iter().any(|n| n == chosen)
        {
            return Some(chosen.clone());
        }
        match names.as_slice() {
            [only] => Some(only.clone()),
            _ => None,
        }
    }

    fn write_config(&mut self, config: Instance) -> Result<(), InstanceError> {
        write_json(&OsFs, &self.root.join(INSTANCE_FILE), &config)?;
        self.config = config;
        Ok(())
    }

    /// Make an empty Profile `name`: the three list files of MO2's format (a comment header, CRLF). `plugins.txt`
    /// and `loadorder.txt` list the masters of the base copy that the game loads (its main file first, then the
    /// DLC and pack masters that `Data` holds, in the game's order; see [`crate::base_masters_present`]), all active, so
    /// that `install`, `sort`, LOD planning and the Doctor have a profile to work on.
    ///
    /// # Errors
    /// `Refused` for a name that is empty, `.`/`..` or holds a path separator, or a Profile that exists; `Io`
    /// when writing fails (the folder is removed again).
    pub fn create_profile(&self, name: &str) -> Result<(), InstanceError> {
        if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
            return Err(InstanceError::Refused(format!(
                "`{name}` is not a usable profile name"
            )));
        }
        let dir = self.profile_dir(name);
        if dir.exists() {
            return Err(InstanceError::Refused(format!(
                "the Instance already has a profile `{name}`"
            )));
        }
        let header = "# This file was automatically generated by Mod Organizer.\r\n";
        let mut masters = String::from(header);
        for master in crate::base_masters_present(self.config.game, &self.config.base) {
            masters.push_str(master);
            masters.push_str("\r\n");
        }
        let lists = [
            ("modlist.txt", header),
            ("plugins.txt", &masters),
            ("loadorder.txt", &masters),
        ];
        for (file, text) in lists {
            let written = Atomic::new().write(&OsFs, &dir.join(file), text.as_bytes());
            if let Err(why) = written {
                let _ = std::fs::remove_dir_all(&dir);
                return Err(InstanceError::Io(why.to_string()));
            }
        }
        Ok(())
    }

    /// The folder of the mod `name`.
    #[must_use]
    pub fn mod_dir(&self, name: &str) -> PathBuf {
        self.root.join("mods").join(name)
    }

    /// The folder of the profile `name`.
    #[must_use]
    pub fn profile_dir(&self, name: &str) -> PathBuf {
        self.root.join("profiles").join(name)
    }

    /// The folder that holds the Staging tree of the profile `name` (its `data` folder is the tree).
    #[must_use]
    pub fn staging_dir(&self, name: &str) -> PathBuf {
        self.root.join("staging").join(name)
    }

    /// The `data` folder of the Staging tree of the profile `name`: the files of the game and of its Mods as one
    /// folder, which a sort, a LOD run and every other reader of the plugins reads.
    ///
    /// # Errors
    /// [`NotStaged`] when the tree was never built, as for a new profile, or is gone.
    pub fn staged_data(&self, name: &str) -> Result<PathBuf, NotStaged> {
        let data = self.staging_dir(name).join("data");
        if data.is_dir() {
            Ok(data)
        } else {
            Err(NotStaged {
                profile: name.to_owned(),
            })
        }
    }

    /// The names of the profile folders, sorted. None when the Instance has no `profiles` folder.
    ///
    /// # Errors
    /// `Refused` when the folder, or something in it, cannot be read. An empty or shorter list would then say that a
    /// Profile is gone, and what belongs to it could be removed.
    pub fn profile_names(&self) -> Result<Vec<String>, InstanceError> {
        use std::io::ErrorKind::NotFound;
        let dir = self.root.join("profiles");
        let refused = |path: &Path, e: &std::io::Error| {
            InstanceError::Refused(format!(
                "{}: {e}; so it is not known which Profiles the Instance has. Make it readable and try again",
                path.display()
            ))
        };
        let entries = match std::fs::read_dir(&dir) {
            Err(e) if e.kind() == NotFound => return Ok(Vec::new()),
            entries => entries.map_err(|e| refused(&dir, &e))?,
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| refused(&dir, &e))?;
            match std::fs::metadata(entry.path()) {
                Ok(meta) if meta.is_dir() => {
                    names.push(entry.file_name().to_string_lossy().into_owned());
                }
                // A file beside the Profiles.
                Ok(_) => {}
                Err(e) if e.kind() == NotFound && entry.path().is_symlink() => {
                    let why = "a link to something that is not there, maybe on a drive that is not connected";
                    return Err(refused(&entry.path(), &std::io::Error::other(why)));
                }
                // Removed since the folder was listed.
                Err(e) if e.kind() == NotFound => {}
                Err(e) => return Err(refused(&entry.path(), &e)),
            }
        }
        names.sort();
        Ok(names)
    }

    /// The profile a command works on: `wanted` when given and present, else the active Profile (the one
    /// `raul profile select` recorded, or the only profile there is).
    ///
    /// # Errors
    /// `Refused` when `wanted` names no profile, when there is none, when there are several and none is named, or when the
    /// Profiles cannot be read.
    pub fn resolve_profile(&self, wanted: Option<&str>) -> Result<String, InstanceError> {
        let names = self.profile_names()?;
        match (wanted, names.as_slice()) {
            (Some(name), _) if names.iter().any(|n| n == name) => Ok(name.to_owned()),
            (Some(name), _) => Err(InstanceError::Refused(format!(
                "the Instance has no profile `{name}`"
            ))),
            (None, _) if self.active_profile().is_some() => {
                Ok(self.active_profile().unwrap_or_default())
            }
            (None, []) => Err(InstanceError::Refused(
                "the Instance has no profile yet".to_owned(),
            )),
            (None, _) => Err(InstanceError::Refused(format!(
                "the Instance has several profiles ({}); name one with --profile",
                names.join(", ")
            ))),
        }
    }

    /// Whether `root` holds an Instance file.
    #[must_use]
    pub fn is_instance(root: &Path) -> bool {
        root.join(INSTANCE_FILE).is_file()
    }

    /// Open the Instance at `root`, migrating an older file forward on disk: the old file is backed up under
    /// `.nvmod/journal/` first, so `raul instance undo` restores it byte for byte.
    ///
    /// # Errors
    /// `Invalid` when the Instance file is missing, unreadable or malformed; `Refused` when its schema is newer
    /// than this nvmod reads; `Io` when the migration could not be written (the old file is left as it was).
    pub fn open(root: &Path) -> Result<NvmodInstance, InstanceError> {
        let (instance, loaded) = Self::read(root)?;
        if let Some(from) = loaded.migrated_from {
            instance.write_migration(from)?;
        }
        Ok(instance)
    }

    /// Open the Instance at `root` without writing anything: an older file is migrated in memory only.
    ///
    /// # Errors
    /// `Invalid` when the Instance file is missing, unreadable or malformed; `Refused` when its schema is newer
    /// than this nvmod reads.
    pub fn open_read_only(root: &Path) -> Result<NvmodInstance, InstanceError> {
        Self::read(root).map(|(instance, _)| instance)
    }

    fn read(root: &Path) -> Result<(NvmodInstance, LoadedInstance), InstanceError> {
        let file = root.join(INSTANCE_FILE);
        let text = std::fs::read_to_string(&file)
            .map_err(|e| InstanceError::Invalid(format!("{}: {e}", file.display())))?;
        let loaded = load_instance(&text).map_err(|e| match e {
            LoadError::Newer { .. } => InstanceError::Refused(format!("{}: {e}", file.display())),
            LoadError::Malformed(_) => InstanceError::Invalid(format!("{}: {e}", file.display())),
        })?;
        let instance = NvmodInstance {
            root: root.to_path_buf(),
            config: loaded.instance.clone(),
        };
        Ok((instance, loaded))
    }

    /// Back up the Instance file as it is, journal the migration, then replace the file with the current schema.
    fn write_migration(&self, from: u32) -> Result<(), InstanceError> {
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let id = format!("{millis:016}-{}", std::process::id());
        migrate(&OsFs, &self.root, &self.config, from, &id).inspect_err(|_| {
            let _ = std::fs::remove_dir_all(journal_dir(&self.root, &id));
        })
    }
}

/// Writes `value` to `file`, on the disk when this returns: a power cut leaves the old file or the new one.
fn write_json(
    fs: &dyn FileSystem,
    file: &Path,
    value: &impl serde::Serialize,
) -> Result<(), InstanceError> {
    let text =
        serde_json::to_string_pretty(value).map_err(|e| InstanceError::Io(e.to_string()))? + "\n";
    Atomic::new()
        .sync_dir()
        .write(fs, file, text.as_bytes())
        .map(|_| ())
        .map_err(|e| InstanceError::Io(e.to_string()))
}

fn journal_dir(root: &Path, id: &str) -> PathBuf {
    root.join(".nvmod").join("journal").join(id)
}

/// Keeps the Instance file below `root` as the journal entry `id`, then writes `config` in its place. The copy and the
/// entry are on the disk before the file changes.
fn migrate(
    fs: &dyn FileSystem,
    root: &Path,
    config: &Instance,
    from: u32,
    id: &str,
) -> Result<(), InstanceError> {
    let file = root.join(INSTANCE_FILE);
    let entry = journal_dir(root, id);
    let backup = entry.join("backup");
    fs.create_dir_all(&backup)
        .and_then(|()| fs.copy_new(&file, &backup.join(INSTANCE_FILE), true))
        .and_then(|()| fs.sync_dir(&backup))
        .map_err(|e| InstanceError::Io(format!("{}: {e}", file.display())))?;
    let journal = serde_json::json!({
        "schema": 1,
        "id": id,
        "mod": "",
        "profile": "",
        "status": "complete",
        "kind": KIND_MIGRATE,
        "existed": [],
        "staging_existed": false,
        "from_schema": from,
    });
    write_json(fs, &entry.join("journal.json"), &journal)?;
    write_json(fs, &file, config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use nvmod_core::Game;
    use nvmod_testkit::BaseBuilder;
    use nvmod_testkit::{covers, ids};

    #[test]
    fn create_then_open_round_trips() {
        covers(&[ids::instance::model::CURRENT_SCHEMA]);
        let base = TempDir::new("inst-base");
        BaseBuilder::gog().write(base.path());
        let scratch = TempDir::new("inst");
        let made = NvmodInstance::create(&scratch.path().join("i"), base.path()).unwrap();
        assert!(NvmodInstance::is_instance(&made.root));
        let opened = NvmodInstance::open(&made.root).unwrap();
        assert_eq!(opened.config, made.config);
        assert_eq!(opened.config.storefront, nvmod_core::Storefront::Gog);
    }

    #[test]
    fn an_instance_is_for_the_game_whose_program_is_in_the_copy() {
        for game in [Game::NewVegas, Game::Fallout3] {
            let (base, scratch) = (TempDir::new("inst-game"), TempDir::new("inst"));
            BaseBuilder::steam().of(game).write(base.path());
            let made = NvmodInstance::create(&scratch.path().join("i"), base.path()).unwrap();
            assert_eq!(made.config.game, game);
            made.create_profile("A").unwrap();
            let lists = std::fs::read_to_string(made.profile_dir("A").join("plugins.txt"));
            let main_file = made.game().main_file;
            assert!(lists.unwrap().ends_with(&format!(".\r\n{main_file}\r\n")));
            // Every other write keeps the game, also when the copy is gone.
            drop(base);
            let mut opened = NvmodInstance::open(&made.root).unwrap();
            opened.set_selected_profile(Some("A")).unwrap();
            let again = NvmodInstance::open(&made.root).unwrap();
            assert_eq!(again.config.game, game);
            let file = std::fs::read_to_string(made.root.join(INSTANCE_FILE)).unwrap();
            assert_eq!(file.contains("game\":"), game == Game::Fallout3, "{file}");
        }
    }

    #[test]
    fn open_rejects_a_missing_garbled_or_future_file() {
        let dir = TempDir::new("inst-bad");
        assert!(matches!(
            NvmodInstance::open(dir.path()),
            Err(InstanceError::Invalid(_))
        ));
        std::fs::write(dir.path().join(INSTANCE_FILE), "{").unwrap();
        assert!(NvmodInstance::open(dir.path()).is_err());
        std::fs::write(
            dir.path().join(INSTANCE_FILE),
            r#"{"schema_version":9,"base":"/x","storefront":"steam"}"#,
        )
        .unwrap();
        let why = NvmodInstance::open(dir.path()).unwrap_err();
        assert!(matches!(why, InstanceError::Refused(_)), "{why}");
        assert!(why.to_string().contains("schema 9"), "{why}");
    }

    #[test]
    fn the_profile_is_the_named_one_or_the_only_one() {
        let base = TempDir::new("inst-prof-base");
        BaseBuilder::steam().write(base.path());
        let scratch = TempDir::new("inst-prof");
        let i = NvmodInstance::create(&scratch.path().join("i"), base.path()).unwrap();
        assert!(i.resolve_profile(None).is_err());
        std::fs::create_dir(i.profile_dir("A")).unwrap();
        assert_eq!(i.resolve_profile(None).unwrap(), "A");
        assert_eq!(i.resolve_profile(Some("A")).unwrap(), "A");
        assert!(i.resolve_profile(Some("B")).is_err());
        std::fs::create_dir(i.profile_dir("B")).unwrap();
        let why = i.resolve_profile(None).unwrap_err().to_string();
        assert!(why.contains("A, B"), "{why}");
        assert_eq!(i.profile_names().unwrap(), ["A", "B"]);
        assert!(i.mod_dir("M").ends_with("mods/M") && i.staging_dir("A").ends_with("staging/A"));
    }

    #[test]
    fn profiles_that_cannot_be_read_are_not_taken_for_profiles_that_are_gone() {
        let base = TempDir::new("inst-unread-base");
        BaseBuilder::steam().write(base.path());
        let scratch = TempDir::new("inst-unread");
        let i = NvmodInstance::create(&scratch.path().join("i"), base.path()).unwrap();
        i.create_profile("A").unwrap();
        let dir = i.root.join("profiles");
        // A file beside the Profiles is none.
        std::fs::write(dir.join("notes.txt"), "mine").unwrap();
        assert_eq!(i.profile_names().unwrap(), ["A"]);
        let refused = |path: PathBuf| {
            for why in [
                i.profile_names().unwrap_err(),
                i.resolve_profile(None).unwrap_err(),
                i.resolve_profile(Some("A")).unwrap_err(),
            ] {
                assert!(matches!(why, InstanceError::Refused(_)), "{why:?}");
                assert!(
                    why.to_string().starts_with(&path.display().to_string()),
                    "{why}"
                );
            }
        };
        #[cfg(unix)]
        {
            // One Profile that cannot be read is not left out of the list: a link to itself, and one to a drive that is not
            // connected.
            for target in ["Link", "nowhere"] {
                std::os::unix::fs::symlink(target, dir.join("Link")).unwrap();
                refused(dir.join("Link"));
                std::fs::remove_file(dir.join("Link")).unwrap();
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(i.profile_names().unwrap(), Vec::<String>::new());
        std::fs::write(&dir, "in the way").unwrap();
        refused(dir);
    }

    #[test]
    fn a_profile_is_made_with_the_three_lists_and_not_overwritten() {
        let base = TempDir::new("inst-newprof-base");
        BaseBuilder::steam().write(base.path());
        let scratch = TempDir::new("inst-newprof");
        let i = NvmodInstance::create(&scratch.path().join("i"), base.path()).unwrap();
        i.create_profile("Default").unwrap();
        assert_eq!(i.resolve_profile(None).unwrap(), "Default");
        let plugins =
            std::fs::read_to_string(i.profile_dir("Default").join("plugins.txt")).unwrap();
        assert!(plugins.ends_with("FalloutNV.esm\r\n"), "{plugins:?}");
        assert!(i.profile_dir("Default").join("modlist.txt").is_file());
        assert!(i.create_profile("Default").is_err());
        for bad in ["", "..", "a/b", "a\\b"] {
            assert!(
                matches!(i.create_profile(bad), Err(InstanceError::Refused(_))),
                "{bad}"
            );
        }
    }

    #[test]
    fn a_profile_lists_the_base_masters_that_data_holds() {
        let base = TempDir::new("inst-newprof-dlc");
        BaseBuilder::steam().write(base.path());
        for name in ["TribalPack.esm", "deadmoney.esm", "HonestHearts.esm"] {
            nvdata_testkit::write_file(base.path(), &format!("Data/{name}"), b"x");
        }
        let scratch = TempDir::new("inst-newprof-dlc-i");
        let i = NvmodInstance::create(&scratch.path().join("i"), base.path()).unwrap();
        i.create_profile("Default").unwrap();
        let want = "# This file was automatically generated by Mod Organizer.\r\nFalloutNV.esm\r\nDeadMoney.esm\r\nHonestHearts.esm\r\nTribalPack.esm\r\n";
        for file in ["plugins.txt", "loadorder.txt"] {
            let text = std::fs::read_to_string(i.profile_dir("Default").join(file)).unwrap();
            assert_eq!(text, want, "{file}");
        }
    }

    #[test]
    fn create_refuses_a_base_that_is_not_a_folder() {
        let dir = TempDir::new("inst-nofolder");
        let why =
            NvmodInstance::create(&dir.path().join("i"), &dir.path().join("none")).unwrap_err();
        assert!(matches!(why, InstanceError::Refused(_)));
    }

    #[test]
    fn a_failed_write_removes_what_was_started() {
        let base = TempDir::new("inst-base2");
        BaseBuilder::steam().write(base.path());
        let scratch = TempDir::new("inst2");
        // A file where the Instance folder's parent should be: creating folders fails.
        std::fs::write(scratch.path().join("blocker"), b"x").unwrap();
        let root = scratch.path().join("blocker").join("i");
        let why = NvmodInstance::create(&root, base.path()).unwrap_err();
        assert!(matches!(why, InstanceError::Io(_)), "{why}");
    }

    #[test]
    fn a_schema_1_file_opens_read_only_and_migrates_on_open_with_a_backup() {
        covers(&[ids::instance::model::SCHEMA_MIGRATION]);
        let dir = TempDir::new("inst-v1");
        let old = r#"{"schema":1,"base":"/x","storefront":"gog"}"#;
        std::fs::write(dir.path().join(INSTANCE_FILE), old).unwrap();
        let ro = NvmodInstance::open_read_only(dir.path()).unwrap();
        assert_eq!(ro.config.schema_version, 2);
        assert_eq!(
            std::fs::read_to_string(dir.path().join(INSTANCE_FILE)).unwrap(),
            old
        );
        assert!(!dir.path().join(".nvmod").exists());
        let rw = NvmodInstance::open(dir.path()).unwrap();
        assert_eq!(rw.config, ro.config);
        let text = std::fs::read_to_string(dir.path().join(INSTANCE_FILE)).unwrap();
        assert!(text.contains("\"schema_version\": 2"), "{text}");
        let journal = std::fs::read_dir(dir.path().join(".nvmod/journal"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            std::fs::read_to_string(journal.join("backup").join(INSTANCE_FILE)).unwrap(),
            old
        );
        // Opened again at the current schema: no second migration.
        NvmodInstance::open(dir.path()).unwrap();
        assert_eq!(
            std::fs::read_dir(dir.path().join(".nvmod/journal"))
                .unwrap()
                .count(),
            1
        );
    }

    #[test]
    fn a_power_cut_after_a_migration_costs_neither_the_old_file_nor_the_new_one() {
        use nvbase_files::{MemFs, Op};
        let root = Path::new("/i");
        let fs = MemFs::new().file_bytes(root.join(INSTANCE_FILE), "old");
        let config = Instance::new("/x".into(), nvmod_core::Storefront::Gog);
        migrate(&fs, root, &config, 1, "1-2").unwrap();
        let after = fs.power_cut();
        let entry = journal_dir(root, "1-2");
        let kept = after.content(entry.join("backup").join(INSTANCE_FILE));
        assert_eq!(kept.unwrap(), b"old");
        for file in [entry.join("journal.json"), root.join(INSTANCE_FILE)] {
            let text = after.content(&file).unwrap();
            assert!(serde_json::from_slice::<serde_json::Value>(&text).is_ok());
        }
        // Every folder is flushed, and the one of the Instance last.
        let flushed = fs.log().into_iter().filter(|(op, _)| *op == Op::SyncDir);
        let flushed: Vec<_> = flushed.map(|(_, dir)| dir).collect();
        assert_eq!(flushed, [entry.join("backup"), entry, root.into()]);
    }

    #[test]
    fn two_writes_of_the_instance_file_do_not_share_a_temporary_file() {
        let base = TempDir::new("inst-tmp-base");
        BaseBuilder::steam().write(base.path());
        let scratch = TempDir::new("inst-tmp");
        let mut i = NvmodInstance::create(&scratch.path().join("i"), base.path()).unwrap();
        // The name that every write used before, held by another program that writes.
        let other = i.root.join(format!("{INSTANCE_FILE}.tmp"));
        std::fs::write(&other, "half").unwrap();
        i.set_selected_profile(Some("A")).unwrap();
        assert_eq!(std::fs::read(&other).unwrap(), b"half");
        let opened = NvmodInstance::open(&i.root).unwrap();
        assert_eq!(opened.config.selected_profile.as_deref(), Some("A"));
    }

    #[test]
    fn a_failed_migration_leaves_the_old_file_and_no_journal() {
        let dir = TempDir::new("inst-v1-fail");
        let old = r#"{"schema":1,"base":"/x","storefront":"gog"}"#;
        std::fs::write(dir.path().join(INSTANCE_FILE), old).unwrap();
        // A file where the journal folder must go makes the backup fail.
        std::fs::write(dir.path().join(".nvmod"), b"x").unwrap();
        let why = NvmodInstance::open(dir.path()).unwrap_err();
        assert!(matches!(why, InstanceError::Io(_)), "{why}");
        assert_eq!(
            std::fs::read_to_string(dir.path().join(INSTANCE_FILE)).unwrap(),
            old
        );
    }
}
