// SPDX-License-Identifier: GPL-3.0-only

//! A synthetic mod folder on disk: loose files with the spelling and the contents a test names, written below a root
//! the test chose. It makes no folder of its own to put them in and removes nothing; give it a path inside a
//! [`crate::TempDir`], which provides the scratch folder and removes it afterwards. Use `write_file` of
//! [`crate::tempdir`] for a single file.

use std::fs;
use std::path::PathBuf;

/// Builds a folder of loose files with made-up names and contents.
#[derive(Debug, Clone)]
pub struct ModFolder {
    root: PathBuf,
    files: Vec<(String, Vec<u8>)>,
}

impl ModFolder {
    /// A mod folder at `root`, which should lie inside a temporary folder.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            files: Vec::new(),
        }
    }

    /// Adds a file. `path` uses `/` between its parts and keeps its spelling on disk.
    #[must_use]
    pub fn file(mut self, path: &str, bytes: &[u8]) -> Self {
        self.files.push((path.to_owned(), bytes.to_vec()));
        self
    }

    /// Writes the folder, also when it has no files, and returns its root.
    ///
    /// # Panics
    ///
    /// Panics when a folder or a file cannot be written. A test cannot go on without them.
    #[must_use]
    pub fn write(self) -> PathBuf {
        fs::create_dir_all(&self.root).expect("create the mod folder");
        for (path, bytes) in &self.files {
            let path = path
                .split('/')
                .fold(self.root.clone(), |at, part| at.join(part));
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("create a folder of the mod");
            }
            fs::write(&path, bytes).expect("write a file of the mod");
        }
        self.root
    }
}
