// SPDX-License-Identifier: GPL-3.0-only

//! From the bytes of a save to the place where saves are kept, and back.

use std::fmt;
use std::io;
use std::str::FromStr;

use crate::{SaveError, SaveFile, SectionId};

/// The place where saves are kept, as this crate needs it. The engine implements it on a folder; a test implements it
/// on a map and lets every step fail. A name is the name of a file in that place, never a path.
///
/// [`save`] and [`load`] say which steps are made in which order; an implementation decides nothing. The steps that
/// change something need the store for themselves, so two saves through one store never run into each other.
pub trait SaveStore {
    /// Makes the file `name` with these bytes and flushes it to the disk before it returns. A file of that name, which
    /// a crash can leave behind, is replaced.
    ///
    /// # Errors
    ///
    /// The file cannot be written whole.
    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()>;

    /// Gives the file `from` the name `to`. A file of that name is replaced in the same step, so that at every moment
    /// either the old or the new one is there. `Ok` means that the new name is on the disk: a power cut after it does
    /// not bring the old file back.
    ///
    /// # Errors
    ///
    /// The file keeps its name, and so does the other one. There is one exception: when only the flush of the names
    /// failed, the new file has the name already. Then a power cut can bring the old file back. Either of them is whole.
    fn rename(&mut self, from: &str, to: &str) -> io::Result<()>;

    /// Removes the file `name`.
    ///
    /// # Errors
    ///
    /// The file is not there or cannot be removed.
    fn remove(&mut self, name: &str) -> io::Result<()>;

    /// The bytes of the file `name`. It reads and returns no more than the first `most + 1` bytes, which are enough to
    /// see that a file is too large. The file can come from anyone, so its size is no reason to reserve memory.
    ///
    /// # Errors
    ///
    /// The file is not there or cannot be read.
    fn read(&self, name: &str, most: usize) -> io::Result<Vec<u8>>;
}

/// The name of a save: up to 64 lower case letters, digits, `-` and `_`, so that it is a file name on every system and
/// two names are never the same file. What a player calls a save belongs in the save.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SaveName(String);

impl SaveName {
    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The name of its file.
    #[must_use]
    pub fn file(&self) -> String {
        format!("{}.nvsave", self.0)
    }

    /// The name that the file has until it is complete. No save has a file of this name, because a dot is not allowed
    /// in the name of a save.
    #[must_use]
    pub fn unfinished_file(&self) -> String {
        format!("{}.nvsave.new", self.0)
    }
}

impl fmt::Display for SaveName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A text that is no name of a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotASaveName(pub String);

impl fmt::Display for NotASaveName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} is not the name of a save: up to 64 lower case letters, digits, `-` and `_` are allowed, and no \
             name that Windows keeps for a device",
            self.0
        )
    }
}

impl std::error::Error for NotASaveName {}

impl FromStr for SaveName {
    type Err = NotASaveName;

    fn from_str(text: &str) -> Result<Self, NotASaveName> {
        let allowed = |byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_');
        // On Windows these are devices, whatever follows the first dot.
        let device = matches!(text, "con" | "prn" | "aux" | "nul")
            || matches!(
                text.as_bytes(),
                [b'c', b'o', b'm', b'0'..=b'9'] | [b'l', b'p', b't', b'0'..=b'9']
            );
        if (1..=64).contains(&text.len()) && text.bytes().all(allowed) && !device {
            Ok(Self(text.to_owned()))
        } else {
            Err(NotASaveName(text.to_owned()))
        }
    }
}

/// What was being done when a [`SaveStore`] failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The new file was written.
    Write,
    /// The new file got the name of the save.
    Rename,
    /// The file was read.
    Read,
}

/// Why a save was not stored or not loaded.
#[derive(Debug)]
pub enum StoreError {
    /// The save itself.
    Save(SaveError),
    /// The place where saves are kept.
    Store {
        /// What was being done.
        step: Step,
        /// The name of the file.
        file: String,
        /// What went wrong.
        error: io::Error,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Save(error) => error.fmt(f),
            Self::Store { step, file, error } => {
                let done = match step {
                    Step::Write => "written",
                    Step::Rename => "given its name",
                    Step::Read => "read",
                };
                write!(f, "{file} cannot be {done}: {error}")
            }
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Save(error) => Some(error),
            Self::Store { error, .. } => Some(error),
        }
    }
}

impl From<SaveError> for StoreError {
    fn from(error: SaveError) -> Self {
        Self::Save(error)
    }
}

/// Stores a save under a name. The bytes go to a new file, which then replaces the old one, so a crash or a full disk
/// at any moment leaves the old save whole.
///
/// # Errors
///
/// [`StoreError`]. Then the save that had this name is still there, unchanged. Only when the last flush failed, the new
/// one can be there in its place, which is whole too ([`SaveStore::rename`]).
pub fn save(store: &mut dyn SaveStore, name: &SaveName, save: &SaveFile) -> Result<(), StoreError> {
    let bytes = save.to_bytes()?;
    let new = name.unfinished_file();
    let done = match store.write(&new, &bytes) {
        Err(error) => Err((Step::Write, error)),
        Ok(()) => store
            .rename(&new, &name.file())
            .map_err(|error| (Step::Rename, error)),
    };
    done.map_err(|(step, error)| {
        // The next save replaces a new file that cannot be removed, so this may fail.
        let _ = store.remove(&new);
        StoreError::Store {
            step,
            file: new,
            error,
        }
    })
}

