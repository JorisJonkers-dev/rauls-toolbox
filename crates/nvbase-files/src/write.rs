// SPDX-License-Identifier: GPL-3.0-only

//! Writing a file so that a reader sees the old content or the new, never half of either.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::system::{FileSystem, Kind};

/// How [`Atomic::write`] writes. The default writes to a new temporary file next to the target, flushes it, and
/// renames it over the target. The new file has the permissions of the file it replaces; a read-only file is refused. A
/// link at the path is replaced by a file, and what it pointed to is not touched. Temporary files that a program left in the
/// folder when it was killed are removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Atomic {
    private: bool,
    sync: Sync,
    backup: Option<String>,
    skip_unchanged: bool,
    over_read_only: bool,
}

/// What is flushed to the disk.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Sync {
    Nothing,
    #[default]
    File,
    FileAndFolder,
}

/// Why a write failed.
#[derive(Debug)]
pub struct WriteError {
    op: &'static str,
    path: PathBuf,
    source: io::Error,
}

impl WriteError {
    /// What was being done: `"read"`, `"create folder"`, `"replace"` (the file is read-only), `"write"`, `"back up"`,
    /// `"rename"`, `"sync folder"`, `"copy"` or `"remove"` (the last two by [`crate::move_to`] only).
    #[must_use]
    pub fn op(&self) -> &'static str {
        self.op
    }

    /// The path the failing step worked on.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// What the system said.
    #[must_use]
    pub fn io(&self) -> &io::Error {
        &self.source
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.source)
    }
}

impl std::error::Error for WriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

pub(crate) fn fail(op: &'static str, path: &Path, source: io::Error) -> WriteError {
    WriteError {
        op,
        path: path.to_path_buf(),
        source,
    }
}

impl Atomic {
    /// The default way: flushed, not private, no backup, always written.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The file is readable and writable by its owner only from the moment it exists (a key, a token), whatever the
    /// permissions of the file it replaces.
    #[must_use]
    pub fn private(mut self) -> Self {
        self.private = true;
        self
    }

    /// Does not flush the file to the disk before the rename: faster, and a crash may leave the new file empty.
    #[must_use]
    pub fn unsynced(mut self) -> Self {
        self.sync = Sync::Nothing;
        self
    }

    /// Flushes the folder after the rename, so that the rename survives a crash.
    #[must_use]
    pub fn sync_dir(mut self) -> Self {
        self.sync = Sync::FileAndFolder;
        self
    }

    /// Keeps the content the file had, in a file with `suffix` added to the name (`.bak`) and the same permissions,
    /// replacing the previous backup. A file that did not exist has nothing to keep.
    #[must_use]
    pub fn backup(mut self, suffix: &str) -> Self {
        self.backup = Some(suffix.to_owned());
        self
    }

    /// Writes nothing when the file already holds exactly these bytes.
    #[must_use]
    pub fn skip_unchanged(mut self) -> Self {
        self.skip_unchanged = true;
        self
    }

    /// Replaces a read-only file too, and the new file is read-only again: for a file that has to hold what someone chose
    /// elsewhere, and that a player marks so that a program does not change it.
    #[must_use]
    pub fn over_read_only(mut self) -> Self {
        self.over_read_only = true;
        self
    }

