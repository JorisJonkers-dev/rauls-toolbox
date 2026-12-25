// SPDX-License-Identifier: GPL-3.0-only

//! One window at a time for each player. A second start asks the window that is open to come to the front, and ends.

use std::io;
use std::path::{Path, PathBuf};

use nvbase_files::SystemLock;

/// The right to be the window. It is given back when this is dropped, and by the system when the program ends.
#[derive(Debug)]
pub struct OnlyWindow {
    _lock: SystemLock,
    asked: PathBuf,
}

impl OnlyWindow {
    /// Takes the right in `folder`, or leaves a word for the window that has it and gives `None`.
    ///
    /// # Errors
    ///
    /// Fails when the folder cannot be written.
    pub fn take(folder: &Path) -> io::Result<Option<Self>> {
        std::fs::create_dir_all(folder)?;
        let asked = folder.join("come-to-front");
        let Some(lock) = SystemLock::try_take(&folder.join("lock"))? else {
            std::fs::write(asked, "")?;
            return Ok(None);
        };
        // A word that was left for a window that had just gone.
        let _ = std::fs::remove_file(&asked);
        Ok(Some(Self { _lock: lock, asked }))
    }

    /// Whether another start asked for this window since the last call.
    #[must_use]
    pub fn was_asked_for(&self) -> bool {
        std::fs::remove_file(&self.asked).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_start_asks_the_first_one_and_gets_the_right_when_that_one_is_gone() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("window");
        let first = OnlyWindow::take(&folder).unwrap().unwrap();
        assert!(!first.was_asked_for());
        assert!(OnlyWindow::take(&folder).unwrap().is_none());
        assert!(first.was_asked_for() && !first.was_asked_for());
        assert!(OnlyWindow::take(&folder).unwrap().is_none());
        drop(first);
        let next = OnlyWindow::take(&folder).unwrap().unwrap();
        assert!(!next.was_asked_for(), "the word was for the one before");
    }
}
