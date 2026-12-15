// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-testkit
#![allow(clippy::missing_panics_doc, clippy::must_use_candidate)]
//! Temporary folders for tests, and a helper that writes a file with its folders. They are not about any one game
//! format: every testkit and every test that needs a scratch folder uses them.
//!
//! [`TempDir`] is the scratch folder (made, then removed on drop); `write_file` puts one file into it. For a whole
//! folder of loose files with a mod's layout, build a [`crate::modfolder::ModFolder`] inside the `TempDir`: it
//! writes files, it does not own the folder they go in.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A temporary directory that is removed when dropped.
#[derive(Debug)]
pub struct TempDir(PathBuf);

impl TempDir {
    /// A new empty directory whose name contains `label`.
    #[must_use]
    pub fn new(label: &str) -> TempDir {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("nvmod-{label}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        TempDir(dir)
    }

    /// The directory.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Write `bytes` to `root/relative`, creating folders.
pub fn write_file(root: &Path, relative: &str, bytes: &[u8]) {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().expect("has a parent")).expect("create folders");
    std::fs::write(path, bytes).expect("write file");
}