    /// Writes `bytes` to `path`, making its folder if needed. Returns whether it wrote: `false` only with
    /// [`Atomic::skip_unchanged`] when the file already held the bytes.
    ///
    /// On a failure no temporary file is left, and `path` and its backup hold what they held before. Only `"sync folder"`
    /// is different: `path` then holds the new content, but a power cut may still bring the old back.
    ///
    /// # Errors
    /// [`WriteError`], naming the step and the path.
    pub fn write(
        &self,
        fs: &dyn FileSystem,
        path: &Path,
        bytes: &[u8],
    ) -> Result<bool, WriteError> {
        if self.skip_unchanged && fs.read(path).is_ok_and(|old| old == bytes) {
            return Ok(false);
        }
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
        if let Some(parent) = parent {
            fs.create_dir_all(parent)
                .map_err(|e| fail("create folder", parent, e))?;
            fs.clear_leftovers(parent);
        }
        if !self.over_read_only {
            writable(fs, path)?;
        }
        let backup = self.old_content(fs, path)?;
        // The new content is on the disk before the backup is touched: a write that a full disk stops costs neither.
        let temp = self.beside(fs, path, bytes, path)?;
        if let Some((name, old)) = backup {
            let previous = self.renew(fs, &name, &old, path).map_err(|e| {
                let _ = fs.remove_file(&temp);
                fail("back up", &name, e.source)
            })?;
            let swapped = swap(fs, &temp, path);
            // The previous backup goes when it is not needed any more, and comes back when the file stays as it was.
            let _ = match (&swapped, &previous) {
                (Ok(()), Some(previous)) => fs.remove_file(previous),
                (Ok(()), None) => Ok(()),
                (Err(_), Some(previous)) => fs.rename(previous, &name),
                (Err(_), None) => fs.remove_file(&name),
            };
            swapped?;
        } else {
            swap(fs, &temp, path)?;
        }
        if self.sync == Sync::FileAndFolder {
            fs.sync_name(path)
                .map_err(|e| fail("sync folder", parent.unwrap_or(path), e))?;
        }
        Ok(true)
    }

