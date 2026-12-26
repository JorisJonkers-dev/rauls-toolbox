// SPDX-License-Identifier: GPL-3.0-only

//! The ownership record and its validation.
//!
//! The engine starts only for a player who owns the game on a store that sold it. Raul checks
//! that against the player's store account and writes the document [`Ownership`]. This crate
//! defines it and decides whether it still allows a start: [`answer`] says yes until some day, or
//! why not and what helps. Raul and the engine both ask it, so they always say the same. It has no
//! network and no store dependencies, and it reads no clock: the caller gives it the time.
//! [`RecordFile`] and [`copy_id`] are all that touches the disk.

#![forbid(unsafe_code)]

mod answer;
mod disk;
mod document;
mod folder;

pub use answer::{Allowed, Help, Refused, answer, titles};
pub use disk::{FileError, RecordFile, copy_id};
pub use document::{NotRead, Ownership, SCHEMA_VERSION};
pub use folder::{START_BYTES, data_folder_id};

use std::fmt;

use nvplay_contract::game::Game;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const DAY: u64 = 24 * 60 * 60;

/// How long a successful check stays valid without a new one: 30 days (docs/PLAN.md, decision 52).
pub const DEFAULT_OFFLINE_SECONDS: u64 = 30 * DAY;

/// After this long Raul checks again by itself, when it can.
pub const RENEW_AFTER_SECONDS: u64 = 7 * DAY;

/// This long before the end Raul says that the end comes.
pub const NOTICE_SECONDS: u64 = 7 * DAY;

/// How much earlier than the latest time that was seen a clock may be. A computer with two systems can disagree with
/// itself by some hours; more than a day is a clock that was set back.
pub const CLOCK_SLACK_SECONDS: u64 = DAY;

/// A store that sold the game.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Store {
    /// Steam.
    Steam,
    /// GOG.
    Gog,
}

/// The result of one successful ownership check: one account of one store, for one data folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnershipRecord {
    /// The store whose account was checked.
    pub store: Store,
    /// The account id, hashed with a salt that never leaves this install.
    pub account_hash: String,
    /// When the check succeeded, in seconds since the Unix epoch.
    pub checked_at: u64,
    /// The identity of the data folder the record covers, from [`data_folder_id`].
    pub data_folder_id: String,
    /// The games that the account owns.
    pub games: Vec<Game>,
}

/// Why a record does not allow the engine to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    /// Nobody has checked anything yet.
    NoRecord,
    /// The check is older than the offline period. A new check is needed.
    Expired,
    /// The check carries a time in the future, so the clock or the record is wrong.
    FromTheFuture,
    /// The clock is earlier than it was at an earlier start.
    ClockSetBack,
    /// The record covers a different data folder.
    OtherDataFolder,
    /// The account does not own a game that is needed.
    GameNotOwned,
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoRecord => "nobody has checked yet that you own the game",
            Self::Expired => "the last check that you own the game is more than 30 days old",
            Self::FromTheFuture => "the last check that you own the game has a time in the future",
            Self::ClockSetBack => "the clock of this computer is earlier than at the last start",
            Self::OtherDataFolder => "the check was made for another copy of the game",
            Self::GameNotOwned => "the account that was checked does not own the game",
        })
    }
}

impl std::error::Error for Invalid {}

impl OwnershipRecord {
    /// Decides whether this record allows a start at time `now` with the data folder
    /// `data_folder_id`. Which games it covers is for [`Ownership::allows`].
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

    /// When this record runs out, in seconds since the Unix epoch.
    #[must_use]
    pub const fn ends(&self) -> u64 {
        self.checked_at.saturating_add(DEFAULT_OFFLINE_SECONDS)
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
            games: vec![Game::ALL[0]],
        }
    }

    #[test]
    fn a_fresh_record_for_the_same_folder_is_valid() {
        let now = 1_000_000 + DEFAULT_OFFLINE_SECONDS;
        assert_eq!(
            record().validate(now, "folder-a", DEFAULT_OFFLINE_SECONDS),
            Ok(())
        );
        assert_eq!(record().ends(), now);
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
