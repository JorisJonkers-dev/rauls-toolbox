// SPDX-License-Identifier: GPL-3.0-only

//! The ownership record and its validation.
//!
//! The engine starts only for a player who owns the game on a store that sold it. Raul checks
//! that against the player's store account and writes a record. This crate defines the record
//! and decides whether it still holds. It has no network and no store dependencies.

#![forbid(unsafe_code)]

/// How long a successful check stays valid without a new one: 30 days.
///
/// The length of this period is an open decision (docs/PLAN.md, section 21).
pub const DEFAULT_OFFLINE_SECONDS: u64 = 30 * 24 * 60 * 60;

/// A store that sold the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    /// Steam.
    Steam,
    /// GOG.
    Gog,
}

/// The result of one successful ownership check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnershipRecord {
    /// The store whose account was checked.
    pub store: Store,
    /// The account id, hashed with a salt that never leaves this install.
    pub account_hash: String,
    /// When the check succeeded, in seconds since the Unix epoch.
    pub checked_at: u64,
    /// The identity of the data folder the record covers.
    pub data_folder_id: String,
}

/// Why a record does not allow the engine to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    /// The check is older than the offline period. A new check is needed.
    Expired,
    /// The check carries a time in the future, so the clock or the record is wrong.
    FromTheFuture,
    /// The record covers a different data folder.
    OtherDataFolder,
}

impl OwnershipRecord {
    /// Decides whether this record allows a start at time `now` with the data folder
    /// `data_folder_id`.
    ///
    /// # Errors
    ///
    /// Returns [`Invalid`] with the reason when the record does not allow the start.
    pub fn validate(
        &self,
        now: u64,
        data_folder_id: &str,
        offline_seconds: u64,
    ) -> Result<(), Invalid> {
        if self.data_folder_id != data_folder_id {
            return Err(Invalid::OtherDataFolder);
        }
        let Some(age) = now.checked_sub(self.checked_at) else {
            return Err(Invalid::FromTheFuture);
        };
        if age > offline_seconds {
            return Err(Invalid::Expired);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> OwnershipRecord {
        OwnershipRecord {
            store: Store::Steam,
            account_hash: "made-up-hash".to_owned(),
            checked_at: 1_000_000,
            data_folder_id: "folder-a".to_owned(),
        }
    }

    #[test]
    fn a_fresh_record_for_the_same_folder_is_valid() {
        let now = 1_000_000 + DEFAULT_OFFLINE_SECONDS;
        assert_eq!(
            record().validate(now, "folder-a", DEFAULT_OFFLINE_SECONDS),
            Ok(())
        );
    }

    #[test]
    fn an_old_record_a_future_record_and_another_folder_are_refused() {
        let record = record();
        let late = 1_000_000 + DEFAULT_OFFLINE_SECONDS + 1;
        assert_eq!(
            record.validate(late, "folder-a", DEFAULT_OFFLINE_SECONDS),
            Err(Invalid::Expired)
        );
        assert_eq!(
            record.validate(999_999, "folder-a", DEFAULT_OFFLINE_SECONDS),
            Err(Invalid::FromTheFuture)
        );
        assert_eq!(
            record.validate(1_000_001, "folder-b", DEFAULT_OFFLINE_SECONDS),
            Err(Invalid::OtherDataFolder)
        );
    }
}
