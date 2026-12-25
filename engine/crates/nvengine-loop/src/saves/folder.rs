// SPDX-License-Identifier: GPL-3.0-only

//! The folder in which the saves are.

use std::io;
use std::path::PathBuf;

use nvbase_files::{FileSystem, OsFs};
use nvsim_save::SaveStore;

/// The saves of the engine as files in one folder. [`SaveStore`] says what every step has to do.
///
/// The folder is made with the first save. Nothing else in it is looked at.
#[derive(Debug, Clone)]
pub struct SaveFolder<F = OsFs> {
    folder: PathBuf,
    files: F,
}

impl SaveFolder {
    /// The saves in this folder of the disk.
    #[must_use]
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self::on(OsFs, folder)
    }
}

impl<F: FileSystem> SaveFolder<F> {
    /// The saves in a folder of this file system.
    #[must_use]
    pub fn on(files: F, folder: impl Into<PathBuf>) -> Self {
        let folder = folder.into();
        Self { folder, files }
    }
}

impl<F: FileSystem> SaveStore for SaveFolder<F> {
    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        self.files.create_dir_all(&self.folder)?;
        let file = self.folder.join(name);
        match self.files.remove_file(&file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let (private, flushed) = (false, true);
        self.files.create_new(&file, bytes, private, flushed)
    }

    fn rename(&mut self, from: &str, to: &str) -> io::Result<()> {
        let to = self.folder.join(to);
        self.files.rename(&self.folder.join(from), &to)?;
        self.files.sync_name(&to)
    }

    fn remove(&mut self, name: &str) -> io::Result<()> {
        self.files.remove_file(&self.folder.join(name))
    }

    fn read(&self, name: &str, most: usize) -> io::Result<Vec<u8>> {
        let most = u64::try_from(most).unwrap_or(u64::MAX);
        let file = self.folder.join(name);
        self.files.read_prefix(&file, most.saturating_add(1))
    }
}
