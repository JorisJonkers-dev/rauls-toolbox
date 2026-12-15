// SPDX-License-Identifier: GPL-3.0-only

//! The key file: readable and writable by the person only.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use nvbase_files::{Atomic, FileSystem, WriteError};

use crate::secret::{KeyError, Secret};
use crate::store::KeyStore;

/// A key kept in a file that only the person can read (mode `0600` on Unix; elsewhere it lives in the person's own
/// folder). The file system is a parameter, so a test needs no disk.
#[derive(Debug, Clone)]
pub struct FileStore<F> {
    fs: F,
    path: PathBuf,
}

impl<F: FileSystem> FileStore<F> {
    /// The key file at `path`, on `fs`.
    #[must_use]
    pub fn at(fs: F, path: impl Into<PathBuf>) -> FileStore<F> {
        FileStore {
            fs,
            path: path.into(),
        }
    }

    /// Where the file is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn io(what: &str, path: &Path, e: &dyn std::fmt::Display) -> KeyError {
        KeyError::Unavailable(format!("{what} {}: {e}", path.display()))
    }

    fn write_error(&self, e: &WriteError) -> KeyError {
        let what = match e.op() {
            "create folder" => "cannot create the folder of",
            _ => "cannot write",
        };
        Self::io(what, &self.path, e.io())
    }
}

impl<F: FileSystem> KeyStore for FileStore<F> {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        match self.fs.read(&self.path) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => Secret::new(&text).map(Some),
                Err(e) => Err(Self::io("cannot read", &self.path, &e)),
            },
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Self::io("cannot read", &self.path, &e)),
        }
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        // Written under a temporary name that already has the right mode, then renamed over the file: the key is
        // never on disk with wider permissions than the person's own.
        let mut bytes = secret.expose().as_bytes().to_vec();
        bytes.push(b'\n');
        Atomic::new()
            .private()
            .write(&self.fs, &self.path, &bytes)
            .map(|_| ())
            .map_err(|e| self.write_error(&e))
    }

    fn clear(&self) -> Result<(), KeyError> {
        match self.fs.remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Self::io("cannot remove", &self.path, &e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_files::{MemFs, Op};

    const FILE: &str = "/cfg/nexus-api-key";

    fn secret(text: &str) -> Secret {
        Secret::new(text).unwrap()
    }

    #[test]
    fn a_missing_file_holds_no_key() {
        let store = FileStore::at(MemFs::new(), FILE);
        assert_eq!(store.get().unwrap(), None);
        assert_eq!(store.path(), Path::new(FILE));
    }

    #[test]
    fn a_key_is_written_privately_with_a_newline_and_read_back() {
        let fs = MemFs::new();
        let store = FileStore::at(&fs, FILE);
        store.set(&secret("first")).unwrap();
        store.set(&secret("second")).unwrap();
        assert_eq!(fs.content(FILE).unwrap(), b"second\n");
        assert!(fs.is_private(FILE));
        assert_eq!(store.get().unwrap(), Some(secret("second")));
    }

    #[test]
    fn no_temporary_file_is_left_and_the_folder_is_made() {
        let fs = MemFs::new();
        FileStore::at(&fs, FILE).set(&secret("k")).unwrap();
        assert_eq!(fs.paths(), [PathBuf::from(FILE)]);
    }

    #[test]
    fn clearing_removes_the_file_and_a_missing_file_is_fine() {
        let fs = MemFs::new();
        let store = FileStore::at(&fs, FILE);
        store.set(&secret("k")).unwrap();
        store.clear().unwrap();
        store.clear().unwrap();
        assert_eq!(store.get().unwrap(), None);
    }

    #[test]
    fn a_file_that_is_not_a_key_is_refused_and_a_file_that_is_not_text_cannot_be_read() {
        let bad = MemFs::new().file_bytes(FILE, "has space\n");
        assert!(matches!(
            FileStore::at(&bad, FILE).get(),
            Err(KeyError::Invalid(_))
        ));
        let binary = MemFs::new().file_bytes(FILE, vec![0xff, 0xfe]);
        let err = FileStore::at(&binary, FILE).get().unwrap_err();
        assert!(matches!(err, KeyError::Unavailable(_)));
        assert!(
            err.to_string()
                .starts_with(&format!("cannot read {FILE}: ")),
            "{err}"
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_is_unavailable() {
        let fs = MemFs::new().file_bytes(FILE, "k").fail(Op::Read, FILE);
        let err = FileStore::at(&fs, FILE).get().unwrap_err();
        assert!(err.to_string().starts_with("cannot read "), "{err}");
    }

    #[test]
    fn write_failures_say_what_failed() {
        let folder = MemFs::new().fail(Op::CreateDirAll, "/cfg");
        let err = FileStore::at(&folder, FILE).set(&secret("k")).unwrap_err();
        assert!(
            err.to_string().starts_with("cannot create the folder of "),
            "{err}"
        );
        let rename = MemFs::new().fail(Op::Rename, FILE);
        let err = FileStore::at(&rename, FILE).set(&secret("k")).unwrap_err();
        assert!(err.to_string().starts_with("cannot write "), "{err}");
        assert_eq!(rename.paths(), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_file_that_cannot_be_removed_is_unavailable() {
        let fs = MemFs::new()
            .file_bytes(FILE, "k")
            .fail(Op::RemoveFile, FILE);
        let err = FileStore::at(&fs, FILE).clear().unwrap_err();
        assert!(err.to_string().starts_with("cannot remove "), "{err}");
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn what_is_stored_is_read_back(text in "[A-Za-z0-9+/=_-]{1,64}") {
                let fs = MemFs::new();
                let store = FileStore::at(&fs, FILE);
                let key = Secret::new(&text).unwrap();
                store.set(&key).unwrap();
                prop_assert_eq!(store.get().unwrap(), Some(key));
            }
        }
    }
}
