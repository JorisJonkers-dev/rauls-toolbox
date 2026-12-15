// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-stage
//! The lock on one Staging tree: a file lock held for the whole build, so two builds of one Profile (threads, or
//! processes such as a command line run beside a GUI) never write the same partial tree. The operating system
//! drops it when the holder ends, however it ends, so no stale lock is left to clear. Read-only callers do not
//! take it: they read the finished tree, which only a rename ever replaces.

use crate::NvmodInstance;
use std::fs;
use std::path::{Path, PathBuf};

/// A held lock; dropping it releases it and removes the lock file.
#[derive(Debug)]
pub(crate) struct Held {
    _file: fs::File,
    path: PathBuf,
    /// Whether another build held the lock first, so this one waited for it.
    pub(crate) waited: bool,
}

impl Drop for Held {
    fn drop(&mut self) {
        // Removed while still locked: a build that waits on this file sees, once it holds the lock, that the path
        // no longer names its file, and starts again on a new one (see `hold`). Where the system refuses to remove
        // a file another process has open (Windows), the empty file stays.
        let _ = fs::remove_file(&self.path);
    }
}

/// `path` with `suffix` added to its last name (`with_extension` would cut a profile name that holds a dot).
pub(crate) fn appended(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

/// The lock file of the Staging tree of `profile`.
pub(crate) fn staging_lock(instance: &NvmodInstance, profile: &str) -> PathBuf {
    appended(&instance.staging_dir(profile), ".lock")
}

/// Take the lock at `path`, waiting while another build holds it.
///
/// # Errors
/// The reason, when the lock file cannot be made or locked.
pub(crate) fn hold(path: &Path) -> Result<Held, String> {
    let io = |e: std::io::Error| format!("{}: {e}", path.display());
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io)?;
    }
    let mut waited = false;
    loop {
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)
            .map_err(io)?;
        match file.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => {
                waited = true;
                file.lock().map_err(io)?;
            }
            Err(fs::TryLockError::Error(e)) => return Err(io(e)),
        }
        // The previous holder removes the file when it lets go: hold the lock only if the path still names this file.
        if fs::File::open(path).is_ok_and(|now| same_handle(&file, &now)) {
            return Ok(Held {
                _file: file,
                path: path.to_path_buf(),
                waited,
            });
        }
    }
}

/// Whether two open handles are one file.
fn same_handle(a: &fs::File, b: &fs::File) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (a.metadata(), b.metadata()) {
            (Ok(a), Ok(b)) => (a.dev(), a.ino()) == (b.dev(), b.ino()),
            _ => false,
        }
    }
    #[cfg(windows)]
    {
        match (
            winapi_util::file::information(a),
            winapi_util::file::information(b),
        ) {
            (Ok(a), Ok(b)) => {
                (a.volume_serial_number(), a.file_index())
                    == (b.volume_serial_number(), b.file_index())
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::scratch;
    use nvdata_testkit::TempDir;

    #[test]
    fn a_suffix_is_added_to_the_whole_last_name_even_when_it_holds_a_dot() {
        assert_eq!(
            appended(Path::new("/a/b/Profile.v2"), ".lock"),
            PathBuf::from("/a/b/Profile.v2.lock")
        );
        assert_eq!(
            appended(Path::new("x"), ".partial"),
            PathBuf::from("x.partial")
        );
    }

    #[test]
    fn the_lock_of_a_staging_tree_sits_beside_it() {
        let s = scratch();
        let tree = s.instance.staging_dir("Default");
        assert_eq!(
            staging_lock(&s.instance, "Default"),
            appended(&tree, ".lock")
        );
    }

    #[test]
    fn a_lock_nobody_else_holds_is_taken_without_waiting_and_its_file_goes_with_it() {
        let dir = TempDir::new("lock-free");
        let path = dir.path().join("deep/tree.lock");
        let held = hold(&path).expect("hold");
        assert!(!held.waited);
        assert!(path.is_file(), "the folder was made and the file is there");
        drop(held);
        assert!(!path.exists());
    }

    #[test]
    fn a_lock_can_be_taken_again_after_it_was_released() {
        let dir = TempDir::new("lock-again");
        let path = dir.path().join("x.lock");
        drop(hold(&path).expect("first"));
        assert!(!hold(&path).expect("second").waited);
    }

    #[test]
    fn a_lock_whose_folder_cannot_be_made_is_an_error_naming_the_path() {
        let dir = TempDir::new("lock-blocked");
        std::fs::write(dir.path().join("file"), b"x").expect("file");
        let path = dir.path().join("file/x.lock");
        let why = hold(&path).expect_err("a file where a folder must be");
        assert!(why.contains("file"), "{why}");
    }

    #[test]
    fn a_second_taker_gets_the_lock_once_the_first_lets_go() {
        let dir = TempDir::new("lock-wait");
        let path = dir.path().join("x.lock");
        let first = hold(&path).expect("first");
        let (told, learned) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            let taker = scope.spawn(|| {
                told.send(()).expect("tell");
                // Whether it reaches the lock before the release depends on scheduling; both are right.
                hold(&path).is_ok()
            });
            learned.recv().expect("the taker started");
            drop(first);
            assert!(taker.join().expect("taker"));
        });
        assert!(hold(&path).is_ok());
    }
}
