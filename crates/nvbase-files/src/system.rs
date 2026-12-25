// SPDX-License-Identifier: GPL-3.0-only

//! The outside world of this crate: what a folder holds and what an entry is.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

/// What an entry is, without following a link unless the call says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A regular file.
    File,
    /// A folder.
    Dir,
    /// A symbolic link.
    Symlink,
    /// Anything else: a socket, a device, a pipe.
    Other,
}

/// One entry of a folder, as [`FileSystem::list`] reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    /// The entry's own name.
    pub name: OsString,
    /// What it is. A link is [`Kind::Symlink`]; it is not followed.
    pub kind: Kind,
    /// Its size in bytes (of the link itself for a link; `0` when the size cannot be read).
    pub len: u64,
}

/// What one path is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meta {
    /// What it is.
    pub kind: Kind,
    /// Its size in bytes.
    pub len: u64,
    /// Whether it is marked so that nobody changes it: no write permission for anyone on Unix, the read-only mark on
    /// Windows (which says nothing about a folder).
    pub read_only: bool,
}

/// Why something of `kind` cannot be read as a file.
pub(crate) fn not_a_file(kind: Kind) -> io::Error {
    match kind {
        Kind::Dir => io::Error::from(io::ErrorKind::IsADirectory),
        _ => io::Error::other("not a file"),
    }
}

/// The questions this crate asks of the disk. Implemented by [`crate::OsFs`] and [`crate::MemFs`].
pub trait FileSystem {
    /// The entries of the folder `dir`, in no particular order. An entry that cannot be read is an
    /// `Err` in the list; the folder itself failing to open is the outer `Err`.
    ///
    /// # Errors
    /// The folder does not exist, is not a folder, or cannot be opened.
    fn list(&self, dir: &Path) -> io::Result<Vec<io::Result<DirEntry>>>;

    /// What `path` is, following links (`std::fs::metadata`).
    ///
    /// # Errors
    /// The path does not exist, or a link on it does not resolve.
    fn stat(&self, path: &Path) -> io::Result<Meta>;

    /// What `path` is, without following a final link (`std::fs::symlink_metadata`).
    ///
    /// # Errors
    /// The path does not exist.
    fn lstat(&self, path: &Path) -> io::Result<Meta>;

    /// The path of the same file or folder with every link on it followed (`std::fs::canonicalize`).
    ///
    /// # Errors
    /// The path does not exist, or a link on it does not resolve.
    fn real_path(&self, path: &Path) -> io::Result<PathBuf>;

    /// The whole content of the file at `path`.
    ///
    /// # Errors
    /// The path does not exist, is not a file, or cannot be read.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;

    /// Makes the folder `dir` and the folders above it that are missing.
    ///
    /// # Errors
    /// A folder cannot be made.
    fn create_dir_all(&self, dir: &Path) -> io::Result<()>;

    /// Makes a new file at `path` holding `bytes` and flushes it to the disk (`sync` is `false`: does not).
    /// With `private` the file is readable and writable by its owner only, from the moment it exists (mode `0600`
    /// on Unix; elsewhere the folder's own rules apply). It never writes through an existing file or link.
    ///
    /// # Errors
    /// The file exists already, or cannot be written. A file that could be written in part only is removed again.
    fn create_new(&self, path: &Path, bytes: &[u8], private: bool, sync: bool) -> io::Result<()>;

    /// Copies the file `from`, links followed, to a new file `to`: the content, the permissions and the time of the last
    /// change. It flushes the new file to the disk (`sync` is `false`: does not). A file system that keeps no permissions
    /// leaves the new file closed to everyone but its owner.
    ///
    /// # Errors
    /// `to` exists already, or `from` is not a file or cannot be read, or the new file cannot be written. A file that could
    /// be written in part only is removed again.
    fn copy_new(&self, from: &Path, to: &Path, sync: bool) -> io::Result<()>;

    /// Gives the file `to` the permissions of `from`, links followed: the mode on Unix, the read-only mark on Windows.
    ///
    /// # Errors
    /// One of them does not exist, or the file system keeps no permissions.
    fn copy_permissions(&self, from: &Path, to: &Path) -> io::Result<()>;

    /// Moves `from` to `to`, replacing `to` in one step.
    ///
    /// # Errors
    /// The move failed.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;

    /// Removes the file or link at `path`, also a link to a folder. What a link points to stays.
    ///
    /// # Errors
    /// The path does not exist, or cannot be removed.
    fn remove_file(&self, path: &Path) -> io::Result<()>;

    /// Flushes the files `paths`, which are not read-only, to the disk: many at a time, which is several times faster than
    /// one by one when they are small.
    ///
    /// # Errors
    /// A file cannot be flushed. The others may or may not be.
    fn sync_files(&self, paths: &[PathBuf]) -> io::Result<()>;

    /// Flushes the folder `dir` itself, so a rename in it survives a crash. A system that cannot do it
    /// (Windows) answers `Ok`.
    ///
    /// # Errors
    /// The folder cannot be flushed.
    fn sync_dir(&self, dir: &Path) -> io::Result<()>;

