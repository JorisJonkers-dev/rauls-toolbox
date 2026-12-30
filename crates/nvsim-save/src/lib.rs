// SPDX-License-Identifier: GPL-3.0-only

//! The engine's save file, as bytes.
//!
//! - A [`SaveFile`] has a [`SaveHeader`] and one [`Section`] per part of the simulation. A part implements
//!   [`SaveSection`]; it alone knows what the bytes of its section mean. A section that no part of this program owns is
//!   carried along as it is.
//! - A form is stored as a [`StableKey`], because a [`FormId`](nvdata_resolve::FormId) means another form as soon as the
//!   load order changes. [`SessionKeys`] turns one into the other.
//! - A file with a damaged section is refused by the name of the section. [`SaveFile::read_without`] reads it all the
//!   same, and [`LeftOut`] holds the damaged bytes, which stay in every later save.
//! - [`save`] and [`load`] move a file through a [`SaveStore`]: first to a new name, then over the old file.
//! - A [`SaveCard`] in the head says whose save it is. [`list()`] reads the heads alone, [`characters`] puts them in groups, and
//!   [`save_next`] gives every character turns of its own.
//!
//! The bytes can come from anyone, so reading never panics, reserves no memory on the word of the file, and refuses a
//! file in which a single byte was changed. The layout is in the README of this crate.
//!
//! This is the engine's own format. It has nothing to do with the save files of the original game.

#![forbid(unsafe_code)]

mod bytes;
mod card;
mod damaged;
mod error;
mod file;
mod key;
mod list;
mod packed;
mod section;
mod store;
mod upgrade;

#[cfg(test)]
mod fixtures;

pub use bytes::{SectionReader, SectionWriter};
pub use card::{SaveCard, SaveKind, SavedCharacter, SavedClock};
pub use damaged::LeftOut;
pub use error::{Damage, Part, SaveError};
pub use file::{SaveFile, SaveHeader};
pub use key::{SessionKeys, StableKey};
pub use list::{
    CharacterSaves, DELETED_KEPT, SaveEntry, characters, delete, give_title, list, put_picture,
    save_next,
};
pub use packed::{Opened, Packed};
pub use section::{SaveSection, Section, SectionId};
pub use store::{
    NotASaveName, SaveName, SaveStore, Step, StoreError, StoredFile, load, load_without, save,
};
pub use upgrade::Upgrade;
