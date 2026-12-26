// SPDX-License-Identifier: GPL-3.0-only

//! The saves of every character, and the place of the next one.
//!
//! Each character has a folder with its number as the name, and the head of a save says whose it is. So a list reads the first
//! bytes of a file and never the state. What a player deletes goes to one more folder and stays there for a while.

use std::collections::BTreeSet;

use crate::file::{Head, head_of};
use crate::store::{Step, StoredFile, failed, load, put};
use crate::{SaveCard, SaveError, SaveFile, SaveHeader, SaveKind, SaveName, SaveStore, StoreError};

/// The folder with what a player deleted. No character has it, because their folders are 16 digits long.
const DELETED: &str = "deleted";

/// How many deleted saves are kept. When there are more, the ones that were deleted first are gone.
pub const DELETED_KEPT: usize = 100;

/// So many bytes of a file are read for its head. A few hundred plugins fit into them; for a longer head it is read again.
const FIRST: usize = 1 << 14;

/// A save as a list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveEntry {
    /// Its name.
    pub name: SaveName,
    /// What its head says, or why nobody can read it. The state behind the head is not looked at, so a load can still find
    /// damage there.
    pub head: Result<SaveHeader, String>,
    /// Whether a picture is beside it.
    pub has_picture: bool,
    /// How many bytes the file has.
    pub size: u64,
    /// When the file was written: the seconds since the start of 1970. It is 0 when the system does not say it.
    changed: u64,
}

impl SaveEntry {
    /// Whose it is and what the player knows it by. A damaged save has none, and neither has one of version 1.
    #[must_use]
    pub fn card(&self) -> Option<&SaveCard> {
        self.head.as_ref().ok()?.card.as_ref()
    }

    /// When it was saved: the seconds since the start of 1970, UTC. Without a card it is the time of the file.
    #[must_use]
    pub fn saved(&self) -> u64 {
        self.card().map_or(self.changed, |card| card.saved)
    }

    /// The number of the character whose save it is. Of a damaged one the folder says it.
    #[must_use]
    pub fn character(&self) -> Option<u64> {
        match &self.head {
            Ok(_) => Some(self.card()?.owner()?.id),
            Err(_) => id_of(self.name.folder()?),
        }
    }
}

/// A character and its saves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterSaves<'a> {
    /// Its number. Nothing for the saves that say no character.
    pub id: Option<u64>,
    /// Its name, as the newest save has it that knows one. It is empty when none does.
    pub name: &'a str,
    /// Its saves, the newest first.
    pub saves: Vec<&'a SaveEntry>,
}

impl CharacterSaves<'_> {
    /// The newest save that is not damaged.
    #[must_use]
    pub fn newest(&self) -> Option<&SaveEntry> {
        self.saves.iter().find(|save| save.head.is_ok()).copied()
    }
}

/// Every save in this place, the newest first. A damaged one is among them and hides no other.
///
/// # Errors
///
/// The place cannot be looked at.
pub fn list(store: &dyn SaveStore) -> Result<Vec<SaveEntry>, StoreError> {
    let files = all(store)?;
    let pictures: BTreeSet<&str> = files.iter().map(|file| &*file.name).collect();
    let mut saves: Vec<_> = files
        .iter()
        .filter_map(|file| {
            let name = SaveName::of_file(&file.name)?;
            (name.folder() != Some(DELETED)).then(|| SaveEntry {
                head: head(store, file).map_err(|error| error.to_string()),
                has_picture: pictures.contains(&*name.picture()),
                size: file.size,
                changed: file.changed.unwrap_or_default(),
                name,
            })
        })
        .collect();
    saves.sort_by(|one, other| later(other).cmp(&later(one)));
    Ok(saves)
}

/// What says which of two saves is the later one. Two of the same second differ in how long the game was played.
fn later(save: &SaveEntry) -> (u64, u64, &SaveName) {
    let tick = save.head.as_ref().map_or(0, |head| head.tick);
    (save.saved(), tick, &save.name)
}

