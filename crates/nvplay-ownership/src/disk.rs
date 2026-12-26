// SPDX-License-Identifier: GPL-3.0-only

//! The two things that a check needs of the disk: the document, and the main file of a game.

use std::fmt;
use std::fs::File;
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use nvbase_files::{Atomic, CaseFold, FileSystem as _, OsFs, SystemLock, Want, find_ci};
use nvplay_contract::game::Game;

use crate::{Ownership, START_BYTES, data_folder_id};

/// The document on the disk. Raul writes it, and every program that starts a game reads it.
#[derive(Debug, Clone)]
pub struct RecordFile(PathBuf);

/// What did not work with a [`RecordFile`]. It names the file and repeats nothing of what is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileError(String);

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FileError {}

impl RecordFile {
    /// The document at `path`. Nothing is read yet.
    #[must_use]
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    /// The document. An empty one when there is none yet.
    ///
    /// # Errors
    ///
    /// Fails when there is one that cannot be read.
    pub fn load(&self) -> Result<Ownership, FileError> {
        match OsFs.read(&self.0) {
            Ok(bytes) => Ownership::from_json(&String::from_utf8_lossy(&bytes))
                .map_err(|why| self.failed("used", &why)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Ownership::default()),
            Err(error) => Err(self.failed("read", &error)),
        }
    }

    /// Puts `ownership` in place of the document. Whoever changes one holds [`Self::lock`] from before they read it.
    ///
    /// # Errors
    ///
    /// Fails when it cannot be written. The earlier one is then still there.
    pub fn save(&self, ownership: &Ownership) -> Result<(), FileError> {
        Atomic::new()
            .private()
            .write(&OsFs, &self.0, ownership.to_json().as_bytes())
            .map(|_| ())
            .map_err(|error| self.failed("written", &error))
    }

    /// Keeps every other program away from the document as long as the lock lives. Nothing when another one still has it
    /// after `patience`.
    ///
    /// # Errors
    ///
    /// Fails when the folder cannot be written.
    pub fn lock(&self, patience: Duration) -> Result<Option<SystemLock>, FileError> {
        let folder = self.0.parent().unwrap_or(Path::new("."));
        OsFs.create_dir_all(folder)
            .map_err(|error| self.failed("written", &error))?;
        SystemLock::take_within(&self.0.with_extension("lock"), patience)
            .map_err(|error| self.failed("locked", &error))
    }

    /// Remembers that somebody looked at the time `now`, so that a clock that is set back later does not make a check
    /// younger. Nothing happens when another program is at work on the document, or when no check is in it.
    ///
    /// # Errors
    ///
    /// Fails when the document cannot be read or written.
    pub fn saw(&self, now: u64) -> Result<(), FileError> {
        if self.load()?.records.is_empty() {
            return Ok(());
        }
        let Some(_held) = self.lock(Duration::ZERO)? else {
            return Ok(());
        };
        let mut ownership = self.load()?;
        if ownership.seen(now) {
            self.save(&ownership)?;
        }
        Ok(())
    }

    fn failed(&self, what: &str, why: &dyn fmt::Display) -> FileError {
        FileError(format!(
            "the record of the check cannot be {what} at {}: {why}",
            self.0.display()
        ))
    }
}

/// The identity of the copy of `game` whose data files are in the folder `data`, or why nobody can say it. It reads the start
/// of the main file and nothing else of the game.
///
/// # Errors
///
/// Fails when the main file of the game is not there or cannot be read.
pub fn copy_id(data: &Path, game: Game) -> Result<String, String> {
    let name = game.own().main_file;
    let path = find_ci(&OsFs, data, name, Want::File, CaseFold::Ascii)
        .ok_or_else(|| format!("there is no {name} in the game at {}", data.display()))?;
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
    use super::*;
    use crate::{OwnershipRecord, Store};

    fn checked() -> Ownership {
        let mut ownership = Ownership::default();
        let record = OwnershipRecord {
            store: Store::Gog,
            account_hash: "made-up-hash".to_owned(),
            checked_at: 5,
            data_folder_id: "made-up-folder".to_owned(),
            games: vec![Game::Fallout3],
        };
        ownership.checked(Store::Gog, 5, vec![record]);
        ownership
    }

    #[test]
    fn a_document_is_empty_at_first_and_read_back_as_it_was_written() {
        let folder = tempfile::tempdir().unwrap();
        let file = RecordFile::at(folder.path().join("raul").join("ownership.json"));
        assert_eq!(file.load(), Ok(Ownership::default()));
        file.saw(7).unwrap();
        assert!(
            !folder.path().join("raul").exists(),
            "nobody makes a document only to write the time"
        );
        let held = file.lock(Duration::ZERO).unwrap().unwrap();
        file.save(&checked()).unwrap();
        assert_eq!(file.load(), Ok(checked()));
        file.saw(20).unwrap();
        assert_eq!(
            file.load(),
            Ok(checked()),
            "nobody waits only to write the time"
        );
        drop(held);
        file.saw(20).unwrap();
        file.saw(9).unwrap();
        assert_eq!(file.load().unwrap().latest_time_seen, 20);
        let left = std::fs::read_dir(folder.path().join("raul")).unwrap();
        assert_eq!(left.count(), 1, "the lock is gone");
    }

    #[test]
    fn nonsense_is_said_and_not_repeated() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("ownership.json");
        std::fs::write(&path, "made-up nonsense").unwrap();
        let file = RecordFile::at(&path);
        let why = file.load().unwrap_err().to_string();
        assert!(
            why.contains("ownership.json") && !why.contains("nonsense"),
            "{why}"
        );
        assert!(file.saw(5).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"made-up nonsense");
    }

    #[test]
    fn a_copy_is_known_by_its_main_file_in_any_spelling() {
        let data = tempfile::tempdir().unwrap();
        let why = copy_id(data.path(), Game::Fallout3).unwrap_err();
        assert!(why.starts_with("there is no Fallout3.esm in "), "{why}");
        let long = vec![b'x'; START_BYTES + 9];
        std::fs::write(data.path().join("fallout3.ESM"), &long).unwrap();
        let id = copy_id(data.path(), Game::Fallout3).unwrap();
        assert_eq!(id, data_folder_id("Fallout3.esm", long.len() as u64, &long));
    }
}
