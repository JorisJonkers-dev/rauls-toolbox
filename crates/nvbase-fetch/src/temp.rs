// SPDX-License-Identifier: GPL-3.0-only

//! The file that a download goes into.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use nvbase_digest::{Sha256, Sha256Hasher};

use crate::request::ResumePoint;

/// A file on its way. It has a name of its own until it is accepted, and removes itself unless it is accepted or kept.
#[derive(Debug)]
pub struct TempFile {
    path: PathBuf,
    /// Gone once the file is accepted or kept.
    file: Option<File>,
    bytes: u64,
    hasher: Sha256Hasher,
    /// What the server knows the file by that these bytes belong to.
    validator: Option<String>,
}

/// What a file has to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    /// The file with this digest and no other.
    Sha256(Sha256),
    /// Nobody pinned a digest. The caller has looked into the file, or says to the user that it was not checked.
    NotPinned,
}

/// Why a file did not get its real name.
#[derive(Debug)]
pub enum NotAccepted {
    /// It is another file than the one that was expected.
    Mismatch {
        /// The digest that was expected.
        expected: Sha256,
        /// The digest it has.
        found: Sha256,
    },
    /// It could not be written or moved.
    Io(io::Error),
}

impl fmt::Display for NotAccepted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mismatch { expected, found } => {
                write!(
                    f,
                    "the file has the digest {found}, but {expected} was expected"
                )
            }
            Self::Io(error) => write!(f, "the file could not be put in its place: {error}"),
        }
    }
}

impl std::error::Error for NotAccepted {}

impl TempFile {
    /// An empty file at `path`. What an earlier try left there is thrown away. Use a path in the folder where the file
    /// will go, because a file cannot be moved to another disk in one step.
    ///
    /// # Errors
    ///
    /// Returns the error of the file system.
    pub fn create(path: &Path) -> io::Result<Self> {
        Ok(Self {
            path: path.to_owned(),
            file: Some(File::create(path)?),
            bytes: 0,
            hasher: Sha256Hasher::new(),
            validator: None,
        })
    }

