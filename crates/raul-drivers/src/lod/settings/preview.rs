// SPDX-License-Identifier: GPL-3.0-only

//! What a change of the LOD settings would do, without doing it. It goes through the same checks as the change.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use toml::Table;

use super::{
    ProfileSettings, Refusal, leaves, parse_value, read_previous, read_table, remove,
    restored_keys, to_json, with, without,
};

/// A change to the settings of a Profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// [`super::set`] with the words of a command line, as [`parse_value`] reads them.
    Set {
        /// The option.
        key: String,
        /// Its value.
        words: Vec<String>,
    },
    /// [`super::unset`].
    Unset {
        /// The option.
        key: String,
    },
    /// [`super::reset`].
    Reset,
    /// [`super::undo`].
    Undo,
}

/// A key of the settings file whose value changes. Without a value the file does not set it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Difference {
    /// The key.
    pub key: String,
    /// What the file says now.
    pub before: Option<Value>,
    /// What it would say.
    pub after: Option<Value>,
}

/// What [`preview`] says.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preview {
    /// The keys that change, by name. None when the change does nothing.
    pub differences: Vec<Difference>,
    /// The restore point of the last Restore defaults goes, because the settings change after it.
    pub drops_restore_point: bool,
}

/// What `edit` would do to the settings of `at`. Nothing is written.
///
/// # Errors
///
/// What the change itself would refuse.
pub fn preview(at: &ProfileSettings, edit: &Edit) -> Result<Preview, Refusal> {
    let (before, after) = match edit {
        Edit::Set { key, words } => {
            let value = parse_value(key, words)?;
            let (before, _) = read_table(&at.file)?;
            let after = with(&before, key, &value)?;
            (before, after)
        }
        Edit::Unset { key } => {
            let (before, _) = read_table(&at.file)?;
            let after = without(&before, key)?.unwrap_or_else(|| before.clone());
            (before, after)
        }
        Edit::Reset => {
            let (before, _) = read_table(&at.file)?;
            let mut after = before.clone();
            for key in restored_keys(&before)? {
                remove(&mut after, &key);
            }
            (before, after)
        }
        Edit::Undo => {
            let after = read_previous(at)?;
            // Undo replaces the file, also one that cannot be read.
            let (before, _) = read_table(&at.file).unwrap_or_default();
            let after = String::from_utf8_lossy(&after).parse().unwrap_or_default();
            (before, after)
        }
    };
    let differences = differences(&before, &after);
    Ok(Preview {
        drops_restore_point: matches!(edit, Edit::Set { .. } | Edit::Unset { .. })
            && !differences.is_empty()
            && at.restore_point().is_some(),
        differences,
    })
}

fn differences(before: &Table, after: &Table) -> Vec<Difference> {
    let flat = |table: &Table| {
        let mut all = Vec::new();
        leaves(table, "", &mut all);
        all.into_iter()
            .map(|(key, value)| (key, to_json(&value)))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let (before, after) = (flat(before), flat(after));
    let keys: std::collections::BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    keys.into_iter()
        .filter(|key| before.get(*key) != after.get(*key))
        .map(|key| Difference {
            key: key.clone(),
            before: before.get(key).cloned(),
            after: after.get(key).cloned(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;
    use serde_json::json;

    use super::super::{RefusalCode, reset, set, undo, unset};
    use super::*;

    fn at(dir: &TempDir, text: &str) -> ProfileSettings {
        let file = dir.path().join("raul-lod.toml");
        std::fs::write(&file, text).unwrap();
        ProfileSettings {
            profile: "Default".to_owned(),
            file,
        }
    }

    fn change(key: &str, before: Option<Value>, after: Option<Value>) -> Difference {
        Difference {
            key: key.to_owned(),
            before,
            after,
        }
    }

    fn setting(key: &str, word: &str) -> Edit {
        Edit::Set {
            key: key.to_owned(),
            words: vec![word.to_owned()],
        }
    }

    #[test]
    fn a_preview_says_what_the_change_then_does_and_writes_nothing() {
        let dir = TempDir::new("raul-lod-preview");
        let at = at(&dir, "threads = 2\nallow_in_repo = true\n");
        let text = |at: &ProfileSettings| std::fs::read_to_string(&at.file).unwrap_or_default();
        let before = text(&at);

        let shown = preview(&at, &setting("output.trees", "false")).unwrap();
        assert_eq!(
            shown.differences,
            [change("output.trees", None, Some(json!(false)))]
        );
        assert_eq!(text(&at), before);
        set(&at, "output.trees", &json!(false)).unwrap();
        let again = preview(&at, &setting("output.trees", "false")).unwrap();
        assert_eq!(again.differences, []);

        let shown = preview(&at, &Edit::Reset).unwrap();
        assert_eq!(
            shown.differences,
            [
                change("output.trees", Some(json!(false)), None),
                change("threads", Some(json!(2)), None),
            ],
            "allow_in_repo stays"
        );
        assert_eq!(reset(&at, false).unwrap().keys.len(), 2);

        let shown = preview(&at, &Edit::Undo).unwrap();
        assert_eq!(shown.differences.len(), 2);
        assert!(!shown.drops_restore_point);
        assert_eq!(undo(&at).unwrap().keys.len(), 2);

        let key = "threads".to_owned();
        let shown = preview(&at, &Edit::Unset { key }).unwrap();
        assert_eq!(shown.differences, [change("threads", Some(json!(2)), None)]);
        assert!(unset(&at, "threads").unwrap().changed);
    }

    #[test]
    fn a_preview_says_when_the_restore_point_goes() {
        let dir = TempDir::new("raul-lod-preview-point");
        let at = at(&dir, "threads = 2\n");
        reset(&at, false).unwrap();
        let shown = preview(&at, &setting("threads", "4")).unwrap();
        assert!(shown.drops_restore_point);
        set(&at, "threads", &json!(4)).unwrap();
        assert!(!at.previous().exists());
    }

    #[test]
    fn a_preview_refuses_what_the_change_refuses() {
        let dir = TempDir::new("raul-lod-preview-refused");
        let at = at(&dir, "threads = 2\n");
        let code = |edit: &Edit| preview(&at, edit).unwrap_err().code;
        assert_eq!(code(&setting("made.up", "1")), RefusalCode::UnknownKey);
        assert_eq!(code(&setting("threads", "many")), RefusalCode::WrongType);
        assert_eq!(
            code(&setting("trees.density", "2")),
            RefusalCode::OutOfRange
        );
        assert_eq!(code(&Edit::Undo), RefusalCode::NothingToUndo);
        let key = "made.up".to_owned();
        assert_eq!(code(&Edit::Unset { key }), RefusalCode::UnknownKey);
    }
}
