// SPDX-License-Identifier: GPL-3.0-only

//! What a list of saves says about one of them.

use crate::{SaveError, SectionReader, SectionWriter};

/// How a save came to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SaveKind {
    /// The player chose to save in a menu. It stays until he deletes it.
    #[default]
    ByHand,
    /// By the key for it. A character has a number of them, and then the oldest is replaced.
    Quick,
    /// By the game itself. A character has a number of these too.
    Auto,
}

impl SaveKind {
    /// Every kind. Its place is its number in a file, so a new one goes to the end.
    const ALL: [Self; 3] = [Self::ByHand, Self::Quick, Self::Auto];

    /// What the names of such saves begin with.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::ByHand => "save",
            Self::Quick => "quick",
            Self::Auto => "auto",
        }
    }
}

/// A character of a player in a save.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedCharacter {
    /// Which one. Two characters can have the same name, and never the same number.
    pub id: u64,
    /// What the player calls it. It is empty when nobody knows.
    pub name: String,
    /// Its level, when the game has levels.
    pub level: Option<u16>,
}

/// A day and a minute by the clock of the game. A mod can have a calendar of its own, so these are any numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedClock {
    /// The year.
    pub year: u32,
    /// The month. The first one is 1.
    pub month: u8,
    /// The day of the month. The first one is 1.
    pub day: u8,
    /// The hour.
    pub hour: u8,
    /// The minute.
    pub minute: u8,
}

/// Whose save it is and what a player knows it by. Nothing here is a part of the state, and a load compares none of it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SaveCard {
    /// The characters of the players who were in the game. The first one is that of whoever ran it, and the save is his.
    pub characters: Vec<SavedCharacter>,
    /// How it came to be.
    pub kind: SaveKind,
    /// What the player calls this save. It is empty until he gave it a name.
    pub title: String,
    /// When it was saved: the seconds since the start of 1970, UTC.
    pub saved: u64,
    /// For how many seconds the game was played.
    pub played: u64,
    /// Which game it is, in the word that the documents of this project have for it.
    pub game: String,
    /// What the place is called in which the owner was. It is empty when nobody knows.
    pub place: String,
    /// What the clock of the game showed.
    pub clock: Option<SavedClock>,
}

impl SaveCard {
    /// The character whose save it is.
    #[must_use]
    pub fn owner(&self) -> Option<&SavedCharacter> {
        self.characters.first()
    }

    /// In the order of the fields above. What may be missing has a byte before it that says whether it is there.
    pub(crate) fn write(&self, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.list(&self.characters, |out, character| {
            out.u64(character.id);
            out.text(&character.name)?;
            out.bool(character.level.is_some());
            character.level.into_iter().for_each(|level| out.u16(level));
            Ok(())
        })?;
        out.u8(self.kind as u8);
        out.text(&self.title)?;
        out.u64(self.saved);
        out.u64(self.played);
        out.text(&self.game)?;
        out.text(&self.place)?;
        out.bool(self.clock.is_some());
        if let Some(clock) = self.clock {
            out.u32(clock.year);
            for part in [clock.month, clock.day, clock.hour, clock.minute] {
                out.u8(part);
            }
        }
        Ok(())
    }

    pub(crate) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let characters = input.list(|input| {
            Ok(SavedCharacter {
                id: input.u64()?,
                name: input.text()?.to_owned(),
                level: input.bool()?.then(|| input.u16()).transpose()?,
            })
        })?;
        let kind = usize::from(input.u8()?);
        let kind = SaveKind::ALL.get(kind).copied();
        let kind = kind.ok_or_else(|| input.wrong("it is of a kind that nobody knows"))?;
        Ok(Self {
            characters,
            kind,
            title: input.text()?.to_owned(),
            saved: input.u64()?,
            played: input.u64()?,
            game: input.text()?.to_owned(),
            place: input.text()?.to_owned(),
            clock: input.bool()?.then(|| Self::clock(input)).transpose()?,
        })
    }

    fn clock(input: &mut SectionReader<'_>) -> Result<SavedClock, SaveError> {
        Ok(SavedClock {
            year: input.u32()?,
            month: input.u8()?,
            day: input.u8()?,
            hour: input.u8()?,
            minute: input.u8()?,
        })
    }
}