/// The characters of these saves, the one that was played last first. The order of the saves is that of [`list`].
#[must_use]
pub fn characters(saves: &[SaveEntry]) -> Vec<CharacterSaves<'_>> {
    let mut all: Vec<CharacterSaves<'_>> = Vec::new();
    for save in saves {
        let id = save.character();
        let at = all.iter().position(|character| character.id == id);
        let at = at.unwrap_or_else(|| {
            all.push(CharacterSaves {
                id,
                name: "",
                saves: Vec::new(),
            });
            all.len() - 1
        });
        let character = &mut all[at];
        character.saves.push(save);
        let owner = save.card().and_then(SaveCard::owner);
        if let (true, Some(owner)) = (character.name.is_empty(), owner) {
            character.name = &owner.name;
        }
    }
    all
}

/// Stores the save of the character that its card names first, and gives the name that it got. One that the player saved by hand
/// gets the next number. Of the other kinds there are `keep` for each character, and then the oldest is replaced. A smaller number
/// than before removes none of them.
///
/// It looks at the files itself, so it never takes the name of a save that somebody else has just written.
///
/// # Errors
///
/// Like [`save`](crate::save), and when the save has no card with a character ([`StoreError::Nobody`]).
pub fn save_next(
    store: &mut dyn SaveStore,
    save: &SaveFile,
    keep: u32,
) -> Result<SaveName, StoreError> {
    let card = save.header.card.as_ref();
    let of = card.and_then(|card| Some((card.kind, card.owner()?.id)));
    let (kind, id) = of.ok_or(StoreError::Nobody)?;
    let folder = folder_of(id);
    let files = all(store)?;
    let word = kind.word();
    let mut there: Vec<(u32, &StoredFile)> = files
        .iter()
        .filter_map(|file| {
            let name = SaveName::of_file(&file.name)?;
            let is_of_him = name.folder() == Some(&*folder);
            let number = name.base().strip_prefix(word)?.strip_prefix('-')?;
            Some((number.parse().ok().filter(|_| is_of_him)?, file))
        })
        .collect();
    there.sort_by_key(|(number, _)| *number);
    let number = if kind == SaveKind::ByHand {
        there
            .last()
            .map_or(0, |(number, _)| *number)
            .saturating_add(1)
    } else {
        let is_full = there.len() >= usize::try_from(keep.max(1)).unwrap_or(usize::MAX);
        let oldest = there.iter().min_by_key(|(number, file)| {
            let head = head(store, file).ok();
            let saved = head.and_then(|head| Some(head.card?.saved));
            (saved.or(file.changed).unwrap_or_default(), *number)
        });
        let free = |number: &u32| there.iter().all(|(taken, _)| taken != number);
        match oldest {
            Some((oldest, _)) if is_full => *oldest,
            // Fewer than `keep` are taken, so one of these is free.
            _ => (1..=keep.max(1)).find(free).unwrap_or(1),
        }
    };
    let name = SaveName::of(Some(&folder), &format!("{word}-{number}"));
    let picture = name.picture();
    crate::save(store, &name, save)?;
    // It is of the save that was there before.
    if files.iter().any(|file| file.name == picture) {
        let _ = store.remove(&picture);
    }
    Ok(name)
}

/// Puts a picture beside a save. A save without one is as good.
///
/// # Errors
///
/// [`StoreError::Store`]. Then the save has the picture that it had, or none.
pub fn put_picture(
    store: &mut dyn SaveStore,
    name: &SaveName,
    bytes: &[u8],
) -> Result<(), StoreError> {
    let file = name.picture();
    put(store, &format!("{file}.new"), &file, bytes)
}

