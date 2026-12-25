// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The settings file, `config.toml` in the configuration folder: which version of it this build reads, the folders in
//! it, whether a folder may be one of them, and a change of a single line ([`SettingsText`]).

mod edit;
mod store;

pub use edit::SettingsText;
pub use store::{
    Config, ConfigError, FILE_NAME, FOLDER_ENV, INSTANCE_FOLDER, check, default_file, folder,
};

/// The version of the file that this build reads.
pub const SCHEMA_VERSION: u32 = 1;

/// A folder that the settings file holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// The Fallout: New Vegas folder (the one holding `FalloutNV.exe`).
    GameNewVegas,
    /// The Fallout 3 folder (the one holding `Fallout3.exe`); TTW needs it.
    GameFallout3,
    /// The storage folder, which holds the Instance.
    StorageRoot,
}

impl Key {
    const ALL: [Key; 3] = [Key::GameNewVegas, Key::GameFallout3, Key::StorageRoot];

    /// The key as a person writes it, for example `game.newvegas`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Key::GameNewVegas => "game.newvegas",
            Key::GameFallout3 => "game.fallout3",
            Key::StorageRoot => "storage.root",
        }
    }

    /// The table and the field that hold it: `game.newvegas` is `newvegas` in `[game]`.
    fn location(self) -> (&'static str, &'static str) {
        self.name().split_once('.').expect("a key has a table")
    }
}
