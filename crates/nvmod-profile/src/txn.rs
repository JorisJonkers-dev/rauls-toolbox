// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-profile
//! The one door through which `raul profile apply` writes. Every write, removal and link goes through a
//! [`Txn`], which (1) refuses a path outside the Instance and the named prefix, (2) keeps a before image in
//! `.nvmod/apply-journal/<id>/` so a failed or interrupted run is put back (and a crashed one on the next run),
//! and (3) in a dry run keeps the changes in memory, so later steps see them and nothing is written.

use nvbase_files::{Atomic, FileSystem, OsFs};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// One change a run made or would make.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Action {
    /// `write`, `remove`, `link`, `unlink`, `mkdir` or `rmdir`.
    pub action: &'static str,
    /// The path, as given.
    pub path: String,
    /// Why, in a few words.
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "kebab-case")]
enum Before {
    Absent,
    /// The name of the copy of the old bytes in the journal folder.
    File(String),
    /// The old target of a symbolic link.
    Link(String),
    /// A folder that was there (empty) and was removed.
    EmptyDir,
    /// A folder that did not exist and was made.
    MadeDir,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entry {
    path: String,
    before: Before,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Journal {
    schema: u32,
    entries: Vec<Entry>,
}

const JOURNALS: &str = "apply-journal";

/// A set of changes that happen together or not at all.
#[derive(Debug)]
pub struct Txn {
    dry: bool,
    roots: Vec<PathBuf>,
    dir: Option<PathBuf>,
    journal: Journal,
    overlay: BTreeMap<PathBuf, Option<Vec<u8>>>,
    /// What was done (or would be).
    pub actions: Vec<Action>,
    /// Paths written or removed (for the read-only check of a dry run).
    pub touched: Vec<PathBuf>,
}

fn io(path: &Path, e: &std::io::Error) -> String {
    format!("{}: {e}", path.display())
}

/// Whether the error says that nothing is there; any other one says that nobody knows.
fn is_absent(e: &std::io::Error) -> bool {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    matches!(e.kind(), NotFound | NotADirectory)
}

fn lexical(path: &Path) -> bool {
    !path.components().any(|c| matches!(c, Component::ParentDir))
}

/// Whether `path` is one of `roots` or below one, however each is spelled: two runs may name the Instance in two ways, by
/// a path from the working folder or through a link. A path with a step up is never inside.
fn within(path: &Path, roots: &[PathBuf]) -> bool {
    let absolute = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    // The folder that is there, with its links followed, and below it the rest: the last part itself can be a link that
    // a run made.
    let place = |p: &Path| {
        let there = p.ancestors().skip(1).find(|above| above.exists());
        there.map_or_else(
            || p.to_path_buf(),
            |above| real(above).join(p.strip_prefix(above).unwrap_or(p)),
        )
    };
    lexical(path)
        && roots.iter().any(|root| {
            path.starts_with(root)
                || path.is_absolute()
                    && (absolute(path).starts_with(absolute(root))
                        || place(path).starts_with(real(root)))
        })
}

#[cfg(unix)]
fn symlink_dir(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn symlink_dir(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_dir(target, link)
}

/// Remove the file or symbolic link `path`. On Windows a link to a folder is a directory entry: `remove_file`
/// refuses it ("Access is denied") and `remove_dir` removes it, the link only, never what it points to.
fn remove_entry(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileTypeExt;
        if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink_dir()) {
            return fs::remove_dir(path);
        }
    }
    fs::remove_file(path)
}

/// Writes `bytes` to `path` whole and flushed. A read-only file is replaced too: `apply` refuses one before it begins,
/// and a collection or an undo must not stop half way at one.
fn atomic_write(fs: &dyn FileSystem, path: &Path, bytes: &[u8]) -> Result<(), String> {
    Atomic::new()
        .over_read_only()
        .write(fs, path, bytes)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Writes the journal, which must be on the disk before the change that it describes. Its folder is flushed with it, and so
/// are the names of the copies beside it.
fn write_journal(fs: &dyn FileSystem, dir: &Path, journal: &Journal) -> Result<(), String> {
    let text = serde_json::to_string(journal).map_err(|e| e.to_string())?;
    Atomic::new()
        .sync_dir()
        .write(fs, &dir.join("journal.json"), text.as_bytes())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Copies the file `path` as it is to the new file `copy`, flushed: the only way back when the run is cut off.
fn keep(fs: &dyn FileSystem, path: &Path, copy: &Path) -> Result<(), String> {
    fs.copy_new(path, copy, true).map_err(|e| io(path, &e))
}

/// Removes the journal folder `dir` after what it describes is on the disk: the folders of every change are flushed
/// first, once each. Without that a power cut could keep the removal and lose a change. The journal goes before the copies
/// that it names: one without its copies would stop every later run.
fn drop_journal(fs: &dyn FileSystem, entries: &[Entry], dir: &Path) {
    let changed: BTreeMap<_, &Path> = entries
        .iter()
        .map(|entry| Path::new(&entry.path))
        .map(|path| (path.parent(), path))
        .collect();
    for path in changed.into_values() {
        // A folder that the undo has removed cannot be flushed, and needs no flush.
        let _ = fs.sync_name(path);
    }
    let journal = dir.join("journal.json");
    if fs.remove_file(&journal).is_ok() && fs.sync_dir(dir).is_ok() {
        let _ = nvbase_files::remove_tree(fs, dir);
    }
}

fn id() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    format!("{now:016}-{}", std::process::id())
}

fn undo_entries(entries: &[Entry], dir: &Path) -> Result<(), String> {
    for entry in entries.iter().rev() {
        let path = PathBuf::from(&entry.path);
        let is_link = fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink());
        match &entry.before {
            Before::Absent => {
                if is_link || path.is_file() {
                    remove_entry(&path).map_err(|e| io(&path, &e))?;
                }
            }
            Before::File(name) => {
                let bytes = fs::read(dir.join(name)).map_err(|e| io(&dir.join(name), &e))?;
                atomic_write(&OsFs, &path, &bytes)?;
            }
            Before::Link(target) => {
                if is_link || path.is_file() {
                    remove_entry(&path).map_err(|e| io(&path, &e))?;
                }
                symlink_dir(Path::new(target), &path).map_err(|e| io(&path, &e))?;
            }
            Before::EmptyDir => {
                fs::create_dir_all(&path).map_err(|e| io(&path, &e))?;
            }
            Before::MadeDir => {
                let _ = fs::remove_dir(&path);
            }
        }
    }
    Ok(())
}

/// The journal of the run that was cut off in the folder `dir`, checked as a whole: every path is in one of `roots`, and
/// every copy is one of the folder. `None` when the run stopped before its first change and has no journal.
fn cut_off_run(dir: &Path, roots: &[PathBuf]) -> Result<Option<Journal>, String> {
    let path = dir.join("journal.json");
    match fs::symlink_metadata(&path) {
        Err(e) if is_absent(&e) => return Ok(None),
        Err(e) => return Err(io(&path, &e)),
        Ok(_) => {}
    }
    let journal: Journal = fs::read(&path)
        .map_err(|e| e.to_string())
        .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|e| e.to_string()))
        .map_err(|why| {
            format!(
                "{}: {why}; a run was cut off here and cannot be restored automatically. Copies of the files as they were are in that folder, each with the name of its file: copy back what you need, delete the folder and try again",
                path.display()
            )
        })?;
    for entry in &journal.entries {
        if !within(Path::new(&entry.path), roots) {
            return Err(format!(
                "{}: a run was cut off here, and it names `{}`, which is neither in this Instance nor in the prefix of this run; nothing was restored. If that run was for another prefix, run it again with that one. If the Instance was copied or moved since, copies of the files as they were are in that folder: copy back what you need, delete the folder and try again",
                path.display(),
                entry.path
            ));
        }
        if let Before::File(name) = &entry.before
            && !is_one_name(name)
        {
            return Err(format!(
                "{}: a run was cut off here, and `{name}` is not the name of a copy in that folder; nothing was restored. Copy back what you need, delete the folder and try again",
                path.display()
            ));
        }
    }
    Ok(Some(journal))
}

