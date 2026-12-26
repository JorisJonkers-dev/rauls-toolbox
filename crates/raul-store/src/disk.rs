// SPDX-License-Identifier: GPL-3.0-only

//! The two things that a check needs of the disk: the document with the records, and the main file of a game.

use std::fs::File;
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nvbase_files::{Atomic, CaseFold, FileSystem as _, OsFs, SystemLock, Want, find_ci};
use nvbase_jobs::CancelToken;
use nvplay_contract::game::Game;
use nvplay_ownership::{Ownership, START_BYTES, data_folder_id};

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

/// The document on the disk.
#[derive(Debug, Clone)]
pub struct RecordFile(PathBuf);

impl RecordFile {
    /// The document at `path`. Nothing is read yet.
    #[must_use]
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    /// Remembers that somebody looked at the time `now`, so that a clock that is set back later does not make a check
    /// younger. Nothing happens when another raul is at work on the document.
    ///
    /// # Errors
    ///
    /// [`StoreError::NotKept`] when the document cannot be read or written.
    pub fn saw(&self, now: u64) -> Result<(), StoreError> {
        let Some(_held) = self.lock(Duration::ZERO)? else {
            return Ok(());
        };
        let mut ownership = self.read()?;
        if ownership.seen(now) {
            self.write(&ownership)?;
        }
        Ok(())
    }

    fn lock(&self, patience: Duration) -> Result<Option<SystemLock>, StoreError> {
        let folder = self.0.parent().unwrap_or(Path::new("."));
        OsFs.create_dir_all(folder)
            .map_err(|error| self.failed("written", &error))?;
        SystemLock::take_within(&self.0.with_extension("lock"), patience)
            .map_err(|error| self.failed("locked", &error))
    }

    fn failed(&self, what: &str, why: &dyn std::fmt::Display) -> StoreError {
        StoreError::NotKept(format!(
            "the record of the check cannot be {what} at {}: {why}",
            self.0.display()
        ))
    }
}

impl Records for RecordFile {
    fn read(&self) -> Result<Ownership, StoreError> {
        match OsFs.read(&self.0) {
            Ok(bytes) => Ownership::from_json(&String::from_utf8_lossy(&bytes))
                .map_err(|why| self.failed("used", &why)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Ownership::default()),
            Err(error) => Err(self.failed("read", &error)),
        }
    }

    fn write(&self, ownership: &Ownership) -> Result<(), StoreError> {
        Atomic::new()
            .private()
            .write(&OsFs, &self.0, ownership.to_json().as_bytes())
            .map(|_| ())
            .map_err(|error| self.failed("written", &error))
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
    let name = game.own().main_file;
    let data = find_ci(&OsFs, root, "Data", Want::Dir, CaseFold::Ascii);
    let file = data.and_then(|data| find_ci(&OsFs, &data, name, Want::File, CaseFold::Ascii));
    let path =
        file.ok_or_else(|| format!("there is no {name} in the game at {}", root.display()))?;
    let read = || {
        let file = File::open(&path)?;
        let size = file.metadata()?.len();
        let mut start = Vec::new();
        file.take(START_BYTES as u64).read_to_end(&mut start)?;
        Ok::<_, std::io::Error>((size, start))
    };
    let (size, start) =
        read().map_err(|error| format!("{} cannot be read: {error}", path.display()))?;
    Ok(data_folder_id(name, size, &start))
}

#[cfg(test)]
mod tests {
    use nvplay_ownership::Store;

    use super::*;

    #[test]
    fn a_document_is_empty_at_first_and_read_back_as_it_was_written() {
        let folder = tempfile::tempdir().unwrap();
        let file = RecordFile::at(folder.path().join("raul").join("ownership.json"));
        assert_eq!(file.read(), Ok(Ownership::default()));
        let mut ownership = Ownership::default();
        ownership.checked(Store::Gog, 5, Vec::new());
        let goes_on = CancelToken::new();
        file.alone(&goes_on, || file.write(&ownership)).unwrap();
        assert_eq!(file.read(), Ok(ownership));
        let left: Vec<_> = std::fs::read_dir(folder.path().join("raul"))
            .unwrap()
            .collect();
        assert_eq!(left.len(), 1, "the lock is gone: {left:?}");
        file.saw(9).unwrap();
        file.alone(&goes_on, || file.saw(20)).unwrap();
        assert_eq!(
            file.read().unwrap().latest_time_seen,
            9,
            "nobody waits for this"
        );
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
    fn nonsense_is_said_and_not_repeated() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("ownership.json");
        std::fs::write(&path, "made-up nonsense").unwrap();
        let Err(StoreError::NotKept(why)) = RecordFile::at(&path).read() else {
            panic!("that is no document");
        };
        assert!(
            why.contains("ownership.json") && !why.contains("nonsense"),
            "{why}"
        );
    }

    #[test]
    fn a_folder_is_known_by_its_main_file_in_any_spelling() {
        let folder = tempfile::tempdir().unwrap();
        let why = folder_id(folder.path(), Game::Fallout3).unwrap_err();
        assert!(why.contains("Fallout3.esm"), "{why}");
        let data = folder.path().join("data");
        std::fs::create_dir(&data).unwrap();
        let long = vec![b'x'; START_BYTES + 9];
        std::fs::write(data.join("fallout3.ESM"), &long).unwrap();
        let id = folder_id(folder.path(), Game::Fallout3).unwrap();
        assert_eq!(id, data_folder_id("Fallout3.esm", long.len() as u64, &long));
    }
}