/// Gives a save another title. An empty one takes the title away.
///
/// # Errors
///
/// Those of [`load`] and [`save`](crate::save). Then it has the title that it had.
pub fn give_title(
    store: &mut dyn SaveStore,
    name: &SaveName,
    title: &str,
) -> Result<(), StoreError> {
    let mut save = load(store, name)?;
    let changed = || {
        let files = all(store).ok()?;
        files
            .into_iter()
            .find(|file| file.name == name.file())?
            .changed
    };
    if save.header.card.is_none() {
        // One of version 1. The time of its file is the only one that it has, and the file is about to be written anew.
        save.header.card = Some(SaveCard {
            saved: changed().unwrap_or_default(),
            ..SaveCard::default()
        });
    }
    if let Some(card) = &mut save.header.card {
        title.clone_into(&mut card.title);
    }
    crate::save(store, name, &save)
}

/// Takes saves out of the list, with their pictures. They go to the folder of what was deleted, and only when that has more than
/// [`DELETED_KEPT`] those are removed that were deleted first. What is deleted together stays whole. `now` is in seconds since
/// the start of 1970.
///
/// # Errors
///
/// [`StoreError::Store`] with the first save that could not be moved. Those after it stay where they are.
pub fn delete(store: &mut dyn SaveStore, names: &[SaveName], now: u64) -> Result<(), StoreError> {
    let mut there: BTreeSet<String> = all(store)?.into_iter().map(|file| file.name).collect();
    let mut deleted = BTreeSet::new();
    for name in names {
        let from = name.folder().unwrap_or("old");
        let base: String = name.base().chars().take(28).collect();
        // A name is as long as this at most.
        let numbered = |number| {
            let end = if number == 1 {
                String::new()
            } else {
                format!("-{number}")
            };
            SaveName::of(Some(DELETED), &format!("{now:010}-{from:.16}-{base}{end}"))
        };
        // One of so many numbers is free.
        let mut all = (1..=there.len() + 1).map(numbered);
        let to = all.find(|to| !there.contains(&to.file()));
        let to = to.unwrap_or_else(|| numbered(1));
        let moved = store.rename(&name.file(), &to.file());
        moved.map_err(|error| failed(Step::Delete, name.file(), error))?;
        // The save is what counts.
        let _ = store.rename(&name.picture(), &to.picture());
        there.insert(to.file());
        deleted.insert(to);
    }
    let before = there.iter().filter_map(|file| SaveName::of_file(file));
    let before: Vec<_> = before
        .filter(|name| name.folder() == Some(DELETED) && !deleted.contains(name))
        .collect();
    let too_many = (before.len() + deleted.len()).saturating_sub(DELETED_KEPT);
    // Their names begin with the time.
    for name in before.iter().take(too_many) {
        let _ = store.remove(&name.picture());
        let removed = store.remove(&name.file());
        removed.map_err(|error| failed(Step::Delete, name.file(), error))?;
    }
    Ok(())
}

/// The name of the folder of a character.
fn folder_of(id: u64) -> String {
    format!("{id:016x}")
}

/// The number of the character with this folder.
fn id_of(folder: &str) -> Option<u64> {
    let id = u64::from_str_radix(folder, 16).ok()?;
    (folder_of(id) == folder).then_some(id)
}

fn all(store: &dyn SaveStore) -> Result<Vec<StoredFile>, StoreError> {
    let files = store.list();
    files.map_err(|error| failed(Step::List, "the folder of the saves".to_owned(), error))
}

/// The head of a save, from the first bytes of its file.
fn head(store: &dyn SaveStore, file: &StoredFile) -> Result<SaveHeader, StoreError> {
    let first = |most| {
        let bytes = store.read(&file.name, most);
        bytes.map_err(|error| failed(Step::Read, file.name.clone(), error))
    };
    match head_of(&first(FIRST)?, file.size)? {
        Head::Read(header) => Ok(header),
        Head::Needs(more) => match head_of(&first(more)?, file.size)? {
            Head::Read(header) => Ok(header),
            // It got shorter in between.
            Head::Needs(_) => Err(SaveError::NotASave.into()),
        },
    }
}

#[cfg(test)]
mod tests;