/// Whether `name` is the name of one file: no folder, no step up, no path from the root.
fn is_one_name(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!(
        (parts.next(), parts.next()),
        (Some(Component::Normal(_)), None)
    )
}

/// Put back what a run that never finished had changed (a crash, a power cut): every journal under
/// `.nvmod/apply-journal/` is undone and removed. A folder without a `journal.json` is a run that stopped before its
/// first change; it is only removed.
///
/// A journal holds full paths, and an Instance can come from another machine or person. So every journal is checked
/// before the first change: only what is in one of `roots` is put back.
///
/// # Errors
/// A reason, when a journal cannot be read, names a place outside `roots` (nothing was changed then), or a before image
/// cannot be restored. The folder is kept, because it holds the only copy of the files as they were.
pub fn recover(instance_root: &Path, roots: &[PathBuf]) -> Result<usize, String> {
    let root = instance_root.join(".nvmod").join(JOURNALS);
    let entries = match fs::read_dir(&root) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        entries => entries.map_err(|e| io(&root, &e))?,
    };
    let mut dirs = entries
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<Vec<PathBuf>, _>>()
        .map_err(|e| io(&root, &e))?;
    dirs.sort();
    let runs = dirs
        .into_iter()
        .rev()
        .map(|dir| cut_off_run(&dir, roots).map(|journal| (dir, journal)))
        .collect::<Result<Vec<_>, _>>()?;
    let mut done = 0;
    for (dir, journal) in runs {
        if let Some(journal) = journal {
            undo_entries(&journal.entries, &dir)?;
            drop_journal(&OsFs, &journal.entries, &dir);
            done += 1;
        } else {
            let _ = fs::remove_dir_all(&dir);
        }
    }
    let _ = fs::remove_dir(&root);
    Ok(done)
}

impl Txn {
    /// Start a set of changes that may write under `roots` only. A dry run writes nothing at all.
    ///
    /// # Errors
    /// The journal folder cannot be made.
    pub fn begin(instance_root: &Path, roots: Vec<PathBuf>, dry: bool) -> Result<Txn, String> {
        Txn::begin_as(instance_root, roots, dry, &id())
    }

