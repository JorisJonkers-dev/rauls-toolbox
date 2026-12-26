// SPDX-License-Identifier: GPL-3.0-only

//! Why a save cannot be written or read.

use std::fmt;

use nvbase_schema::Refused;
use nvdata_resolve::FormId;

use crate::{SaveFile, SectionId};

/// The part of a save file that an error is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// Everything before the sections: the version, the header and the list of the sections.
    Head,
    /// A section.
    Section(SectionId),
    /// What follows the last section, where there should be nothing.
    End,
}

impl fmt::Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Head => f.write_str("the head"),
            Self::Section(id) => write!(f, "the section `{id}`"),
            Self::End => f.write_str("the end"),
        }
    }
}

/// What is wrong with a part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Damage {
    /// Its digest is not the one that was written. At least one byte was changed.
    Digest,
    /// It is not there, and no game can go on without it.
    Missing,
    /// A load before this one could not read it and went on without it. Its bytes are those that were written.
    LeftOut,
    /// It ends before something that has to be in it.
    Short,
    /// This many bytes follow the last value.
    TooMuch(usize),
    /// A value that cannot be.
    Value {
        /// The position in the part, after the value.
        at: usize,
        /// What is wrong with it.
        problem: String,
    },
}

impl fmt::Display for Damage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Digest => f.write_str("its bytes were changed after it was written"),
            Self::Missing => f.write_str("it is not there"),
            Self::LeftOut => {
                f.write_str("an earlier load could not read it and went on without it")
            }
            Self::Short => f.write_str("it ends too early"),
            Self::TooMuch(bytes) => write!(f, "it has {bytes} bytes too many"),
            Self::Value { at, problem } => write!(f, "{problem} (before byte {at})"),
        }
    }
}

/// Why a save cannot be written or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// The bytes do not begin like a save of this engine.
    NotASave,
    /// The file or a section has a version that this program does not read.
    Version {
        /// Whose version: [`Part::Head`] is the file.
        part: Part,
        /// The version, and those that are read.
        refused: Refused,
    },
    /// A part cannot be read.
    Damaged {
        /// The part.
        part: Part,
        /// What is wrong with it.
        damage: Damage,
    },
    /// The save has more than [`SaveFile::MAX_BYTES`], or its head more than [`SaveFile::MAX_HEAD_BYTES`].
    TooLarge,
    /// The state holds a form that is not of this session. It is a fault of the program.
    UnknownForm {
        /// Its id.
        id: FormId,
    },
    /// The save is one of another game, so none of its places is here.
    OtherGame {
        /// The name of the game that was saved.
        saved: String,
        /// The name of the game that runs.
        running: String,
    },
    /// An item of a list wrote nothing, so a reader could not count the items. It is a fault of the program.
    EmptyItem,
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotASave => f.write_str("the file is not a save of this engine"),
            Self::Version { part, refused } => write!(f, "{part} of the save: {refused}"),
            Self::Damaged { part, damage } => {
                write!(f, "{part} of the save cannot be read: {damage}")
            }
            Self::TooLarge => write!(
                f,
                "the save is too large: it can have {} bytes, and {} of them in its head",
                SaveFile::MAX_BYTES,
                SaveFile::MAX_HEAD_BYTES
            ),
            Self::UnknownForm { id } => {
                write!(f, "the form {id} belongs to no plugin of the load order")
            }
            Self::OtherGame { saved, running } => write!(
                f,
                "this is a save of {saved}, and {running} is running; nothing was changed"
            ),
            Self::EmptyItem => f.write_str("an item of a list in the save is empty"),
        }
    }
}

impl std::error::Error for SaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Version { refused, .. } => Some(refused),
            _ => None,
        }
    }
}
