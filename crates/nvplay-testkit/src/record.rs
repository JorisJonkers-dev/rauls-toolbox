// SPDX-License-Identifier: GPL-3.0-only

//! A builder for ownership records.

use nvplay_contract::game::Game;
use nvplay_ownership::{OwnershipRecord, Store};

/// Builds an [`OwnershipRecord`].
///
/// A new builder gives a Steam record checked at second 1,000,000 for the data folder
/// `made-up-folder`.
#[derive(Debug, Clone)]
pub struct RecordBuilder {
    record: OwnershipRecord,
}

impl Default for RecordBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl RecordBuilder {
    /// The time a new builder's record was checked at, in seconds since the Unix epoch.
    pub const CHECKED_AT: u64 = 1_000_000;
    /// The data folder identity of a new builder's record.
    pub const DATA_FOLDER_ID: &'static str = "made-up-folder";
    /// The game that a new builder's record covers.
    pub const GAME: Game = Game::NewVegas;

    /// A record with made-up values.
    #[must_use]
    pub fn new() -> Self {
        Self {
            record: OwnershipRecord {
                store: Store::Steam,
                account_hash: "made-up-hash".to_owned(),
                checked_at: Self::CHECKED_AT,
                data_folder_id: Self::DATA_FOLDER_ID.to_owned(),
                games: vec![Self::GAME],
            },
        }
    }

    /// Sets the store.
    #[must_use]
    pub fn store(mut self, store: Store) -> Self {
        self.record.store = store;
        self
    }

    /// Sets the time of the check, in seconds since the Unix epoch.
    #[must_use]
    pub fn checked_at(mut self, seconds: u64) -> Self {
        self.record.checked_at = seconds;
        self
    }

    /// Sets the identity of the data folder the record covers.
    #[must_use]
    pub fn data_folder_id(mut self, id: &str) -> Self {
        id.clone_into(&mut self.record.data_folder_id);
        self
    }

    /// Sets the games that the account owns.
    #[must_use]
    pub fn games(mut self, games: &[Game]) -> Self {
        self.record.games = games.to_vec();
        self
    }

    /// The record.
    #[must_use]
    pub fn build(self) -> OwnershipRecord {
        self.record
    }
}

#[cfg(test)]
mod tests {
    use nvplay_contract::game::Game;
    use nvplay_ownership::{DEFAULT_OFFLINE_SECONDS, Invalid};

    use super::*;

    #[test]
    fn a_new_record_is_valid_right_after_its_check() {
        let record = RecordBuilder::new().build();
        assert_eq!(
            record.validate(
                RecordBuilder::CHECKED_AT + 1,
                RecordBuilder::DATA_FOLDER_ID,
                DEFAULT_OFFLINE_SECONDS
            ),
            Ok(())
        );
    }

    #[test]
    fn a_changed_folder_makes_the_record_invalid() {
        let record = RecordBuilder::new()
            .store(Store::Gog)
            .data_folder_id("other")
            .games(&[Game::Fallout3])
            .checked_at(5)
            .build();
        assert_eq!(record.store, Store::Gog);
        assert_eq!(record.games, [Game::Fallout3]);
        assert_eq!(
            record.validate(6, RecordBuilder::DATA_FOLDER_ID, DEFAULT_OFFLINE_SECONDS),
            Err(Invalid::OtherDataFolder)
        );
    }
}