    /// [`Txn::begin`] with the name of the journal folder given (a time and a process number in [`Txn::begin`]).
    fn begin_as(
        instance_root: &Path,
        roots: Vec<PathBuf>,
        dry: bool,
        id: &str,
    ) -> Result<Txn, String> {
        let dir = if dry {
            None
        } else {
            let dir = instance_root.join(".nvmod").join(JOURNALS).join(id);
            fs::create_dir_all(&dir).map_err(|e| io(&dir, &e))?;
            Some(dir)
        };
        let txn = Txn {
            dry,
            roots,
            dir,
            journal: Journal {
                schema: 1,
                entries: Vec::new(),
            },
            overlay: BTreeMap::new(),
            actions: Vec::new(),
            touched: Vec::new(),
        };
        txn.save()?;
        Ok(txn)
    }

    fn save(&self) -> Result<(), String> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        write_journal(&OsFs, dir, &self.journal)
    }

    fn check(&self, path: &Path) -> Result<(), String> {
        if lexical(path) && self.roots.iter().any(|r| path.starts_with(r)) {
            Ok(())
        } else {
            Err(format!(
                "refusing to change {}: it is outside the Instance and the named prefix",
                path.display()
            ))
        }
    }

    fn note(&mut self, action: &'static str, path: &Path, note: &str) {
        self.actions.push(Action {
            action,
            path: path.display().to_string(),
            note: note.to_owned(),
        });
    }

    fn remember(&mut self, path: &Path, before: Before) -> Result<(), String> {
        if self.dir.is_none() {
            return Ok(());
        }
        // From the root of the disk: the next run may start in another folder.
        let path = std::path::absolute(path).map_err(|e| io(path, &e))?;
        self.journal.entries.push(Entry {
            path: path.display().to_string(),
            before,
        });
        self.save()
    }

    /// The before image of `path` (a file, a link or nothing), saved to the journal.
    fn image(&mut self, path: &Path) -> Result<(), String> {
        let Some(dir) = self.dir.clone() else {
            return Ok(());
        };
        let before = match fs::symlink_metadata(path) {
            Err(e) if is_absent(&e) => Before::Absent,
            Err(e) => return Err(io(path, &e)),
            Ok(m) if m.file_type().is_symlink() => Before::Link(
                fs::read_link(path)
                    .map_err(|e| io(path, &e))?
                    .display()
                    .to_string(),
            ),
            Ok(m) if m.is_file() => {
                // The name of the file tells a player which copy is which when the journal is damaged.
                let of: String = path
                    .file_name()
                    .map_or_default(|n| n.to_string_lossy().chars().take(60).collect());
                let name = format!("{:04}-{of}.bak", self.journal.entries.len());
                keep(&OsFs, path, &dir.join(&name))?;
                Before::File(name)
            }
            Ok(_) => return Err(format!("{} is not a file", path.display())),
        };
        self.remember(path, before)
    }

    /// The place between two sub-steps (the cancellation and failure-injection hook); a dry run has none.
    ///
    /// # Errors
    /// The reason the run must stop.
    pub fn step(&self, name: &str) -> Result<(), String> {
        if self.dry {
            return Ok(());
        }
        nvmod_instance::cancel::step_point(name)
    }

    /// The bytes of the file `path`, as this run has left it; `None` when there is no such file. A link is read
    /// through.
    ///
    /// # Errors
    /// The file exists and cannot be read, or is too large.
    pub fn read(&self, path: &Path) -> Result<Option<Vec<u8>>, String> {
        if let Some(v) = self.overlay.get(path) {
            return Ok(v.clone());
        }
        if !path.is_file() {
            return Ok(None);
        }
        nvdata_vfs::limited::read_limited(path)
            .map(Some)
            .map_err(|e| io(path, &e))
    }

    /// Make the folder `path` and the folders above it that are missing.
    ///
    /// # Errors
    /// The path is outside the roots, or a folder cannot be made.
    pub fn make_dir(&mut self, path: &Path) -> Result<(), String> {
        self.check(path)?;
        let mut missing = Vec::new();
        let mut at = Some(path);
        while let Some(p) = at {
            if p.exists()
                || self.overlay.contains_key(p)
                || !self.roots.iter().any(|r| p.starts_with(r))
            {
                break;
            }
            missing.push(p.to_path_buf());
            at = p.parent();
        }
        for p in missing.into_iter().rev() {
            self.note("mkdir", &p, "folder made");
            if self.dry {
                self.overlay.insert(p, None);
                continue;
            }
            fs::create_dir(&p).map_err(|e| io(&p, &e))?;
            self.remember(&p, Before::MadeDir)?;
        }
        Ok(())
    }

    /// Write `bytes` to `path` (a temporary file, then a rename).
    ///
    /// # Errors
    /// The path is outside the roots or the write fails.
    pub fn write(&mut self, path: &Path, bytes: &[u8], why: &str) -> Result<(), String> {
        self.check(path)?;
        self.note("write", path, why);
        self.touched.push(path.to_path_buf());
        if self.dry {
            self.overlay
                .insert(path.to_path_buf(), Some(bytes.to_vec()));
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            self.make_dir(parent)?;
        }
        self.image(path)?;
        atomic_write(&OsFs, path, bytes)
    }

    /// Remove the file or link `path` (nothing when it is not there).
    ///
    /// # Errors
    /// The path is outside the roots or the removal fails.
    pub fn remove(&mut self, path: &Path, why: &str) -> Result<(), String> {
        self.check(path)?;
        let there = self.read(path)?.is_some()
            || fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink());
        if !there {
            return Ok(());
        }
        self.note("remove", path, why);
        self.touched.push(path.to_path_buf());
        if self.dry {
            self.overlay.insert(path.to_path_buf(), None);
            return Ok(());
        }
        self.image(path)?;
        remove_entry(path).map_err(|e| io(path, &e))
    }

    /// Remove the empty folder `path`.
    ///
    /// # Errors
    /// The path is outside the roots or the removal fails.
    pub fn remove_empty_dir(&mut self, path: &Path, why: &str) -> Result<(), String> {
        self.check(path)?;
        self.note("rmdir", path, why);
        if self.dry {
            return Ok(());
        }
        fs::remove_dir(path).map_err(|e| io(path, &e))?;
        self.remember(path, Before::EmptyDir)
    }

    /// Make `link` a symbolic link to the folder `target`, replacing a link that is there.
    ///
    /// # Errors
    /// The path is outside the roots, a file is in the way, or the link cannot be made.
    pub fn link(&mut self, link: &Path, target: &Path, why: &str) -> Result<(), String> {
        self.check(link)?;
        self.note("link", link, &format!("{why}: -> {}", target.display()));
        if self.dry {
            return Ok(());
        }
        if let Some(parent) = link.parent() {
            self.make_dir(parent)?;
        }
        self.image(link)?;
        if fs::symlink_metadata(link).is_ok() {
            remove_entry(link).map_err(|e| io(link, &e))?;
        }
        symlink_dir(target, link).map_err(|e| io(link, &e))
    }

    /// Remove the symbolic link `link` (never a folder or a file).
    ///
    /// # Errors
    /// The path is outside the roots or the removal fails.
    pub fn unlink(&mut self, link: &Path, why: &str) -> Result<(), String> {
        self.check(link)?;
        if !fs::symlink_metadata(link).is_ok_and(|m| m.file_type().is_symlink()) {
            return Ok(());
        }
        self.note("unlink", link, why);
        if self.dry {
            return Ok(());
        }
        self.image(link)?;
        remove_entry(link).map_err(|e| io(link, &e))
    }

    /// The run succeeded: drop the journal.
    pub fn commit(self) {
        if let Some(dir) = self.dir {
            drop_journal(&OsFs, &self.journal.entries, &dir);
            if let Some(parent) = dir.parent() {
                let _ = fs::remove_dir(parent);
            }
        }
    }

    /// The run failed: put every change back and drop the journal.
    ///
    /// # Errors
    /// A before image cannot be restored (the journal is kept, so the next run retries).
    pub fn rollback(self) -> Result<(), String> {
        let Some(dir) = self.dir else {
            return Ok(());
        };
        undo_entries(&self.journal.entries, &dir)?;
        drop_journal(&OsFs, &self.journal.entries, &dir);
        if let Some(parent) = dir.parent() {
            let _ = fs::remove_dir(parent);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_to_a_folder_is_removed_and_what_it_points_to_stays() {
        let dir = nvdata_testkit::TempDir::new("txn-link");
        let target = dir.path().join("saves");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("Save1.fos"), b"keep").unwrap();
        let link = dir.path().join("__MO_Saves");
        symlink_dir(&target, &link).unwrap();
        assert_eq!(fs::read(link.join("Save1.fos")).unwrap(), b"keep");
        remove_entry(&link).unwrap();
        assert!(fs::symlink_metadata(&link).is_err(), "the link is gone");
        assert_eq!(fs::read(target.join("Save1.fos")).unwrap(), b"keep");
        // A plain file is removed too; a real folder is not.
        let file = dir.path().join("file");
        fs::write(&file, b"x").unwrap();
        remove_entry(&file).unwrap();
        assert!(!file.exists());
        assert!(remove_entry(&target).is_err());
        assert!(target.join("Save1.fos").is_file());
    }

    use nvdata_testkit::write_file;

    /// An Instance folder and a prefix folder, both under one scratch folder.
    struct Roots {
        _dir: nvdata_testkit::TempDir,
        instance: PathBuf,
        prefix: PathBuf,
    }

    fn roots() -> Roots {
        let dir = nvdata_testkit::TempDir::new("txn");
        let instance = dir.path().join("inst");
        let prefix = dir.path().join("prefix");
        fs::create_dir_all(&instance).unwrap();
        fs::create_dir_all(&prefix).unwrap();
        Roots {
            _dir: dir,
            instance,
            prefix,
        }
    }

    fn begin(r: &Roots, dry: bool) -> Txn {
        let roots = vec![r.instance.clone(), r.prefix.clone()];
        Txn::begin_as(&r.instance, roots, dry, "id-1").unwrap()
    }

    fn recover_all(r: &Roots) -> Result<usize, String> {
        recover(&r.instance, &[r.instance.clone(), r.prefix.clone()])
    }

    fn journal_dir(r: &Roots) -> PathBuf {
        r.instance.join(".nvmod/apply-journal")
    }

    #[test]
    fn a_path_with_a_parent_step_is_not_lexical() {
        assert!(lexical(Path::new("/a/b/c")));
        assert!(!lexical(Path::new("/a/../b")));
    }

    #[test]
    fn the_journal_folder_is_named_by_the_time_and_the_process() {
        let name = id();
        let (time, pid) = name.split_once('-').unwrap();
        assert_eq!(time.len(), 16);
        assert_eq!(pid, std::process::id().to_string());
    }

    #[test]
    fn a_path_outside_the_roots_or_with_a_parent_step_is_refused_for_every_change() {
        let r = roots();
        let mut txn = begin(&r, false);
        let outside = r.instance.parent().unwrap().join("elsewhere.txt");
        let sneaky = r.prefix.join("../elsewhere.txt");
        for path in [&outside, &sneaky] {
            for result in [
                txn.write(path, b"x", "w"),
                txn.remove(path, "r"),
                txn.make_dir(path),
                txn.remove_empty_dir(path, "d"),
                txn.link(path, &r.prefix, "l"),
                txn.unlink(path, "u"),
            ] {
                let why = result.unwrap_err();
                assert!(
                    why.contains("outside the Instance and the named prefix"),
                    "{why}"
                );
            }
        }
        assert!(!outside.exists());
        assert_eq!(txn.actions, []);
    }

    #[test]
    fn a_write_makes_its_folders_keeps_a_before_image_and_commit_drops_the_journal() {
        let r = roots();
        let mut txn = begin(&r, false);
        let path = r.prefix.join("a/b/file.txt");
        txn.write(&path, b"new", "why").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        let actions: Vec<_> = txn
            .actions
            .iter()
            .map(|a| (a.action, a.note.as_str()))
            .collect();
        assert_eq!(
            actions,
            [
                ("write", "why"),
                ("mkdir", "folder made"),
                ("mkdir", "folder made")
            ]
        );
        assert_eq!(txn.touched, std::slice::from_ref(&path));
        assert!(journal_dir(&r).join("id-1/journal.json").is_file());
        txn.commit();
        assert!(
            !journal_dir(&r).exists(),
            "the journal and its folder are gone"
        );
        assert_eq!(fs::read(&path).unwrap(), b"new");
    }

    #[test]
    fn a_rollback_puts_back_a_changed_file_removes_a_new_one_and_removes_folders_it_made() {
        let r = roots();
        let old = r.prefix.join("old.txt");
        fs::write(&old, b"before").unwrap();
        let mut txn = begin(&r, false);
        txn.write(&old, b"after", "change").unwrap();
        txn.write(&r.prefix.join("deep/new.txt"), b"x", "create")
            .unwrap();
        txn.rollback().unwrap();
        assert_eq!(fs::read(&old).unwrap(), b"before");
        assert!(!r.prefix.join("deep").exists());
        assert!(!journal_dir(&r).exists());
    }

    #[test]
    fn a_rollback_puts_back_a_removed_file_and_a_removed_empty_folder() {
        let r = roots();
        let file = r.prefix.join("f.txt");
        fs::write(&file, b"keep me").unwrap();
        fs::create_dir(r.prefix.join("empty")).unwrap();
        let mut txn = begin(&r, false);
        txn.remove(&file, "gone").unwrap();
        txn.remove_empty_dir(&r.prefix.join("empty"), "folder gone")
            .unwrap();
        assert!(!file.exists() && !r.prefix.join("empty").exists());
        txn.rollback().unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"keep me");
        assert!(r.prefix.join("empty").is_dir());
    }

    #[test]
    fn a_rollback_puts_back_a_link_that_was_replaced_and_removes_one_that_was_new() {
        let r = roots();
        let (a, b) = (r.instance.join("a"), r.instance.join("b"));
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        let link = r.prefix.join("saves");
        symlink_dir(&a, &link).unwrap();
        let mut txn = begin(&r, false);
        txn.link(&link, &b, "to b").unwrap();
        txn.link(&r.prefix.join("new-link"), &a, "new").unwrap();
        assert_eq!(fs::read_link(&link).unwrap(), b);
        txn.rollback().unwrap();
        assert_eq!(fs::read_link(&link).unwrap(), a);
        assert!(fs::symlink_metadata(r.prefix.join("new-link")).is_err());
    }

    #[test]
    fn unlinking_a_link_is_undone_by_a_rollback_and_unlinking_a_plain_file_does_nothing() {
        let r = roots();
        let target = r.instance.join("saves");
        fs::create_dir(&target).unwrap();
        let link = r.prefix.join("link");
        symlink_dir(&target, &link).unwrap();
        fs::write(r.prefix.join("plain"), b"x").unwrap();
        let mut txn = begin(&r, false);
        txn.unlink(&link, "off").unwrap();
        txn.unlink(&r.prefix.join("plain"), "not a link").unwrap();
        assert_eq!(txn.actions.len(), 1);
        assert!(fs::symlink_metadata(&link).is_err());
        assert!(r.prefix.join("plain").is_file());
        txn.rollback().unwrap();
        assert_eq!(fs::read_link(&link).unwrap(), target);
    }

    #[test]
    fn removing_what_is_not_there_does_nothing_and_a_folder_is_not_a_file_to_change() {
        let r = roots();
        let mut txn = begin(&r, false);
        txn.remove(&r.prefix.join("nothing"), "x").unwrap();
        assert_eq!(txn.actions, []);
        fs::create_dir(r.prefix.join("dir")).unwrap();
        let why = txn.write(&r.prefix.join("dir"), b"x", "w").unwrap_err();
        assert!(why.contains("is not a file"), "{why}");
    }

    #[test]
    fn a_dry_run_keeps_changes_in_memory_so_later_reads_see_them_and_writes_nothing() {
        let r = roots();
        let existing = r.prefix.join("existing.txt");
        fs::write(&existing, b"disk").unwrap();
        let mut txn = begin(&r, true);
        assert!(!journal_dir(&r).exists(), "a dry run has no journal");
        let new = r.prefix.join("sub/new.txt");
        txn.write(&new, b"memory", "w").unwrap();
        txn.write(&existing, b"changed", "w").unwrap();
        assert_eq!(txn.read(&new).unwrap().as_deref(), Some(&b"memory"[..]));
        assert_eq!(
            txn.read(&existing).unwrap().as_deref(),
            Some(&b"changed"[..])
        );
        txn.remove(&existing, "gone").unwrap();
        assert_eq!(txn.read(&existing).unwrap(), None);
        assert!(!new.exists() && !r.prefix.join("sub").exists());
        assert_eq!(fs::read(&existing).unwrap(), b"disk");
        assert!(txn.step("anything").is_ok());
        txn.commit();
        assert_eq!(fs::read(&existing).unwrap(), b"disk");
    }

    #[test]
    fn a_dry_run_notes_links_unlinks_and_folders_and_changes_nothing() {
        let r = roots();
        let target = r.instance.join("saves");
        fs::create_dir(&target).unwrap();
        let link = r.prefix.join("link");
        symlink_dir(&target, &link).unwrap();
        fs::create_dir(r.prefix.join("empty")).unwrap();
        let mut txn = begin(&r, true);
        txn.unlink(&link, "off").unwrap();
        txn.link(&r.prefix.join("other"), &target, "on").unwrap();
        txn.remove_empty_dir(&r.prefix.join("empty"), "x").unwrap();
        txn.make_dir(&r.prefix.join("made/deeper")).unwrap();
        let kinds: Vec<_> = txn.actions.iter().map(|a| a.action).collect();
        assert_eq!(kinds, ["unlink", "link", "rmdir", "mkdir", "mkdir"]);
        assert!(fs::symlink_metadata(&link).is_ok());
        assert!(r.prefix.join("empty").is_dir());
        assert!(!r.prefix.join("made").exists());
        assert!(txn.actions[1].note.contains("on: ->"));
    }

    #[test]
    fn a_write_through_a_link_replaces_the_link_and_leaves_what_it_pointed_to() {
        let r = roots();
        let real = r.instance.join("real.txt");
        fs::write(&real, b"real").unwrap();
        let path = r.prefix.join("shared.txt");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&real, &path).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&real, &path).unwrap();
        atomic_write(&OsFs, &path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read(&real).unwrap(), b"real");
        assert!(
            !fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_dir(&r.prefix).unwrap().count(), 1);
    }

    #[test]
    fn an_atomic_write_that_cannot_rename_names_the_path_and_leaves_no_temporary_file() {
        let r = roots();
        let blocked = r.prefix.join("blocked");
        fs::create_dir(&blocked).unwrap();
        let why = atomic_write(&OsFs, &blocked, b"x").unwrap_err();
        assert!(why.contains("blocked"), "{why}");
        assert_eq!(fs::read_dir(&r.prefix).unwrap().count(), 1);
    }

    #[test]
    fn a_power_cut_empties_neither_the_copy_the_journal_nor_the_new_file() {
        use nvbase_files::{MemFs, Op};
        let (ini, dir) = (Path::new("/p/game.ini"), Path::new("/i/run"));
        let fs = MemFs::new().file_bytes(ini, "old").dir(dir);
        let journal = Journal {
            schema: 1,
            entries: vec![Entry {
                path: "/p/game.ini".into(),
                before: Before::File("0.bak".into()),
            }],
        };
        keep(&fs, ini, &dir.join("0.bak")).unwrap();
        write_journal(&fs, dir, &journal).unwrap();
        assert_eq!(fs.log().last().unwrap(), &(Op::SyncDir, dir.into()));
        atomic_write(&fs, ini, b"new").unwrap();
        let after = fs.power_cut();
        assert_eq!(after.content(dir.join("0.bak")).unwrap(), b"old");
        assert_eq!(after.content(ini).unwrap(), b"new");
        let text = after.content(dir.join("journal.json")).unwrap();
        let read: Journal = serde_json::from_slice(&text).unwrap();
        assert_eq!(read.entries.len(), 1);
        // The folder of the change is flushed before the way back is given up.
        drop_journal(&fs, &journal.entries, dir);
        let end = fs.log().split_off(fs.log().len() - 5);
        let first = [
            (Op::SyncDir, "/p".into()),
            // The journal goes before its copies: when the program is stopped in between, nothing is left to put back.
            (Op::RemoveFile, dir.join("journal.json")),
            (Op::SyncDir, dir.into()),
        ];
        assert_eq!(end[..3], first);
        assert_eq!(fs.paths(), [ini]);
    }

    #[test]
    fn a_read_only_file_is_replaced_and_put_back_read_only() {
        let r = roots();
        let ini = r.prefix.join("game.ini");
        fs::write(&ini, b"old").unwrap();
        let open = fs::metadata(&ini).unwrap().permissions();
        let mut closed = open.clone();
        closed.set_readonly(true);
        fs::set_permissions(&ini, closed).unwrap();
        let mut txn = begin(&r, false);
        txn.write(&ini, b"new", "w").unwrap();
        assert_eq!(fs::read(&ini).unwrap(), b"new");
        txn.rollback().unwrap();
        assert_eq!(fs::read(&ini).unwrap(), b"old");
        assert!(fs::metadata(&ini).unwrap().permissions().readonly());
        fs::set_permissions(&ini, open).unwrap();
    }

    #[test]
    fn a_run_that_crashed_is_put_back_by_recover_newest_journal_first() {
        let r = roots();
        let file = r.prefix.join("f.txt");
        fs::write(&file, b"original").unwrap();
        let mut txn = begin(&r, false);
        txn.write(&file, b"half way", "w").unwrap();
        txn.write(&r.prefix.join("new.txt"), b"x", "w").unwrap();
        // The process stops here: no commit, no rollback. The next run recovers.
        std::mem::forget(txn);
        assert_eq!(recover_all(&r), Ok(1));
        assert_eq!(fs::read(&file).unwrap(), b"original");
        assert!(!r.prefix.join("new.txt").exists());
        assert!(!journal_dir(&r).exists());
        assert_eq!(recover_all(&r), Ok(0), "nothing left to restore");
    }

    /// Leaves the journal of a run that was cut off, with `entries` and one copy `0.bak`.
    fn cut_off(r: &Roots, id: &str, entries: Vec<Entry>) -> PathBuf {
        let run = journal_dir(r).join(id);
        write_file(&run, "0.bak", b"copy");
        let journal = Journal { schema: 1, entries };
        let text = serde_json::to_string(&journal).unwrap();
        write_file(&run, "journal.json", text.as_bytes());
        run
    }

    fn entry(path: &Path, before: Before) -> Entry {
        Entry {
            path: path.display().to_string(),
            before,
        }
    }

    #[test]
    fn a_journal_that_names_a_place_elsewhere_changes_nothing_and_is_kept() {
        let r = roots();
        let above = r.instance.parent().unwrap();
        let outside = above.join("elsewhere.txt");
        let mine = r.prefix.join("mine.txt");
        fs::write(&outside, b"theirs").unwrap();
        fs::write(&mine, b"half way").unwrap();
        let sneaky = r.prefix.join("../elsewhere.txt");
        let copy = || Before::File("0.bak".to_owned());
        for bad in [
            entry(&outside, copy()),
            entry(&outside, Before::Absent),
            entry(&outside, Before::Link("/".to_owned())),
            entry(&above.join("new"), Before::EmptyDir),
            entry(&sneaky, Before::Absent),
            // The copy itself must be one of this run.
            entry(&mine, Before::File("../../../../elsewhere.txt".to_owned())),
            entry(&mine, Before::File(outside.display().to_string())),
        ] {
            // The entries that are undone first are fine, in a newer journal and in this one.
            let newer = cut_off(&r, "0002-1", vec![entry(&mine, copy())]);
            let named = match &bad.before {
                Before::File(name) if name != "0.bak" => name.clone(),
                _ => bad.path.clone(),
            };
            let run = cut_off(&r, "0001-1", vec![bad, entry(&mine, copy())]);
            let why = recover_all(&r).unwrap_err();
            assert!(why.contains(&named), "{why}");
            assert!(why.contains("nothing was restored"), "{why}");
            assert_eq!(fs::read(&outside).unwrap(), b"theirs");
            assert_eq!(fs::read(&mine).unwrap(), b"half way");
            assert!(!above.join("new").exists());
            assert!(run.join("0.bak").is_file() && newer.join("0.bak").is_file());
        }
    }

    #[test]
    fn a_run_is_put_back_when_the_instance_is_named_another_way() {
        let r = roots();
        let file = r.instance.join("f.txt");
        fs::write(&file, b"half way").unwrap();
        // The folder above the Instance with a step that leads nowhere, as in `--instance ./inst`.
        let spelled = r.instance.parent().unwrap().join(".").join("inst");
        cut_off(
            &r,
            "1",
            vec![entry(&file, Before::File("0.bak".to_owned()))],
        );
        let named = [spelled, r.prefix.clone()];
        assert_eq!(recover(&r.instance, &named), Ok(1));
        assert_eq!(fs::read(&file).unwrap(), b"copy");
    }

    #[cfg(unix)]
    #[test]
    fn a_run_is_put_back_through_a_link_to_the_instance() {
        let r = roots();
        let file = r.instance.join("f.txt");
        fs::write(&file, b"half way").unwrap();
        let link = r.instance.parent().unwrap().join("link");
        std::os::unix::fs::symlink(&r.instance, &link).unwrap();
        cut_off(
            &r,
            "1",
            vec![entry(&file, Before::File("0.bak".to_owned()))],
        );
        assert_eq!(recover(&link, &[link.clone(), r.prefix.clone()]), Ok(1));
        assert_eq!(fs::read(&file).unwrap(), b"copy");
    }

    #[test]
    fn a_run_that_stopped_before_its_journal_is_dropped_without_counting() {
        let r = roots();
        write_file(&journal_dir(&r), "0002/other.txt", b"x");
        assert_eq!(recover_all(&r), Ok(0));
        assert!(!journal_dir(&r).exists());
    }

    #[test]
    fn a_damaged_journal_is_an_error_that_keeps_the_copies_of_the_old_files() {
        // Text that is no journal, and the empty file that a power cut can leave.
        for damage in [&b"not json"[..], &b""[..]] {
            let r = roots();
            let file = r.prefix.join("f.txt");
            fs::write(&file, b"original").unwrap();
            let mut txn = begin(&r, false);
            txn.write(&file, b"half way", "w").unwrap();
            std::mem::forget(txn);
            let run = journal_dir(&r).join("id-1");
            fs::write(run.join("journal.json"), damage).unwrap();
            for _ in 0..2 {
                let why = recover_all(&r).unwrap_err();
                assert!(why.contains("journal.json"), "{why}");
                assert_eq!(fs::read(run.join("0000-f.txt.bak")).unwrap(), b"original");
            }
            assert_eq!(fs::read(&file).unwrap(), b"half way");
            // The player copies the file back and deletes the folder, as the message says.
            fs::remove_dir_all(&run).unwrap();
            assert_eq!(recover_all(&r), Ok(0));
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_journal_that_is_a_link_to_nothing_is_not_taken_for_a_run_that_did_nothing() {
        let r = roots();
        let file = r.prefix.join("f.txt");
        fs::write(&file, b"original").unwrap();
        let mut txn = begin(&r, false);
        txn.write(&file, b"half way", "w").unwrap();
        std::mem::forget(txn);
        let run = journal_dir(&r).join("id-1");
        fs::remove_file(run.join("journal.json")).unwrap();
        std::os::unix::fs::symlink("gone", run.join("journal.json")).unwrap();
        assert!(recover_all(&r).is_err());
        assert_eq!(fs::read(run.join("0000-f.txt.bak")).unwrap(), b"original");
    }

    #[test]
    fn a_journal_whose_before_image_is_gone_is_an_error_naming_the_image() {
        let r = roots();
        let file = r.prefix.join("f.txt");
        fs::write(&file, b"original").unwrap();
        let mut txn = begin(&r, false);
        txn.write(&file, b"new", "w").unwrap();
        let image = journal_dir(&r).join("id-1/0000-f.txt.bak");
        fs::remove_file(&image).unwrap();
        let why = txn.rollback().unwrap_err();
        assert!(why.contains("0000-f.txt.bak"), "{why}");
    }

    #[test]
    fn a_new_folder_is_not_made_above_the_roots() {
        let r = roots();
        let mut txn = begin(&r, false);
        txn.make_dir(&r.prefix.join("a/b")).unwrap();
        let made: Vec<_> = txn.actions.iter().map(|a| a.path.clone()).collect();
        assert_eq!(
            made,
            [
                r.prefix.join("a").display().to_string(),
                r.prefix.join("a/b").display().to_string()
            ]
        );
        txn.make_dir(&r.prefix.join("a/b")).unwrap();
        assert_eq!(
            txn.actions.len(),
            2,
            "a folder that is there is not made again"
        );
    }

    #[test]
    fn a_before_state_survives_a_round_trip_through_json() {
        for before in [
            Before::Absent,
            Before::File("0001.bak".to_owned()),
            Before::Link("/t".to_owned()),
            Before::EmptyDir,
            Before::MadeDir,
        ] {
            let text = serde_json::to_string(&before).unwrap();
            assert_eq!(serde_json::from_str::<Before>(&text).unwrap(), before);
        }
        assert_eq!(
            serde_json::to_string(&Before::EmptyDir).unwrap(),
            r#"{"kind":"empty-dir"}"#
        );
    }

    #[test]
    fn a_step_in_a_real_run_passes_when_nothing_asks_it_to_stop() {
        let r = roots();
        assert!(begin(&r, false).step("place").is_ok());
    }

    #[test]
    fn reading_a_file_that_is_too_large_is_an_error_naming_it() {
        let r = roots();
        let big = r.prefix.join("big.txt");
        fs::write(&big, vec![b'a'; 17 * 1024 * 1024]).unwrap();
        let why = begin(&r, false).read(&big).unwrap_err();
        assert!(why.contains("big.txt"), "{why}");
    }
}
