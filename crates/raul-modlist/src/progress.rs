// SPDX-License-Identifier: GPL-3.0-only
//! How far the install of a list is: which Mods the list put into a Profile, and what an install that was stopped had
//! still to do. The Profile itself says which Mods are in; this says the rest, so that the same command goes on.
//!
//! It is the file `.raul/modlist-state.json` of the Instance, with one entry for each list and Profile. An older program
//! writes it too, so what is not known here is kept.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::library::write_text;

const SCHEMA: &str = "raul-modlist-state/1";

/// Where the file is in the Instance `root`.
#[must_use]
pub fn path(root: &Path) -> PathBuf {
    root.join(".raul").join("modlist-state.json")
}

/// A Mod that an install puts into the Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doing {
    /// The Mod's id in the list.
    pub id: String,
    /// The name of its folder.
    pub name: String,
    /// The archive that it comes from.
    pub archive: String,
    /// Whether the list has it switched on.
    pub enabled: bool,
    /// Whether its installer got the answers of the list (`recommended`) or others (`custom`). None when the list has
    /// none for it.
    #[serde(default)]
    pub choices: Option<String>,
    /// Whether the Profile listed the Mod before. It then keeps its place there and stays switched on or off.
    #[serde(default)]
    pub keeps: bool,
}

/// What an install that did not reach its end had still to do.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unfinished {
    /// The Mod that it was at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doing: Option<Doing>,
    /// The names of the Mods that it put in, and that are not in the groups of the list yet.
    #[serde(default)]
    pub fresh: Vec<String>,
    /// Whether the groups and the sort have to come: something went in since they were done.
    #[serde(default)]
    pub due: bool,
}

/// The entry of one list and Profile. Each change is on the disk when the function returns.
#[derive(Debug, Clone)]
pub struct Progress {
    path: PathBuf,
    whole: Map<String, Value>,
    key: String,
    entry: Map<String, Value>,
    unfinished: Option<Unfinished>,
}

fn object(value: Option<Value>, what: &str) -> Result<Map<String, Value>, String> {
    match value {
        None | Some(Value::Null) => Ok(Map::new()),
        Some(Value::Object(fields)) => Ok(fields),
        Some(_) => Err(format!("{what} is not an object")),
    }
}

impl Progress {
    /// Reads the entry of the list `list` in `profile`. It is empty when nothing was ever installed from the list.
    ///
    /// # Errors
    /// The file is there and cannot be read, or another version wrote it. An unfinished install would then be passed
    /// over in silence, so the caller does not go on.
    pub fn load(root: &Path, list: &str, profile: &str) -> Result<Self, String> {
        let path = path(root);
        let named = |why: String| {
            format!(
                "{}: {why}. It says how far the install of a list is; move it away to begin without it",
                path.display()
            )
        };
        let whole = match std::fs::read_to_string(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Value::Null,
            text => text
                .map_err(|error| error.to_string())
                .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
                .map_err(named)?,
        };
        let whole = object(Some(whole), "the file").map_err(named)?;
        if let Some(other) = whole.get("schema").filter(|schema| *schema != SCHEMA) {
            return Err(named(format!("it has the schema {other}, not `{SCHEMA}`")));
        }
        let key = format!("{list}@{profile}");
        let lists = object(whole.get("lists").cloned(), "`lists`").map_err(named)?;
        let mut entry =
            object(lists.get(&key).cloned(), &format!("the entry `{key}`")).map_err(named)?;
        let unfinished = entry
            .remove("unfinished")
            .map(serde_json::from_value)
            .transpose()
            .map_err(|error| named(format!("`unfinished` of `{key}`: {error}")))?;
        entry.insert("list".to_owned(), list.into());
        entry.insert("profile".to_owned(), profile.into());
        Ok(Self {
            path,
            whole,
            key,
            entry,
            unfinished,
        })
    }

    /// What the last install had still to do. None when it reached its end.
    #[must_use]
    pub fn unfinished(&self) -> Option<&Unfinished> {
        self.unfinished.as_ref()
    }

    /// Says that `doing` is being put in now.
    ///
    /// # Errors
    /// The file cannot be written.
    pub fn begin(&mut self, doing: Doing) -> Result<(), String> {
        self.unfinished.get_or_insert_default().doing = Some(doing);
        self.save()
    }

