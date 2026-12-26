// SPDX-License-Identifier: GPL-3.0-only

//! The folder in which the saves are.

use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use nvbase_files::{FileSystem, Kind, OsFs};
use nvsim_save::{SaveStore, StoredFile};

/// The saves of the engine as files in one folder, with a folder in it for each character. [`SaveStore`] says what every step has
/// to do.
///
/// A folder is made with the first save in it, and goes with the last one.
#[derive(Debug, Clone)]
pub struct SaveFolder<F = OsFs> {
    folder: PathBuf,
    files: F,
    /// When a file was written. A file system that is made up does not know it.
    changed: fn(&Path) -> Option<u64>,
}

impl SaveFolder {
    /// The saves in this folder of the disk.
    #[must_use]
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        let changed = |file: &Path| {
            let changed = std::fs::metadata(file).ok()?.modified().ok()?;
            Some(changed.duration_since(UNIX_EPOCH).ok()?.as_secs())
        };
        Self {
            changed,
            ..Self::on(OsFs, folder)
        }
    }
}

impl<F: FileSystem> SaveFolder<F> {
    /// The saves in a folder of this file system.
    #[must_use]
    pub fn on(files: F, folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
            files,
            changed: |_| None,
        }
    }

    /// Where a file is. Its name can have that of a folder before it.
    fn at(&self, name: &str) -> PathBuf {
        let parts = name.split('/');
        parts.fold(self.folder.clone(), |path, part| path.join(part))
    }

    /// Puts the files of one folder into `all`, with `before` before their names, and gives the folders in it.
    fn look_into(
        &self,
        folder: &Path,
        before: &str,
        all: &mut Vec<StoredFile>,
    ) -> io::Result<Vec<(PathBuf, String)>> {
        let mut folders = Vec::new();
        for entry in self.files.list(folder)?.into_iter().flatten() {
            let Some(name) = entry.name.to_str() else {
                continue;
            };
            let path = folder.join(name);
            // A player can have his saves elsewhere, with a link to them.
            let (kind, size) = if entry.kind == Kind::Symlink {
                let Ok(leads_to) = self.files.stat(&path) else {
                    continue;
                };
                (leads_to.kind, leads_to.len)
            } else {
                (entry.kind, entry.len)
            };
            match kind {
                Kind::File => all.push(StoredFile {
                    name: format!("{before}{name}"),
                    size,
                    changed: (self.changed)(&path),
                }),
                Kind::Dir => folders.push((path, format!("{name}/"))),
                _ => {}
            }
        }
        Ok(folders)
    }
}

impl<F: FileSystem> SaveStore for SaveFolder<F> {
    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let file = self.at(name);
        let folder = file.parent().unwrap_or(&self.folder);
        self.files.create_dir_all(folder)?;
        match self.files.remove_file(&file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let (private, flushed) = (false, true);
        self.files.create_new(&file, bytes, private, flushed)
    }

    fn rename(&mut self, from: &str, to: &str) -> io::Result<()> {
        let [from, to] = [from, to].map(|name| self.at(name));
        let is_moved = from.parent() != to.parent();
        if is_moved && let Some(folder) = to.parent() {
            self.files.create_dir_all(folder)?;
        }
        self.files.rename(&from, &to)?;
        if is_moved && let Some(folder) = from.parent().filter(|folder| **folder != self.folder) {
            // It stays when something else is in it.
            let _ = self.files.remove_dir(folder);
        }
        self.files.sync_name(&to)
    }

    fn remove(&mut self, name: &str) -> io::Result<()> {
        self.files.remove_file(&self.at(name))
    }

    fn read(&self, name: &str, most: usize) -> io::Result<Vec<u8>> {
        let most = u64::try_from(most).unwrap_or(u64::MAX);
        let file = self.at(name);
        self.files.read_prefix(&file, most.saturating_add(1))
    }

    fn list(&self) -> io::Result<Vec<StoredFile>> {
        let mut all = Vec::new();
        let folders = match self.look_into(&self.folder, "", &mut all) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(all),
            folders => folders?,
        };
        for (folder, before) in folders {
            // One that cannot be opened hides no save of the others.
            if let Err(error) = self.look_into(&folder, &before, &mut all) {
                tracing::warn!(folder = %folder.display(), %error, "a folder of saves cannot be read");
            }
        }
        Ok(all)
    }
}