    /// An empty file in `folder` that no other download has. Its name starts with `name` and ends with `ending`.
    ///
    /// # Errors
    ///
    /// Returns the error of the file system.
    pub fn create_in(folder: &Path, name: &str, ending: &str) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let process = std::process::id();
        Self::create(&folder.join(format!("{name}-{process}-{next}{ending}")))
    }

    /// The file that [`TempFile::keep`] left at `path`, to go on with. Its bytes are read once for the digest.
    ///
    /// # Errors
    ///
    /// Returns the error of the file system, also when there is no such file.
    pub fn reopen(path: &Path) -> io::Result<Self> {
        let mut file = OpenOptions::new().read(true).append(true).open(path)?;
        let mut hasher = Sha256Hasher::new();
        let mut bytes = 0;
        let mut block = vec![0; 64 * 1024];
        loop {
            let read = match file.read(&mut block) {
                Ok(0) => break,
                Ok(read) => read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            };
            hasher.update(&block[..read]);
            bytes += read as u64;
        }
        Ok(Self {
            path: path.to_owned(),
            file: Some(file),
            bytes,
            hasher,
            validator: None,
        })
    }

    /// Where the bytes are, to look into them before they are accepted.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// How many bytes are there.
    #[must_use]
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    /// The digest of what is there.
    #[must_use]
    pub fn sha256(&self) -> Sha256 {
        self.hasher.clone().finish()
    }

    /// From where the download can go on: after the bytes that are there, when the server said which file they are of.
    #[must_use]
    pub fn point(&self) -> Option<ResumePoint> {
        ResumePoint::new(self.bytes, self.validator.as_deref()?)
    }

    /// The bytes that are there and those that come belong to the file that the server knows by `validator`.
    pub(crate) fn belongs_to(&mut self, validator: Option<String>) {
        self.validator = validator;
    }

    /// Adds bytes at the end.
    pub(crate) fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        if let Err(error) = self.file()?.write_all(bytes) {
            // Some of them may be there, after the end that is counted, so nothing can be added any more.
            self.validator = None;
            return Err(error);
        }
        self.hasher.update(bytes);
        self.bytes += bytes.len() as u64;
        Ok(())
    }

    /// Throws away what is there.
    pub(crate) fn restart(&mut self) -> io::Result<()> {
        // A new file and not a shorter one, so that the next byte goes to the start on every system.
        self.file = None;
        match Self::create(&self.path) {
            Ok(file) => {
                *self = file;
                Ok(())
            }
            Err(error) => {
                let _ = fs::remove_file(&self.path);
                Err(error)
            }
        }
    }

    fn file(&mut self) -> io::Result<&mut File> {
        self.file
            .as_mut()
            .ok_or_else(|| io::Error::other("the file was closed"))
    }

    /// Gives the file its real name, in place of a file that is there, when it is the one that was expected. In every
    /// other case it is removed.
    ///
    /// # Errors
    ///
    /// Returns why the file was not accepted. The file at `place` is then the one that was there before.
    pub fn accept(mut self, expected: Expected, place: &Path) -> Result<(), NotAccepted> {
        let found = self.sha256();
        if let Expected::Sha256(expected) = expected
            && expected != found
        {
            return Err(NotAccepted::Mismatch { expected, found });
        }
        let moved = self.file().and_then(|file| file.sync_all()).and_then(|()| {
            // Some systems do not move a file that is open.
            let file = self.file.take();
            drop(file);
            fs::rename(&self.path, place)
        });
        if let Err(error) = moved {
            let _ = fs::remove_file(&self.path);
            return Err(NotAccepted::Io(error));
        }
        Ok(())
    }

    /// Leaves the file where it is, for a later try, and gives its path.
    ///
    /// # Errors
    ///
    /// Returns the error of the file system when the bytes could not be written. The file is then removed.
    pub fn keep(mut self) -> io::Result<PathBuf> {
        self.file()?.sync_all()?;
        self.file = None;
        Ok(std::mem::take(&mut self.path))
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if self.file.take().is_some() {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(path: &Path, bytes: &[u8]) -> TempFile {
        let mut file = TempFile::create(path).unwrap();
        file.write(bytes).unwrap();
        file
    }

    #[test]
    fn after_a_failed_write_there_is_nothing_to_go_on_from() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.part");
        let mut file = filled(&path, b"abc");
        file.belongs_to(Some("\"1\"".to_owned()));
        assert_eq!(file.point(), ResumePoint::new(3, "\"1\""));
        // A file that is open for reading only refuses the bytes, as a full disk does.
        file.file = Some(File::open(&path).unwrap());
        assert!(file.write(b"d").is_err());
        assert_eq!(file.point(), None);
    }

    #[test]
    fn two_downloads_of_the_same_file_do_not_share_one() {
        let dir = tempfile::tempdir().unwrap();
        let one = TempFile::create_in(dir.path(), "a", ".part").unwrap();
        let two = TempFile::create_in(dir.path(), "a", ".part").unwrap();
        assert_ne!(one.path(), two.path());
        assert_eq!(one.path().extension(), Some("part".as_ref()));
    }

    #[test]
    fn a_file_that_nobody_accepts_or_keeps_is_removed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.part");
        let file = filled(&path, b"abc");
        assert!(path.exists());
        drop(file);
        assert!(!path.exists());
    }

    #[test]
    fn an_accepted_file_takes_the_place_of_the_old_one_and_a_wrong_one_does_not() {
        let dir = tempfile::tempdir().unwrap();
        let (path, place) = (dir.path().join("a.part"), dir.path().join("a"));
        fs::write(&place, "old").unwrap();
        let expected = Sha256::of(b"new");
        let refused = filled(&path, b"other").accept(Expected::Sha256(expected), &place);
        assert!(
            matches!(refused, Err(NotAccepted::Mismatch { found, .. }) if found == Sha256::of(b"other"))
        );
        assert_eq!(fs::read(&place).unwrap(), b"old");
        assert!(!path.exists());

        filled(&path, b"new")
            .accept(Expected::Sha256(expected), &place)
            .unwrap();
        assert_eq!(fs::read(&place).unwrap(), b"new");
        assert!(!path.exists());
    }

    #[test]
    fn a_file_that_cannot_be_moved_is_removed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.part");
        let place = dir.path().join("missing").join("a");
        let refused = filled(&path, b"abc").accept(Expected::NotPinned, &place);
        assert!(matches!(refused, Err(NotAccepted::Io(_))));
        assert!(!path.exists());
    }

    #[test]
    fn a_kept_file_goes_on_with_the_digest_of_the_whole() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.part");
        assert_eq!(filled(&path, b"ab").keep().unwrap(), path);
        let mut file = TempFile::reopen(&path).unwrap();
        assert_eq!(file.bytes(), 2);
        file.write(b"c").unwrap();
        assert_eq!((file.bytes(), file.sha256()), (3, Sha256::of(b"abc")));
        file.restart().unwrap();
        file.write(b"x").unwrap();
        assert_eq!(file.sha256(), Sha256::of(b"x"));
        assert_eq!(fs::read(&path).unwrap(), b"x");
    }
}