    /// Says that the Mod of [`Self::begin`] is in, whole and switched on or off as it has to be.
    ///
    /// # Errors
    /// The file cannot be written.
    pub fn is_in(&mut self) -> Result<(), String> {
        let unfinished = self.unfinished.get_or_insert_default();
        if let Some(doing) = unfinished.doing.take() {
            unfinished.due = true;
            if !doing.keeps && !unfinished.fresh.contains(&doing.name) {
                unfinished.fresh.push(doing.name.clone());
            }
            let record = json!({
                "name": doing.name, "archive": doing.archive, "enabled": doing.enabled, "choices": doing.choices
            });
            let installed = self.entry.entry("installed").or_insert_with(|| json!({}));
            if let Some(installed) = installed.as_object_mut() {
                installed.insert(doing.id, record);
            }
        }
        self.save()
    }

    /// Says that the Mod of [`Self::begin`] did not go in and that nothing of it is there.
    ///
    /// # Errors
    /// The file cannot be written.
    pub fn is_out(&mut self) -> Result<(), String> {
        if let Some(unfinished) = &mut self.unfinished {
            unfinished.doing = None;
            if !unfinished.due {
                self.unfinished = None;
            }
        }
        self.save()
    }

    /// Says that the groups and the sort have to come, for another reason than a Mod that went in.
    ///
    /// # Errors
    /// The file cannot be written.
    pub fn is_due(&mut self) -> Result<(), String> {
        self.unfinished.get_or_insert_default().due = true;
        self.save()
    }

    /// Says that the install reached its end.
    ///
    /// # Errors
    /// The file cannot be written.
    pub fn finish(&mut self) -> Result<(), String> {
        self.unfinished = None;
        self.save()
    }

    fn save(&mut self) -> Result<(), String> {
        let mut entry = self.entry.clone();
        if let Some(unfinished) = &self.unfinished {
            let unfinished = serde_json::to_value(unfinished).map_err(|error| error.to_string())?;
            entry.insert("unfinished".to_owned(), unfinished);
        }
        self.whole.insert("schema".to_owned(), SCHEMA.into());
        let lists = self.whole.entry("lists").or_insert_with(|| json!({}));
        if !lists.is_object() {
            *lists = json!({});
        }
        lists[&self.key] = Value::Object(entry);
        let text = serde_json::to_string_pretty(&self.whole).map_err(|error| error.to_string())?;
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)
                .map_err(|error| format!("{}: {error}", folder.display()))?;
        }
        write_text(&self.path, &format!("{text}\n")).map_err(|error| error.to_string())
    }
}

/// An archive, as it was when its installer was asked. A plan and the install after it ask the same archive, and it is read
/// again only when it is another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    file: PathBuf,
    size: u64,
    at: Option<SystemTime>,
}

impl Seen {
    /// The archive `file` as it is now. None when it cannot be looked at.
    #[must_use]
    pub fn of(file: &Path) -> Option<Self> {
        let about = std::fs::metadata(file).ok()?;
        Some(Self {
            file: file.to_owned(),
            size: about.len(),
            at: about.modified().ok(),
        })
    }

    /// Whether it was the archive `file`, however that is now.
    #[must_use]
    pub fn is_of(&self, file: &Path) -> bool {
        self.file == file
    }
}

/// The plugins of a Profile and their order at one moment. Another plugin that is active can change what an installer asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plugins(Vec<Option<Vec<u8>>>);

