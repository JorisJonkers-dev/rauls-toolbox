// SPDX-License-Identifier: GPL-3.0-only

//! What a setup has made in an Instance, so that `--restart` removes that and never something of the player.
//!
//! The record is `<instance>/.raul/setup-made.json`: a digest for each part of the Instance, which is a Mod folder, a
//! file of a Profile, a Staging tree and so on, over the names, the sizes and the times of its files. It is written
//! after each step and when a run ends. A part that is another one, or a new one, is something that came after the run:
//! the player's, or what a step left that was cut off by a crash. Nobody can tell these two apart, so both count.
//!
//! When a run goes on, what is another one by then stays marked, also when the run then works on that part.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use nvbase_digest::Sha256;
use serde::{Deserialize, Serialize};

use crate::journal::FOLDER;

/// The file name of the record, inside [`FOLDER`].
const FILE_NAME: &str = "setup-made.json";

/// The version of the record that this build writes and reads.
const SCHEMA_VERSION: u32 = 1;

/// What is in the Instance and says nothing: the lock, the records of the setup, what a stopped install of TTW goes on
/// with, and what is worked out again when it is not there. The last one is a start of a name, the others are names.
const NOT_COUNTED: [&str; 5] = [
    ".raul/setup-",
    ".raul/nvmod-setup.",
    ".raul/ttw/",
    ".raul/hash-cache.json",
    ".nvmod/lock",
];

/// The record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    schema_version: u32,
    /// The digest of each part, by its path in the Instance.
    parts: BTreeMap<String, String>,
    /// The parts that were not as a run had left them when the next one began.
    others: BTreeSet<String>,
}

fn file(instance: &Path) -> PathBuf {
    instance.join(FOLDER).join(FILE_NAME)
}

fn read(instance: &Path) -> Option<Record> {
    let text = fs::read_to_string(file(instance)).ok()?;
    let record: Record = serde_json::from_str(&text).ok()?;
    (record.schema_version == SCHEMA_VERSION).then_some(record)
}

/// The part that the file at `path` in the Instance belongs to: the whole path in a Profile, else its first two names.
fn part_of(path: &str) -> &str {
    let names = if path.starts_with("profiles/") { 3 } else { 2 };
    path.match_indices('/')
        .nth(names - 1)
        .map_or(path, |(at, _)| &path[..at])
}

/// Adds the files below `folder` to `found`, each with its path in the Instance. A link is one entry and is not followed.
fn walk(folder: &Path, prefix: &str, found: &mut BTreeMap<String, String>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if NOT_COUNTED.iter().any(|start| path.starts_with(start)) {
            continue;
        }
        // Of the path and not of the entry: Windows keeps old values in the entry of a file with several hard links.
        let about = fs::symlink_metadata(entry.path())?;
        if about.is_dir() {
            walk(&entry.path(), &format!("{path}/"), found)?;
            continue;
        }
        let changed = about
            .modified()
            .ok()
            .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |since| since.as_nanos());
        found.insert(path, format!("{} {changed}", about.len()));
    }
    Ok(())
}

/// The digest of each part of `instance`, as it is now.
fn parts(instance: &Path) -> io::Result<BTreeMap<String, String>> {
    let mut found = BTreeMap::new();
    walk(instance, "", &mut found)?;
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (path, about) in found {
        let text = texts.entry(part_of(&path).to_owned()).or_default();
        let _ = writeln!(text, "{path}\0{about}");
    }
    Ok(texts
        .into_iter()
        .map(|(part, text)| (part, Sha256::of(text.as_bytes()).to_hex()))
        .collect())
}

/// The parts of `now` that are not as `record` says. A part that is gone is not one: nothing of it can be lost.
fn others(record: &Record, now: &BTreeMap<String, String>) -> BTreeSet<String> {
    now.iter()
        .filter(|(part, digest)| {
            record.others.contains(*part) || record.parts.get(*part) != Some(digest)
        })
        .map(|(part, _)| part.clone())
        .collect()
}

/// The parts of the Instance at `instance` that are not as its setup left them. `None` when there is no record to say it
/// from, as in an Instance that an older Raul set up.
///
/// # Errors
/// The Instance cannot be read whole.
pub(crate) fn since(instance: &Path) -> io::Result<Option<Vec<String>>> {
    let Some(record) = read(instance) else {
        return Ok(None);
    };
    Ok(Some(
        others(&record, &parts(instance)?).into_iter().collect(),
    ))
}

/// Writes down that everything in `instance` is of the setup, but for `others`. It is an aid: a record that cannot be
/// written leaves the old one, and then a restart refuses and a resume goes on.
pub(crate) fn note(instance: &Path, others: &BTreeSet<String>) {
    let Ok(parts) = parts(instance) else { return };
    let record = Record {
        schema_version: SCHEMA_VERSION,
        parts,
        others: others.clone(),
    };
    if let Ok(text) = serde_json::to_string(&record) {
        let _ = nvbase_files::Atomic::new().write(
            &nvbase_files::OsFs,
            &file(instance),
            text.as_bytes(),
        );
    }
}

