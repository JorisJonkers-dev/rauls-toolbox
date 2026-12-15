// SPDX-License-Identifier: GPL-3.0-only

//! The layouts that ship with the crate, one file per record type, embedded by the build from `layouts/<game>/`.

use crate::schema::{Schema, SchemaError};

include!(concat!(env!("OUT_DIR"), "/fnv.rs"));
include!(concat!(env!("OUT_DIR"), "/fo3.rs"));

/// A game whose layouts ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    /// Fallout: New Vegas.
    FalloutNewVegas,
    /// Fallout 3: the layouts of New Vegas with the records that differ replaced.
    Fallout3,
}

impl Schema {
    /// The shipped layouts of a game, read and validated.
    ///
    /// # Errors
    /// [`SchemaError`] when a shipped file is wrong; the crate's own tests make sure none is.
    pub fn builtin(game: Game) -> Result<Self, SchemaError> {
        let mut schema = Self::new();
        for (stem, text) in FNV_FILES {
            schema.merge_str(text, &format!("layouts/fnv/{stem}.json"))?;
        }
        if game == Game::Fallout3 {
            for (stem, text) in FO3_FILES {
                schema.overlay_str(text, &format!("layouts/fo3/{stem}.json"))?;
            }
        }
        schema.validate()?;
        Ok(schema)
    }
}

/// The stems of the files of a game's own folder: the record types it adds or replaces, in lower case.
#[must_use]
pub fn own_files(game: Game) -> Vec<&'static str> {
    match game {
        Game::FalloutNewVegas => FNV_FILES.iter().map(|(stem, _)| *stem).collect(),
        Game::Fallout3 => FO3_FILES.iter().map(|(stem, _)| *stem).collect(),
    }
}
