// SPDX-License-Identifier: GPL-3.0-only
//! What a change made, so that its undo removes that and nothing else. When a change is complete, the size and the time
//! of every file that it made are noted beside its journal. The undo removes a file that is still as noted. Everything
//! else, a file that someone added or changed since, goes to `.nvmod/trash/<id>/undone/` with its path in the Instance.

use crate::{Journal, KIND_INSTALL, Op, there, write_atomic};
use nvmod_deploy::sweep::{self, Kind};
use nvmod_instance::NvmodInstance;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const MADE_FILE: &str = "made.json";

/// What a file was when its change was complete: the size, and the time of its last write in nanoseconds since 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Stamp(u64, i64);

impl Stamp {
    fn of(meta: &fs::Metadata) -> Option<Stamp> {
        // An archive can hold a time before 1970.
        let time = match meta.modified().ok()?.duration_since(UNIX_EPOCH) {
            Ok(after) => i64::try_from(after.as_nanos()).unwrap_or(i64::MAX),
            Err(e) => i64::try_from(e.duration().as_nanos()).map_or(i64::MIN, |before| -before),
        };
        Some(Stamp(meta.len(), time))
    }
}

/// The files that a change made, each by its path in the Instance.
#[derive(Debug, Serialize, Deserialize)]
struct Made {
    schema: u32,
    files: BTreeMap<String, Stamp>,
}

/// One entry of a file or folder that a change made.
struct Found {
    /// The path in the Instance.
    path: PathBuf,
    /// The path as text, `/` separated.
    name: String,
    is_dir: bool,
    /// `None` for anything but a plain file.
    stamp: Option<Stamp>,
}

fn io(path: &Path, e: &std::io::Error) -> String {
    format!("{}: {e}", path.display())
}

/// What is at `path` in the Instance at `root` and below it, a folder after everything in it. Empty when nothing is there.
fn walk(root: &Path, path: &str) -> Result<Vec<Found>, String> {
    fn add(root: &Path, path: PathBuf, name: String, out: &mut Vec<Found>) -> Result<(), String> {
        let at = root.join(&path);
        let meta = fs::symlink_metadata(&at).map_err(|e| io(&at, &e))?;
        if meta.is_dir() {
            let entries = fs::read_dir(&at).and_then(Iterator::collect::<Result<Vec<_>, _>>);
            let mut entries = entries.map_err(|e| io(&at, &e))?;
            entries.sort_by_key(fs::DirEntry::file_name);
            for entry in entries {
                let file = entry.file_name();
                let name = format!("{name}/{}", file.to_string_lossy());
                add(root, path.join(file), name, out)?;
            }
        }
        out.push(Found {
            path,
            name,
            is_dir: meta.is_dir(),
            stamp: meta.is_file().then(|| Stamp::of(&meta)).flatten(),
        });
        Ok(())
    }
    let mut out = Vec::new();
    if there(&root.join(path))? {
        add(root, PathBuf::from(path), path.to_owned(), &mut out)?;
    }
    Ok(out)
}

/// The path of a file or folder that `op` made.
fn made_by(op: &Op) -> Option<&str> {
    match op {
        Op::Create { path } | Op::Restore { path, saved: None } => Some(path),
        _ => None,
    }
}

/// The Profile whose Staging tree, or whose manifest of one, is at `path`. A tree is told by its manifest, not by the note.
fn staged_profile(path: &str) -> Option<&str> {
    let name = path.strip_prefix("staging/")?;
    Some(name.strip_suffix(".json").unwrap_or(name))
}