    /// The path of the backup and what goes into it; `None` when no backup is wanted or there is no file yet.
    fn old_content(
        &self,
        fs: &dyn FileSystem,
        path: &Path,
    ) -> Result<Option<(PathBuf, Vec<u8>)>, WriteError> {
        let Some(suffix) = &self.backup else {
            return Ok(None);
        };
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        let name = PathBuf::from(name);
        match fs.read(path) {
            Ok(old) => {
                writable(fs, &name).map_err(|e| fail("back up", &name, e.source))?;
                Ok(Some((name, old)))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(fail("read", path, e)),
        }
    }

    /// Puts a backup that holds `old` at `name`, and returns the path that the previous one was moved to, if there was one.
    fn renew(
        &self,
        fs: &dyn FileSystem,
        name: &Path,
        old: &[u8],
        like: &Path,
    ) -> Result<Option<PathBuf>, WriteError> {
        let copy = self.beside(fs, name, old, like)?;
        // A folder stays where it is, and then the backup cannot take its name.
        let there = fs.lstat(name).is_ok_and(|m| m.kind != Kind::Dir);
        let previous = there.then(|| temporary(name, &fs.unique()));
        if let Some(previous) = &previous {
            fs.rename(name, previous).map_err(|e| {
                let _ = fs.remove_file(&copy);
                fail("rename", name, e)
            })?;
        }
        swap(fs, &copy, name).inspect_err(|_| {
            if let Some(previous) = &previous {
                let _ = fs.rename(previous, name);
            }
        })?;
        Ok(previous)
    }

    /// Writes `bytes` to a temporary file next to `path` and returns its path. It has the permissions of the file `like`,
    /// if there is one.
    fn beside(
        &self,
        fs: &dyn FileSystem,
        path: &Path,
        bytes: &[u8],
        like: &Path,
    ) -> Result<PathBuf, WriteError> {
        let temp = temporary(path, &fs.unique());
        // Until the file has the permissions that it is to keep, it is closed to everyone else.
        let known = !self.private && fs.stat(like).is_ok_and(|m| m.kind == Kind::File);
        let private = self.private || known;
        fs.create_new(&temp, bytes, private, self.sync != Sync::Nothing)
            .map_err(|e| fail("write", &temp, e))?;
        if known {
            // A file system that keeps no permissions says no here. The file then stays closed, which is the safe side.
            let _ = fs.copy_permissions(like, &temp);
        }
        Ok(temp)
    }
}

/// The most bytes that every system takes for one name.
const LONGEST_NAME: usize = 255;

/// The path of the temporary file for `path`: the name of the file and `.{unique}.tmp`. A name that is too long with
/// that added loses its end, so that every name that can be written can be written this way.
pub(crate) fn temporary(path: &Path, unique: &str) -> PathBuf {
    let ending = format!(".{unique}.tmp");
    let room = LONGEST_NAME.saturating_sub(ending.len());
    let mut name = path.file_name().unwrap_or_default().to_owned();
    if name.len() > room {
        let text = name.to_string_lossy();
        let cut = text[..text.floor_char_boundary(room)].into();
        name = cut;
    }
    name.push(ending);
    path.with_file_name(name)
}

/// Puts the temporary file `temp` in the place of `path`, or removes it.
fn swap(fs: &dyn FileSystem, temp: &Path, path: &Path) -> Result<(), WriteError> {
    fs.rename(temp, path).map_err(|e| {
        let _ = fs.remove_file(temp);
        fail("rename", path, e)
    })
}

/// Refuses a file that is read-only: someone made it so to keep it as it is. A rename would replace it all the same.
fn writable(fs: &dyn FileSystem, path: &Path) -> Result<(), WriteError> {
    if fs
        .stat(path)
        .is_ok_and(|m| m.kind == Kind::File && m.read_only)
    {
        let why = io::Error::new(io::ErrorKind::PermissionDenied, "the file is read-only");
        return Err(fail("replace", path, why));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MemFs, Op};
    use std::io::ErrorKind;

    fn names(fs: &MemFs) -> Vec<String> {
        fs.paths()
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_new_file_is_written_and_no_temporary_file_is_left() {
        let fs = MemFs::new();
        let wrote = Atomic::new()
            .write(&fs, Path::new("/d/state.json"), b"{}")
            .unwrap();
        assert!(wrote);
        assert_eq!(fs.content("/d/state.json").unwrap(), b"{}");
        assert_eq!(names(&fs), ["/d/state.json"]);
    }

    #[test]
    fn an_existing_file_is_replaced_whole() {
        let fs = MemFs::new().file_bytes("/d/state.json", "old content");
        Atomic::new()
            .write(&fs, Path::new("/d/state.json"), b"new")
            .unwrap();
        assert_eq!(fs.content("/d/state.json").unwrap(), b"new");
    }

    #[test]
    fn the_steps_run_in_order_and_the_temporary_name_is_unique() {
        let fs = MemFs::new();
        Atomic::new().write(&fs, Path::new("/d/a"), b"1").unwrap();
        Atomic::new().write(&fs, Path::new("/d/a"), b"2").unwrap();
        let log = fs.log();
        let ops: Vec<Op> = log.iter().map(|(op, _)| *op).collect();
        assert_eq!(
            ops,
            [
                Op::CreateDirAll,
                Op::CreateNew,
                Op::Rename,
                Op::CreateDirAll,
                Op::CreateNew,
                Op::CopyPermissions,
                Op::Rename
            ]
        );
        assert_ne!(log[1].1, log[4].1);
        assert_eq!(log[1].1, Path::new("/d/a.1.tmp"));
    }

    #[test]
    fn a_path_with_no_folder_part_makes_no_folder() {
        let fs = MemFs::new();
        Atomic::new()
            .write(&fs, Path::new("state.json"), b"x")
            .unwrap();
        assert!(fs.log().iter().all(|(op, _)| *op != Op::CreateDirAll));
        assert_eq!(fs.content("state.json").unwrap(), b"x");
    }

    #[test]
    fn a_private_file_is_private_from_the_start() {
        let fs = MemFs::new();
        Atomic::new()
            .private()
            .write(&fs, Path::new("/d/key"), b"k")
            .unwrap();
        assert!(fs.is_private("/d/key"));
        Atomic::new()
            .write(&fs, Path::new("/d/other"), b"k")
            .unwrap();
        assert!(!fs.is_private("/d/other"));
    }

    #[test]
    fn a_new_file_is_closed_until_it_has_the_permissions_it_keeps() {
        let old = |mode| {
            let fs = MemFs::new().file_bytes("/d/a", "old").mode("/d/a", mode);
            Atomic::new()
                .backup(".bak")
                .write(&fs, Path::new("/d/a"), b"new")
                .unwrap();
            (fs.mode_of("/d/a"), fs.mode_of("/d/a.bak"))
        };
        assert_eq!(old(0o640), (Some(0o640), Some(0o640)));
        assert_eq!(old(0o600), (Some(0o600), Some(0o600)));
        // Where permissions cannot be set, the file is not open to more people than before.
        let fs = MemFs::new()
            .file_bytes("/d/a", "old")
            .fail(Op::CopyPermissions, "/d/a.1.tmp");
        Atomic::new().write(&fs, Path::new("/d/a"), b"new").unwrap();
        assert_eq!(fs.mode_of("/d/a"), Some(0o600));
        assert_eq!(fs.mode_of("/d/none"), None);
    }

    #[test]
    fn a_full_disk_keeps_the_file_and_its_backup() {
        // Room for the copy of the old content, for the new content, or for neither: never for both.
        for room in [0, 3, 7, 9] {
            let fs = MemFs::new()
                .file_bytes("/d/a", "now")
                .file_bytes("/d/a.bak", "before")
                .sized(3 + 6 + room);
            let err = Atomic::new()
                .backup(".bak")
                .write(&fs, Path::new("/d/a"), b"content")
                .unwrap_err();
            assert_eq!(err.io().kind(), ErrorKind::StorageFull, "{room}");
            assert_eq!(fs.content("/d/a").unwrap(), b"now", "{room}");
            assert_eq!(fs.content("/d/a.bak").unwrap(), b"before", "{room}");
            assert_eq!(names(&fs), ["/d/a", "/d/a.bak"], "{room}");
        }
    }

    #[test]
    fn a_long_name_is_cut_between_characters() {
        let temp = |name: &str| {
            let temp = temporary(&Path::new("/d").join(name), "12-3-4");
            assert_eq!(temp.parent(), Some(Path::new("/d")));
            temp.file_name().unwrap().to_str().unwrap().to_owned()
        };
        assert_eq!(temp("a.txt"), "a.txt.12-3-4.tmp");
        // `.12-3-4.tmp` is 11 bytes, which leaves 244.
        assert_eq!(temp(&"a".repeat(244)).len(), 255);
        assert_eq!(temp(&"a".repeat(255)), temp(&"a".repeat(244)));
        // Two bytes a letter: 244 bytes are 122 letters, and one byte before them leaves room for 121.
        let letters = "\u{e9}".repeat(127);
        assert_eq!(
            temp(&letters),
            format!("{}.12-3-4.tmp", "\u{e9}".repeat(122))
        );
        let shifted = format!("a{letters}");
        assert_eq!(
            temp(&shifted),
            format!("a{}.12-3-4.tmp", "\u{e9}".repeat(121))
        );
    }

    #[test]
    fn a_read_only_backup_stops_the_write() {
        let fs = MemFs::new()
            .file_bytes("/d/a", "v2")
            .file_bytes("/d/a.bak", "v1")
            .mode("/d/a.bak", 0o444);
        let err = Atomic::new()
            .backup(".bak")
            .write(&fs, Path::new("/d/a"), b"v3")
            .unwrap_err();
        assert_eq!((err.op(), err.path()), ("back up", Path::new("/d/a.bak")));
        assert_eq!(fs.content("/d/a").unwrap(), b"v2");
        assert_eq!(fs.content("/d/a.bak").unwrap(), b"v1");
    }

    #[test]
    fn a_read_only_file_is_replaced_when_asked_and_stays_read_only() {
        let fs = MemFs::new().file_bytes("/d/a", "old").mode("/d/a", 0o444);
        assert!(Atomic::new().write(&fs, Path::new("/d/a"), b"new").is_err());
        let how = Atomic::new().over_read_only();
        how.write(&fs, Path::new("/d/a"), b"new").unwrap();
        assert_eq!(fs.content("/d/a").unwrap(), b"new");
        assert_eq!(fs.mode_of("/d/a"), Some(0o444));
    }

    #[test]
    fn a_backup_keeps_the_previous_content_and_replaces_the_previous_backup() {
        let fs = MemFs::new().file_bytes("/d/a.ini", "v1");
        let how = Atomic::new().backup(".bak");
        how.write(&fs, Path::new("/d/a.ini"), b"v2").unwrap();
        assert_eq!(fs.content("/d/a.ini.bak").unwrap(), b"v1");
        how.write(&fs, Path::new("/d/a.ini"), b"v3").unwrap();
        assert_eq!(fs.content("/d/a.ini.bak").unwrap(), b"v2");
        assert_eq!(fs.content("/d/a.ini").unwrap(), b"v3");
        assert_eq!(names(&fs), ["/d/a.ini", "/d/a.ini.bak"]);
    }

    #[test]
    fn a_file_that_did_not_exist_has_no_backup() {
        let fs = MemFs::new();
        Atomic::new()
            .backup(".bak")
            .write(&fs, Path::new("/d/a"), b"x")
            .unwrap();
        assert_eq!(names(&fs), ["/d/a"]);
    }

    #[test]
    fn a_backup_that_cannot_be_written_stops_the_write_and_keeps_the_file() {
        let fs = MemFs::new()
            .file_bytes("/d/a", "old")
            .fail(Op::Rename, "/d/a.bak");
        let err = Atomic::new()
            .backup(".bak")
            .write(&fs, Path::new("/d/a"), b"new")
            .unwrap_err();
        assert_eq!(err.op(), "back up");
        assert_eq!(err.path(), Path::new("/d/a.bak"));
        assert_eq!(fs.content("/d/a").unwrap(), b"old");
        assert_eq!(names(&fs), ["/d/a"]);
    }

    #[test]
    fn a_target_that_cannot_be_read_for_the_backup_stops_the_write() {
        let fs = MemFs::new()
            .file_bytes("/d/a", "old")
            .fail(Op::Read, "/d/a");
        let err = Atomic::new()
            .backup(".bak")
            .write(&fs, Path::new("/d/a"), b"new")
            .unwrap_err();
        assert_eq!(err.op(), "read");
        assert_eq!(fs.content("/d/a").unwrap(), b"old");
    }

    #[test]
    fn skip_unchanged_writes_nothing_when_the_bytes_are_the_same() {
        let fs = MemFs::new().file_bytes("/d/a", "same");
        let how = Atomic::new().skip_unchanged();
        assert!(!how.write(&fs, Path::new("/d/a"), b"same").unwrap());
        assert!(fs.log().iter().all(|(op, _)| *op != Op::CreateNew));
        assert!(how.write(&fs, Path::new("/d/a"), b"other").unwrap());
        assert!(how.write(&fs, Path::new("/d/missing"), b"x").unwrap());
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_an_error_naming_it() {
        let fs = MemFs::new().fail(Op::CreateDirAll, "/d");
        let err = Atomic::new()
            .write(&fs, Path::new("/d/a"), b"x")
            .unwrap_err();
        assert_eq!((err.op(), err.path()), ("create folder", Path::new("/d")));
        assert!(err.to_string().starts_with("/d: "));
        assert!(std::error::Error::source(&err).is_some());
        assert_eq!(err.io().kind(), ErrorKind::Other);
    }

    #[test]
    fn a_failed_write_leaves_no_temporary_file() {
        let fs = MemFs::new().fail(Op::CreateNew, "/d/a.1.tmp");
        let err = Atomic::new()
            .write(&fs, Path::new("/d/a"), b"x")
            .unwrap_err();
        assert_eq!(err.op(), "write");
        assert_eq!(names(&fs), Vec::<String>::new());
    }

    #[test]
    fn a_temporary_name_that_is_taken_is_not_removed() {
        let fs = MemFs::new().file_bytes("/d/a.1.tmp", "someone else's");
        let err = Atomic::new()
            .write(&fs, Path::new("/d/a"), b"x")
            .unwrap_err();
        assert_eq!(err.io().kind(), ErrorKind::AlreadyExists);
        assert_eq!(fs.content("/d/a.1.tmp").unwrap(), b"someone else's");
    }

    #[test]
    fn a_failed_rename_removes_the_temporary_file_and_keeps_the_old_content() {
        let fs = MemFs::new()
            .file_bytes("/d/a", "old")
            .fail(Op::Rename, "/d/a");
        let err = Atomic::new()
            .write(&fs, Path::new("/d/a"), b"new")
            .unwrap_err();
        assert_eq!((err.op(), err.path()), ("rename", Path::new("/d/a")));
        assert_eq!(fs.content("/d/a").unwrap(), b"old");
        assert_eq!(names(&fs), ["/d/a"]);
    }

    #[test]
    fn a_failed_rename_leaves_the_previous_backup_too() {
        let write = |fs: &MemFs| {
            let how = Atomic::new().backup(".bak");
            let err = how.write(fs, Path::new("/d/a"), b"new").unwrap_err();
            assert_eq!(err.op(), "rename");
            assert_eq!(fs.content("/d/a").unwrap(), b"old");
        };
        let first = MemFs::new()
            .file_bytes("/d/a", "old")
            .fail(Op::Rename, "/d/a");
        write(&first);
        assert_eq!(names(&first), ["/d/a"]);
        let second = first.file_bytes("/d/a.bak", "before");
        write(&second);
        assert_eq!(second.content("/d/a.bak").unwrap(), b"before");
        assert_eq!(names(&second), ["/d/a", "/d/a.bak"]);
    }

    #[test]
    fn a_folder_in_the_place_of_the_backup_stays() {
        let fs = MemFs::new()
            .file_bytes("/d/a", "old")
            .file_bytes("/d/a.bak/kept", "x");
        let how = Atomic::new().backup(".bak");
        let err = how.write(&fs, Path::new("/d/a"), b"new").unwrap_err();
        assert_eq!(err.op(), "back up");
        assert_eq!(names(&fs), ["/d/a", "/d/a.bak/kept"]);
    }

    #[test]
    fn the_folder_is_flushed_after_the_rename_when_asked() {
        let fs = MemFs::new();
        Atomic::new()
            .sync_dir()
            .write(&fs, Path::new("/d/a"), b"x")
            .unwrap();
        assert_eq!(fs.log().last().unwrap(), &(Op::SyncDir, "/d".into()));
        let plain = MemFs::new();
        Atomic::new()
            .write(&plain, Path::new("/d/a"), b"x")
            .unwrap();
        assert!(plain.log().iter().all(|(op, _)| *op != Op::SyncDir));
        let bare = MemFs::new();
        Atomic::new()
            .sync_dir()
            .write(&bare, Path::new("a"), b"x")
            .unwrap();
        assert!(bare.log().iter().all(|(op, _)| *op != Op::SyncDir));
    }

    #[test]
    fn a_folder_that_cannot_be_flushed_is_an_error() {
        let fs = MemFs::new().fail(Op::SyncDir, "/d");
        let err = Atomic::new()
            .sync_dir()
            .write(&fs, Path::new("/d/a"), b"x")
            .unwrap_err();
        assert_eq!(err.op(), "sync folder");
        assert_eq!(fs.content("/d/a").unwrap(), b"x");
    }

    #[test]
    fn an_unsynced_write_keeps_its_backup_unsynced_too() {
        let fs = MemFs::new().file_bytes("/d/a", "old");
        Atomic::new()
            .unsynced()
            .backup(".bak")
            .write(&fs, Path::new("/d/a"), b"new")
            .unwrap();
        assert_eq!(fs.content("/d/a.bak").unwrap(), b"old");
    }

    #[test]
    fn an_unsynced_write_is_still_complete() {
        let fs = MemFs::new();
        Atomic::new()
            .unsynced()
            .write(&fs, Path::new("/d/a"), b"x")
            .unwrap();
        assert_eq!(fs.content("/d/a").unwrap(), b"x");
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn what_is_written_is_read_back(bytes in prop::collection::vec(any::<u8>(), 0..64)) {
                let fs = MemFs::new();
                Atomic::new().write(&fs, Path::new("/d/f"), &bytes).unwrap();
                prop_assert_eq!(fs.content("/d/f").unwrap(), bytes);
            }

            #[test]
            fn writing_twice_is_the_same_as_writing_once(
                bytes in prop::collection::vec(any::<u8>(), 0..64),
                backup in any::<bool>(),
            ) {
                let how = if backup { Atomic::new().backup(".bak") } else { Atomic::new() };
                let once = MemFs::new();
                how.write(&once, Path::new("/d/f"), &bytes).unwrap();
                let twice = MemFs::new();
                how.write(&twice, Path::new("/d/f"), &bytes).unwrap();
                how.write(&twice, Path::new("/d/f"), &bytes).unwrap();
                prop_assert_eq!(once.content("/d/f"), twice.content("/d/f"));
                // No temporary file is ever left.
                prop_assert!(twice.paths().iter().all(|p| !p.to_string_lossy().ends_with(".tmp")));
            }
        }
    }
}