impl Plugins {
    /// Those of `profile` in the Instance `root` now.
    #[must_use]
    pub fn of(root: &Path, profile: &str) -> Self {
        let folder = root.join("profiles").join(profile);
        let lists = ["plugins.txt", "loadorder.txt"].iter();
        Self(
            lists
                .map(|list| std::fs::read(folder.join(list)).ok())
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roads(keeps: bool) -> Doing {
        Doing {
            id: "roads".to_owned(),
            name: "Roads".to_owned(),
            archive: "Roads.zip".to_owned(),
            enabled: false,
            choices: None,
            keeps,
        }
    }

    fn load(root: &Path) -> Progress {
        Progress::load(root, "tiny", "Default").unwrap()
    }

    #[test]
    fn a_stop_at_any_point_leaves_what_is_still_to_do() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        assert_eq!(load(root).unfinished(), None);
        assert!(!path(root).exists(), "to look writes nothing");
        load(root).begin(roads(false)).unwrap();
        let found = load(root).unfinished().cloned().unwrap();
        assert_eq!((found.doing, found.due), (Some(roads(false)), false));

        load(root).is_in().unwrap();
        let found = load(root).unfinished().cloned().unwrap();
        assert_eq!((found.doing, found.due), (None, true));
        assert_eq!(found.fresh, ["Roads"]);

        load(root).finish().unwrap();
        assert_eq!(load(root).unfinished(), None);
        let text = std::fs::read_to_string(path(root)).unwrap();
        let whole: Value = serde_json::from_str(&text).unwrap();
        let installed = &whole["lists"]["tiny@Default"]["installed"]["roads"];
        assert_eq!(installed["archive"], "Roads.zip");
        assert_eq!(installed["enabled"], false);
    }

    #[test]
    fn a_mod_that_did_not_go_in_makes_nothing_due_and_forgets_nothing_that_is() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        load(root).begin(roads(false)).unwrap();
        load(root).is_out().unwrap();
        assert_eq!(load(root).unfinished(), None);
        // One that the Profile listed before is not put into a group, and the sort is due all the same.
        load(root).begin(roads(true)).unwrap();
        load(root).is_in().unwrap();
        load(root).begin(roads(false)).unwrap();
        load(root).is_out().unwrap();
        let found = load(root).unfinished().cloned().unwrap();
        assert_eq!((found.fresh.len(), found.due), (0, true));
        load(root).finish().unwrap();
        load(root).is_due().unwrap();
        assert!(load(root).unfinished().unwrap().due);
    }

    #[test]
    fn what_another_program_wrote_stays() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join(".raul")).unwrap();
        let old = json!({"schema": SCHEMA, "more": 1, "lists": {
            "other@Default": {"installed": {"fog": {}}},
            "tiny@Default": {"installed": {"signs": {"name": "Signs"}}, "extra": true}}});
        std::fs::write(path(root), old.to_string()).unwrap();
        load(root).begin(roads(false)).unwrap();
        load(root).is_in().unwrap();
        load(root).finish().unwrap();
        let text = std::fs::read_to_string(path(root)).unwrap();
        let mut now: Value = serde_json::from_str(&text).unwrap();
        let mine = now["lists"]["tiny@Default"].as_object_mut().unwrap();
        for field in ["list", "profile"] {
            mine.remove(field).unwrap();
        }
        mine["installed"]
            .as_object_mut()
            .unwrap()
            .remove("roads")
            .unwrap();
        assert_eq!(now, old);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_named_and_not_written_over() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join(".raul")).unwrap();
        let unfinished = json!({"lists": {"tiny@Default": {"unfinished": 7}}}).to_string();
        for text in [
            "{",
            "[]",
            r#"{"schema": "raul-modlist-state/9"}"#,
            &unfinished,
        ] {
            std::fs::write(path(root), text).unwrap();
            let why = Progress::load(root, "tiny", "Default").unwrap_err();
            assert!(
                why.contains("modlist-state.json") && why.contains("move it away"),
                "{why}"
            );
            assert_eq!(std::fs::read_to_string(path(root)).unwrap(), text);
        }
    }

    #[test]
    fn another_archive_and_other_plugins_are_seen() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("Roads.zip");
        assert_eq!(Seen::of(&file), None);
        std::fs::write(&file, "one").unwrap();
        let one = Seen::of(&file).unwrap();
        assert_eq!(Seen::of(&file), Some(one.clone()));
        std::fs::write(&file, "another").unwrap();
        assert_ne!(Seen::of(&file), Some(one.clone()));
        assert!(one.is_of(&file) && !one.is_of(folder.path()));

        let before = Plugins::of(folder.path(), "Default");
        assert_eq!(Plugins::of(folder.path(), "Default"), before);
        let profile = folder.path().join("profiles").join("Default");
        std::fs::create_dir_all(&profile).unwrap();
        std::fs::write(profile.join("plugins.txt"), "Roads.esp").unwrap();
        assert_ne!(Plugins::of(folder.path(), "Default"), before);
    }
}