/// Notes in the folder `entry` which files the change of `journal` made.
///
/// # Errors
/// The files cannot be read or the note cannot be written. An undo then keeps everything that the change made.
pub(crate) fn note(
    instance: &NvmodInstance,
    journal: &Journal,
    entry: &Path,
) -> Result<(), String> {
    let installed = (journal.kind == KIND_INSTALL).then(|| format!("mods/{}", journal.r#mod));
    let made = journal.ops.iter().filter_map(made_by).map(str::to_owned);
    let mut files = BTreeMap::new();
    for path in made.chain(installed) {
        if staged_profile(&path).is_none() {
            let found = walk(&instance.root, &path)?;
            files.extend(found.into_iter().filter_map(|f| Some((f.name, f.stamp?))));
        }
    }
    if files.is_empty() {
        return Ok(());
    }
    let text = serde_json::to_string(&Made { schema: 1, files }).map_err(|e| e.to_string())?;
    write_atomic(&entry.join(MADE_FILE), text.as_bytes())
}

/// What is known of the files that a change made.
enum Known {
    /// This process made them a moment ago: nobody else can have added one.
    AllOurs,
    /// The files that it made.
    These(BTreeMap<String, Stamp>),
    /// The change was cut off, or an older version made it.
    Nothing,
}

/// The undo of what one change made.
pub(crate) struct TakeBack<'a> {
    instance: &'a NvmodInstance,
    known: Known,
    /// The folder in the Instance that takes what is kept.
    undone: String,
    /// What was kept: the paths in the Instance where the files are now.
    pub(crate) kept: Vec<String>,
}

impl<'a> TakeBack<'a> {
    /// `entry` is the folder of the change `id`; `ours` says that this process began it and did not complete it.
    pub(crate) fn new(instance: &'a NvmodInstance, id: &str, entry: &Path, ours: bool) -> Self {
        let noted = || -> Option<Made> {
            serde_json::from_slice(&fs::read(entry.join(MADE_FILE)).ok()?).ok()
        };
        let known = match noted() {
            _ if ours => Known::AllOurs,
            Some(made) if made.schema == 1 => Known::These(made.files),
            _ => Known::Nothing,
        };
        // An undo that stopped half way and runs again leaves what the first one kept.
        let folder = |n: u32| match n {
            1 => format!(".nvmod/trash/{id}/undone"),
            n => format!(".nvmod/trash/{id}/undone-{n}"),
        };
        let mut n = 1;
        while fs::symlink_metadata(instance.root.join(folder(n))).is_ok() {
            n += 1;
        }
        TakeBack {
            instance,
            known,
            undone: folder(n),
            kept: Vec::new(),
        }
    }

    /// Moves `path`, called `name`, to the trash and notes where it is now.
    fn keep(&mut self, path: &Path, name: &str) -> Result<(), String> {
        let from = self.instance.root.join(path);
        let to = self.instance.root.join(&self.undone).join(path);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| io(parent, &e))?;
        }
        nvbase_files::move_to(&nvbase_files::OsFs, &from, &to).map_err(|e| e.to_string())?;
        self.kept.push(format!("{}/{name}", self.undone));
        Ok(())
    }

    /// Removes the files of `found` that are `ours` and keeps the others. The folders are empty then, and go too.
    fn sort_out(&mut self, found: &[Found], ours: impl Fn(&Found) -> bool) -> Result<(), String> {
        for one in found {
            let at = self.instance.root.join(&one.path);
            if one.is_dir {
                fs::remove_dir(&at).map_err(|e| io(&at, &e))?;
            } else if ours(one) {
                fs::remove_file(&at).map_err(|e| io(&at, &e))?;
            } else {
                self.keep(&one.path, &one.name)?;
            }
        }
        Ok(())
    }

    /// Takes back the file or folder `path` that the change made. Nothing happens when it is gone already.
    pub(crate) fn remove(&mut self, path: &str) -> Result<(), String> {
        if let Some(profile) = staged_profile(path) {
            return self.unstage(profile);
        }
        let found = walk(&self.instance.root, path)?;
        let known = std::mem::replace(&mut self.known, Known::Nothing);
        let done = match &known {
            Known::AllOurs => self.sort_out(&found, |_| true),
            Known::These(files) => self.sort_out(&found, |f| {
                f.stamp.is_some() && files.get(&f.name) == f.stamp.as_ref()
            }),
            Known::Nothing if found.iter().all(|f| f.is_dir) => self.sort_out(&found, |_| true),
            Known::Nothing => self.keep(Path::new(path), path),
        };
        self.known = known;
        done
    }

    /// Takes back the Staging tree of `profile` that the change built, with its manifest. Files that a program wrote into
    /// the tree are kept, and all of it is when the manifest does not tell which these are.
    pub(crate) fn unstage(&mut self, profile: &str) -> Result<(), String> {
        let tree = format!("staging/{profile}");
        let found = walk(&self.instance.root, &tree)?;
        if matches!(self.known, Known::AllOurs) || found.iter().all(|f| f.is_dir) {
            self.sort_out(&found, |_| true)?;
        } else if let Ok(changes) = sweep::scan(self.instance, profile) {
            // A file that was changed in place is a second name of the provider's file, which is still there or was kept.
            let data = format!("{tree}/data/");
            let written: HashSet<String> = changes
                .into_iter()
                .filter(|change| matches!(change.kind, Kind::New | Kind::Replaced))
                .map(|change| format!("{data}{}", change.path))
                .collect();
            self.sort_out(&found, |f| {
                f.name.starts_with(&data) && !written.contains(&f.name)
            })?;
        } else {
            self.keep(Path::new(&tree), &tree)?;
        }
        let manifest = self.instance.root.join(format!("{tree}.json"));
        if there(&manifest)? {
            fs::remove_file(&manifest).map_err(|e| io(&manifest, &e))?;
        }
        Ok(())
    }
}