/// Loads the save with this name.
///
/// # Errors
///
/// [`StoreError`]. The file stays as it is.
pub fn load(store: &dyn SaveStore, name: &SaveName) -> Result<SaveFile, StoreError> {
    load_without(store, name, &[])
}

/// Loads the save with this name, also when some of the sections `without` are damaged
/// ([`SaveFile::read_without`]).
///
/// # Errors
///
/// [`StoreError`]. The file stays as it is.
pub fn load_without(
    store: &dyn SaveStore,
    name: &SaveName,
    without: &[SectionId],
) -> Result<SaveFile, StoreError> {
    let file = name.file();
    let bytes = store
        .read(&file, SaveFile::MAX_BYTES)
        .map_err(|error| StoreError::Store {
            step: Step::Read,
            file,
            error,
        })?;
    Ok(SaveFile::read_without(&bytes, without)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{FakeStore, Op, sample};

    fn name(text: &str) -> SaveName {
        text.parse().unwrap()
    }

    /// A store that holds `old` under the name `slot-1`.
    fn holding(old: &SaveFile) -> FakeStore {
        let mut store = FakeStore::default();
        save(&mut store, &name("slot-1"), old).unwrap();
        store.done.get_mut().clear();
        store
    }

    fn changed() -> SaveFile {
        let mut new = sample();
        new.header.tick += 60;
        new
    }

    #[test]
    fn a_save_goes_to_a_new_file_first_and_then_replaces_the_old_one() {
        let mut store = holding(&sample());
        save(&mut store, &name("slot-1"), &changed()).unwrap();
        let new = || "slot-1.nvsave.new".to_owned();
        assert_eq!(
            *store.done.borrow(),
            [(Op::Write, new()), (Op::Rename, new())]
        );
        assert_eq!(store.names(), ["slot-1.nvsave"]);
        assert_eq!(load(&store, &name("slot-1")).unwrap(), changed());
    }

    #[test]
    fn whatever_step_fails_the_old_save_is_whole_and_the_next_one_is_stored() {
        for (failing, step) in [
            (&[Op::Write][..], Step::Write),
            (&[Op::Write, Op::Remove], Step::Write),
            (&[Op::Rename], Step::Rename),
            (&[Op::Rename, Op::Remove], Step::Rename),
        ] {
            let mut store = holding(&sample());
            store.failing = failing;
            match save(&mut store, &name("slot-1"), &changed()) {
                Err(StoreError::Store {
                    step: found, file, ..
                }) => {
                    assert_eq!((found, &*file), (step, "slot-1.nvsave.new"));
                }
                other => panic!("{failing:?}: {other:?}"),
            }
            store.failing = &[];
            assert_eq!(load(&store, &name("slot-1")).unwrap(), sample());
            if !failing.contains(&Op::Remove) {
                assert_eq!(store.names(), ["slot-1.nvsave"], "{failing:?}");
            }
            save(&mut store, &name("slot-1"), &changed()).unwrap();
            assert_eq!(load(&store, &name("slot-1")).unwrap(), changed());
            assert_eq!(store.names(), ["slot-1.nvsave"], "{failing:?}");
        }
    }

    #[test]
    fn a_save_that_cannot_be_read_says_which_and_why() {
        let mut store = holding(&sample());
        let missing = load(&store, &name("slot-2")).unwrap_err().to_string();
        assert!(
            missing.starts_with("slot-2.nvsave cannot be read"),
            "{missing}"
        );
        store.failing = &[Op::Read];
        let unread = load(&store, &name("slot-1")).unwrap_err().to_string();
        assert!(unread.contains("Read fails"), "{unread}");
        store.failing = &[];
        store.write("other.nvsave", b"something else").unwrap();
        assert!(matches!(
            load(&store, &name("other")),
            Err(StoreError::Save(SaveError::NotASave))
        ));
    }

    #[test]
    fn a_file_that_is_too_large_is_not_read_to_its_end() {
        /// A file without an end. It gives as many bytes as it is asked for, and one more.
        struct Endless;
        impl SaveStore for Endless {
            fn write(&mut self, _: &str, _: &[u8]) -> io::Result<()> {
                unreachable!()
            }
            fn rename(&mut self, _: &str, _: &str) -> io::Result<()> {
                unreachable!()
            }
            fn remove(&mut self, _: &str) -> io::Result<()> {
                unreachable!()
            }
            fn read(&self, _: &str, most: usize) -> io::Result<Vec<u8>> {
                assert_eq!(most, SaveFile::MAX_BYTES);
                Ok(vec![0; most + 1])
            }
        }
        assert!(matches!(
            load(&Endless, &name("slot-1")),
            Err(StoreError::Save(SaveError::TooLarge))
        ));
    }

    #[test]
    fn a_name_is_a_file_name_on_every_system() {
        for good in [
            "slot-1",
            "a",
            "auto_save-2026",
            "console",
            "com10",
            &"x".repeat(64),
        ] {
            assert_eq!(name(good).as_str(), good);
        }
        for bad in [
            "",
            "Slot",
            "a b",
            "a.b",
            "../up",
            "a/b",
            "a\\b",
            "c:",
            "é",
            "con",
            "nul",
            "com1",
            "lpt9",
            &"x".repeat(65),
        ] {
            assert_eq!(
                bad.parse::<SaveName>(),
                Err(NotASaveName(bad.to_owned())),
                "{bad}"
            );
        }
    }
}
