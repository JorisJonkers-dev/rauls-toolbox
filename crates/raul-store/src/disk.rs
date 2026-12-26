// SPDX-License-Identifier: GPL-3.0-only

//! The two things that a check needs of the disk: the document with the records, and the folder of a game. How each is
//! read is in `nvplay-ownership`, because the engine reads them too.

use std::path::Path;
use std::time::{Duration, Instant};

use nvbase_files::{CaseFold, OsFs, Want, find_ci};
use nvbase_jobs::CancelToken;
use nvplay_contract::game::Game;
use nvplay_ownership::{FileError, Ownership, RecordFile, copy_id};

use crate::StoreError;

/// How long somebody waits for another raul that checks at the same moment. That one asks a store, which can take this long
/// on a bad connection. Whoever has just signed in would have to do that again after it.
const PATIENCE: Duration = Duration::from_mins(3);
/// How often somebody who waits looks whether it was cancelled.
const LOOK_EVERY: Duration = Duration::from_millis(200);

/// Where the document with the records is.
pub trait Records {
    /// The document. An empty one when there is none yet.
    ///
    /// # Errors
    ///
    /// [`StoreError::NotKept`] when there is one that cannot be read.
    fn read(&self) -> Result<Ownership, StoreError>;

    /// Puts `ownership` in place of the document.
    ///
    /// # Errors
    ///
    /// [`StoreError::NotKept`] when it cannot be written. The earlier one is then still there.
    fn write(&self, ownership: &Ownership) -> Result<(), StoreError>;

    /// Does `work` while no other raul checks or signs out. The secret that is kept can change with a check, and the store
    /// then takes the one before it no more.
    ///
    /// # Errors
    ///
    /// Fails as `work` does, with [`StoreError::Stopped`] when it is cancelled while another raul is at work, and when that
    /// one does not come to an end.
    fn alone<T>(
        &self,
        cancel: &CancelToken,
        work: impl FnOnce() -> Result<T, StoreError>,
    ) -> Result<T, StoreError>
    where
        Self: Sized;
}

impl From<FileError> for StoreError {
    fn from(error: FileError) -> Self {
        Self::NotKept(error.to_string())
    }
}

impl Records for RecordFile {
    fn read(&self) -> Result<Ownership, StoreError> {
        Ok(self.load()?)
    }

    fn write(&self, ownership: &Ownership) -> Result<(), StoreError> {
        Ok(self.save(ownership)?)
    }

    fn alone<T>(
        &self,
        cancel: &CancelToken,
        work: impl FnOnce() -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let start = Instant::now();
        let _held = loop {
            if let Some(held) = self.lock(LOOK_EVERY)? {
                break held;
            }
            if cancel.is_cancelled() {
                return Err(StoreError::Stopped);
            }
            if start.elapsed() > PATIENCE {
                return Err(StoreError::NotKept(
                    "another raul is asking the store right now. Try again when it is done"
                        .to_owned(),
                ));
            }
        };
        work()
    }
}

/// The identity of the folder with the data files of the copy of `game` in `root`, or why nobody can say it.
///
/// # Errors
///
/// Fails when the main file of the game is not there or cannot be read.
pub fn folder_id(root: &Path, game: Game) -> Result<String, String> {
    let data = find_ci(&OsFs, root, "Data", Want::Dir, CaseFold::Ascii);
    let data = data.ok_or_else(|| {
        let name = game.own().main_file;
        format!("there is no {name} in the game at {}", root.display())
    })?;
    copy_id(&data, game)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_is_written_alone_and_what_was_wrong_is_said() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("raul").join("ownership.json");
        let file = RecordFile::at(&path);
        assert_eq!(file.read(), Ok(Ownership::default()));
        let mut ownership = Ownership::default();
        ownership.seen(5);
        let goes_on = CancelToken::new();
        file.alone(&goes_on, || {
            assert!(file.lock(Duration::ZERO).unwrap().is_none());
            file.write(&ownership)
        })
        .unwrap();
        assert_eq!(file.read(), Ok(ownership));
        std::fs::write(&path, "made-up nonsense").unwrap();
        let Err(StoreError::NotKept(why)) = file.read() else {
            panic!("that is no document");
        };
        assert!(why.contains("ownership.json"), "{why}");
    }

    #[test]
    fn whoever_waits_for_another_raul_is_next_or_stops_when_that_is_cancelled() {
        let folder = tempfile::tempdir().unwrap();
        let file = RecordFile::at(folder.path().join("ownership.json"));
        let held = file.lock(Duration::ZERO).unwrap().unwrap();
        let stopped = CancelToken::new();
        stopped.cancel();
        assert_eq!(file.alone(&stopped, || Ok(())), Err(StoreError::Stopped));
        std::thread::scope(|scope| {
            let next = scope.spawn(|| file.alone(&CancelToken::new(), || Ok(7)));
            std::thread::sleep(Duration::from_millis(50));
            drop(held);
            assert_eq!(next.join().unwrap(), Ok(7));
        });
    }

    #[test]
    fn the_folder_with_the_data_files_is_found_in_any_spelling() {
        let folder = tempfile::tempdir().unwrap();
        let why = folder_id(folder.path(), Game::Fallout3).unwrap_err();
        assert!(why.contains("Fallout3.esm"), "{why}");
        let data = folder.path().join("data");
        std::fs::create_dir(&data).unwrap();
        std::fs::write(data.join("fallout3.ESM"), "made up").unwrap();
        let id = folder_id(folder.path(), Game::Fallout3);
        assert!(id.is_ok() && id == copy_id(&data, Game::Fallout3), "{id:?}");
    }
}
