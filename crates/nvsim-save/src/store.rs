// SPDX-License-Identifier: GPL-3.0-only

//! From the bytes of a save to the place where saves are kept, and back.

use std::fmt;
use std::io;
use std::str::FromStr;

use crate::{SaveError, SaveFile, SectionId};

/// The place where saves are kept, as this crate needs it. The engine implements it on a folder; a test implements it
/// on a map and lets every step fail. A name is the name of a file in that place, or `folder/file` for one in a folder of it,
/// and nothing is deeper. Both parts have only what a [`SaveName`] has, and dots before what a file ends with.
///
/// [`save`] and [`load`] say which steps are made in which order; an implementation decides nothing. The steps that
/// change something need the store for themselves, so two saves through one store never run into each other.
pub trait SaveStore {
    /// Makes the file `name`, and its folder when that is not there, with these bytes and flushes it to the disk before it returns. A file of that name, which
    /// a crash can leave behind, is replaced.
    ///
    /// # Errors
    ///
    /// The file cannot be written whole.
    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()>;

    /// Gives the file `from` the name `to`. A file of that name is replaced in the same step, so that at every moment
    /// either the old or the new one is there. The folder of the new name is made when it is not there. `Ok` means that the new name is on the disk: a power cut after it does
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

    /// Every file of this place and of its folders, in any order. A place that is not there has none, and a folder that cannot
    /// be looked at hides nothing but what is in it.
    ///
    /// # Errors
    ///
    /// The place is there and cannot be looked at.
    fn list(&self) -> io::Result<Vec<StoredFile>>;
}

/// What a [`SaveStore`] says about a file without opening it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFile {
    /// Its name, with that of its folder before it.
    pub name: String,
    /// How many bytes it has.
    pub size: u64,
    /// When it was written, in seconds since the start of 1970. Nothing when the system does not say it.
    pub changed: Option<u64>,
}

/// The name of a save: up to 64 lower case letters, digits, `-` and `_`, so that it is a file name on every system and
/// two names are never the same file. One in a folder has the name of that before it, `folder/name`, by the same rule. What a
/// player calls a save belongs in the save.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SaveName(String);

impl SaveName {
    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The name in this folder. Whoever calls it has checked both parts.
    pub(crate) fn of(folder: Option<&str>, base: &str) -> Self {
        let name = folder.map_or_else(|| base.to_owned(), |folder| format!("{folder}/{base}"));
        debug_assert!(name.parse::<Self>().is_ok(), "{name}");
        Self(name)
    }

    /// The save whose file this is.
    pub(crate) fn of_file(file: &str) -> Option<Self> {
        file.strip_suffix(".nvsave")?.parse().ok()
    }

    /// The folder in which it is, when it is in one.
    #[must_use]
    pub fn folder(&self) -> Option<&str> {
        Some(self.0.split_once('/')?.0)
    }

    /// The name without that of the folder.
    #[must_use]
    pub fn base(&self) -> &str {
        self.0.split_once('/').map_or(&self.0, |(_, base)| base)
    }

    /// The name of its picture, which is a JPEG.
    #[must_use]
    pub fn picture(&self) -> String {
        format!("{}.jpg", self.0)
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
            "{:?} is not the name of a save: up to 64 lower case letters, digits, `-` and `_` are allowed, one folder \
             before it by the same rule, and no name that Windows keeps for a device",
            self.0
        )
    }
}

impl std::error::Error for NotASaveName {}

impl FromStr for SaveName {
    type Err = NotASaveName;

    fn from_str(text: &str) -> Result<Self, NotASaveName> {
        let (folder, base) = text.split_once('/').unwrap_or((text, text));
        if [folder, base].into_iter().all(is_a_name) {
            Ok(Self(text.to_owned()))
        } else {
            Err(NotASaveName(text.to_owned()))
        }
    }
}

/// Whether this can be the name of a file or of a folder on every system.
fn is_a_name(text: &str) -> bool {
    let allowed = |byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_');
    // On Windows these are devices, whatever follows the first dot.
    let device = matches!(text, "con" | "prn" | "aux" | "nul")
        || matches!(
            text.as_bytes(),
            [b'c', b'o', b'm', b'0'..=b'9'] | [b'l', b'p', b't', b'0'..=b'9']
        );
    (1..=64).contains(&text.len()) && text.bytes().all(allowed) && !device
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
    /// The files were counted.
    List,
    /// A save was moved to those that the player deleted, or one of those was removed.
    Delete,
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
    /// Nothing in the save says whose it is, so no character has a place for it.
    Nobody,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Save(error) => error.fmt(f),
            Self::Nobody => f.write_str("the save does not say whose it is"),
            Self::Store { step, file, error } => {
                let done = match step {
                    Step::Write => "written",
                    Step::Rename => "given its name",
                    Step::Read => "read",
                    Step::List => "looked at",
                    Step::Delete => "deleted",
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
            Self::Nobody => None,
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
    put(
        store,
        &name.unfinished_file(),
        &name.file(),
        &save.to_bytes()?,
    )
}

/// Writes a file under the name `new`, and then gives it its own.
pub(crate) fn put(
    store: &mut dyn SaveStore,
    new: &str,
    file: &str,
    bytes: &[u8],
) -> Result<(), StoreError> {
    let done = match store.write(new, bytes) {
        Err(error) => Err((Step::Write, error)),
        Ok(()) => store
            .rename(new, file)
            .map_err(|error| (Step::Rename, error)),
    };
    done.map_err(|(step, error)| {
        // The next one replaces a new file that cannot be removed, so this may fail.
        let _ = store.remove(new);
        failed(step, new.to_owned(), error)
    })
}

pub(crate) const fn failed(step: Step, file: String, error: io::Error) -> StoreError {
    StoreError::Store { step, file, error }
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
    let bytes = store.read(&file, SaveFile::MAX_BYTES);
    let bytes = bytes.map_err(|error| failed(Step::Read, file, error))?;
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
            fn list(&self) -> io::Result<Vec<StoredFile>> {
                unreachable!()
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
            "00000000000000ff/quick-1",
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
            "a/b/c",
            "/a",
            "a/",
            "a/con",
            "nul/a",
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