/// Keeps the record of one run.
#[derive(Debug)]
pub(crate) struct Keeper {
    instance: PathBuf,
    /// What the run found that no run had made. `None` when nobody can say, and then no record is written.
    others: Option<BTreeSet<String>>,
}

impl Keeper {
    /// Begins a run in `instance`, whose journal is there when an earlier run began it (`journaled`).
    pub fn begin(instance: &Path, journaled: bool) -> Self {
        let others = if journaled {
            since(instance)
                .ok()
                .flatten()
                .map(|parts| parts.into_iter().collect())
        } else {
            // A setup begins where nothing is, or in a folder that is empty.
            let holds = |mut entries: fs::ReadDir| entries.next().is_some();
            (!fs::read_dir(instance).is_ok_and(holds)).then(BTreeSet::new)
        };
        Self {
            instance: instance.to_owned(),
            others,
        }
    }

    /// Writes down what is there now.
    pub fn note(&self) {
        if let Some(others) = &self.others {
            note(&self.instance, others);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{TempDir, write_file};

    fn made(dir: &TempDir) -> PathBuf {
        let root = dir.path().join("i");
        let run = Keeper::begin(&root, false);
        write_file(&root, "nvmod-instance.json", b"{}");
        write_file(&root, "mods/Alpha/a.esp", b"one");
        write_file(&root, "profiles/Default/modlist.txt", b"+Alpha");
        write_file(&root, ".nvmod/lock", b"held");
        write_file(&root, ".raul/ttw/out/half", b"half");
        run.note();
        root
    }

    fn named(root: &Path) -> Vec<String> {
        since(root).unwrap().unwrap()
    }

    #[test]
    fn a_file_belongs_to_its_mod_its_profile_or_itself() {
        for (path, part) in [
            ("nvmod-instance.json", "nvmod-instance.json"),
            ("mods/Alpha/textures/a.dds", "mods/Alpha"),
            (
                "profiles/Default/plugins.txt",
                "profiles/Default/plugins.txt",
            ),
            ("staging/Default/a/b", "staging/Default"),
        ] {
            assert_eq!(part_of(path), part);
        }
    }

    #[test]
    fn nothing_is_named_until_something_is_put_in_or_changed_and_a_part_that_is_gone_is_not() {
        let dir = TempDir::new("setup-made");
        let root = made(&dir);
        assert_eq!(named(&root), [""; 0]);
        // The lock and the half of an install that goes on later say nothing.
        fs::remove_file(root.join(".nvmod/lock")).unwrap();
        write_file(&root, ".raul/ttw/out/more", b"more");
        assert_eq!(named(&root), [""; 0]);
        write_file(&root, "mods/Mine/m.esp", b"mine");
        write_file(&root, "profiles/Default/modlist.txt", b"+Mine +Alpha");
        assert_eq!(named(&root), ["mods/Mine", "profiles/Default/modlist.txt"]);
        fs::remove_dir_all(root.join("profiles")).unwrap();
        fs::remove_dir_all(root.join("mods/Alpha")).unwrap();
        assert_eq!(named(&root), ["mods/Mine"]);
    }

    #[test]
    fn a_setup_in_an_empty_folder_has_a_record_and_one_in_a_folder_of_somebody_has_none() {
        let dir = TempDir::new("setup-made-empty");
        let root = dir.path().join("i");
        fs::create_dir(&root).unwrap();
        Keeper::begin(&root, false).note();
        assert_eq!(since(&root).unwrap(), Some(Vec::new()));
        let other = dir.path().join("o");
        write_file(&other, "mine.txt", b"mine");
        Keeper::begin(&other, false).note();
        assert_eq!(since(&other).unwrap(), None);
    }

    #[test]
    fn what_was_put_in_between_two_runs_stays_marked_when_the_second_run_ends() {
        let dir = TempDir::new("setup-made-between");
        let root = made(&dir);
        write_file(&root, "mods/Mine/m.esp", b"mine");
        let run = Keeper::begin(&root, true);
        write_file(&root, "mods/Beta/b.esp", b"of the run");
        run.note();
        assert_eq!(named(&root), ["mods/Mine"]);
        run.note();
        assert_eq!(named(&root), ["mods/Mine"]);
    }

    #[test]
    fn without_a_record_of_the_first_run_nobody_can_say_and_none_is_written_later() {
        let dir = TempDir::new("setup-made-older");
        let root = made(&dir);
        fs::remove_file(file(&root)).unwrap();
        assert_eq!(since(&root).unwrap(), None);
        Keeper::begin(&root, true).note();
        assert_eq!(since(&root).unwrap(), None);
        fs::write(
            file(&root),
            br#"{"schema_version":2,"parts":{},"others":[]}"#,
        )
        .unwrap();
        assert_eq!(
            since(&root).unwrap(),
            None,
            "a record of a newer Raul is not read"
        );
    }
}