    /// Makes the name of `path` last, after it was made or renamed: flushes the folder that it is in. Windows cannot do
    /// that; there it flushes the file itself once more, or one file in the folder `path`, and with it the names that
    /// were changed before. It matters when the next step is on another drive, which writes on its own.
    ///
    /// # Errors
    /// The folder or the file cannot be flushed.
    fn sync_name(&self, path: &Path) -> io::Result<()> {
        match path.parent().filter(|p| !p.as_os_str().is_empty()) {
            Some(folder) => self.sync_dir(folder),
            None => Ok(()),
        }
    }

    /// Removes the empty folder `path`.
    ///
    /// # Errors
    /// The folder does not exist, is not a folder, or holds something.
    fn remove_dir(&self, path: &Path) -> io::Result<()>;

    /// At most the first `max` bytes of the file `path`. The default reads the whole file and cuts it; a system
    /// that can read less does.
    ///
    /// # Errors
    /// The file does not exist or cannot be read.
    fn read_prefix(&self, path: &Path, max: u64) -> io::Result<Vec<u8>> {
        let mut bytes = self.read(path)?;
        bytes.truncate(usize::try_from(max).unwrap_or(usize::MAX));
        Ok(bytes)
    }

    /// Removes the temporary files in the folder `dir` that a program left when it was killed: [`crate::Atomic`] calls it
    /// before a write. A file of a program that may still run stays, and a file that cannot be removed is no error.
    fn clear_leftovers(&self, dir: &Path);

    /// A name part that no other call of this process, and no other process, gets: for temporary files.
    fn unique(&self) -> String;
}

impl<T: FileSystem + ?Sized> FileSystem for &T {
    fn list(&self, dir: &Path) -> io::Result<Vec<io::Result<DirEntry>>> {
        (**self).list(dir)
    }

    fn stat(&self, path: &Path) -> io::Result<Meta> {
        (**self).stat(path)
    }

    fn lstat(&self, path: &Path) -> io::Result<Meta> {
        (**self).lstat(path)
    }

    fn real_path(&self, path: &Path) -> io::Result<PathBuf> {
        (**self).real_path(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        (**self).read(path)
    }

    fn create_dir_all(&self, dir: &Path) -> io::Result<()> {
        (**self).create_dir_all(dir)
    }

    fn create_new(&self, path: &Path, bytes: &[u8], private: bool, sync: bool) -> io::Result<()> {
        (**self).create_new(path, bytes, private, sync)
    }

    fn copy_new(&self, from: &Path, to: &Path, sync: bool) -> io::Result<()> {
        (**self).copy_new(from, to, sync)
    }

    fn copy_permissions(&self, from: &Path, to: &Path) -> io::Result<()> {
        (**self).copy_permissions(from, to)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        (**self).rename(from, to)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        (**self).remove_file(path)
    }

    fn sync_files(&self, paths: &[PathBuf]) -> io::Result<()> {
        (**self).sync_files(paths)
    }

    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        (**self).sync_dir(dir)
    }

    fn sync_name(&self, path: &Path) -> io::Result<()> {
        (**self).sync_name(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        (**self).remove_dir(path)
    }

    fn read_prefix(&self, path: &Path, max: u64) -> io::Result<Vec<u8>> {
        (**self).read_prefix(path, max)
    }

    fn clear_leftovers(&self, dir: &Path) {
        (**self).clear_leftovers(dir);
    }

    fn unique(&self) -> String {
        (**self).unique()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MemFs;

    #[test]
    fn a_reference_to_a_file_system_is_a_file_system() {
        let fs = MemFs::new().file_bytes("/r/a", "abc").dir("/r/d");
        let by_ref = &fs;
        assert_eq!(by_ref.list(Path::new("/r")).unwrap().len(), 2);
        assert_eq!(by_ref.stat(Path::new("/r/a")).unwrap().len, 3);
        assert_eq!(by_ref.lstat(Path::new("/r/d")).unwrap().kind, Kind::Dir);
        assert_eq!(by_ref.read(Path::new("/r/a")).unwrap(), b"abc");
        assert_eq!(
            by_ref.real_path(Path::new("/r/a")).unwrap(),
            Path::new("/r/a")
        );
        by_ref.create_dir_all(Path::new("/r/e")).unwrap();
        by_ref
            .create_new(Path::new("/r/n"), b"n", false, true)
            .unwrap();
        let left = Path::new("/r/a.4242-1-1.tmp");
        by_ref.create_new(left, b"", false, false).unwrap();
        by_ref.clear_leftovers(Path::new("/r"));
        assert!(by_ref.lstat(left).is_err());
        by_ref
            .copy_permissions(Path::new("/r/a"), Path::new("/r/n"))
            .unwrap();
        by_ref
            .copy_new(Path::new("/r/a"), Path::new("/r/c"), true)
            .unwrap();
        assert_eq!(fs.content("/r/c").unwrap(), b"abc");
        by_ref.rename(Path::new("/r/n"), Path::new("/r/m")).unwrap();
        by_ref.remove_file(Path::new("/r/m")).unwrap();
        by_ref.sync_files(&["/r/a".into()]).unwrap();
        by_ref.sync_dir(Path::new("/r")).unwrap();
        by_ref.sync_name(Path::new("/r/a")).unwrap();
        assert_ne!(by_ref.unique(), by_ref.unique());
        let dynamic: &dyn FileSystem = &fs;
        assert_eq!(dynamic.read(Path::new("/r/a")).unwrap(), b"abc");
    }
}
