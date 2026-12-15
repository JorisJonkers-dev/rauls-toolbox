// SPDX-License-Identifier: GPL-3.0-only

//! A fake archive: a name and a list of file names, with no bytes behind them.

use nvdata_vfs::ArchiveListing;

/// An archive that exists only as a list of file names.
#[derive(Debug, Clone, Default)]
pub struct FakeArchive {
    name: String,
    files: Vec<String>,
}

impl FakeArchive {
    /// An archive with no files.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            files: Vec::new(),
        }
    }

    /// Adds a file name, spelled as an archive would spell it.
    #[must_use]
    pub fn file(mut self, path: &str) -> Self {
        self.files.push(path.to_owned());
        self
    }
}

impl ArchiveListing for FakeArchive {
    fn name(&self) -> &str {
        &self.name
    }

    fn files(&self) -> Vec<String> {
        self.files.clone()
    }
}
