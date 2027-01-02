// SPDX-License-Identifier: GPL-3.0-only

//! The document that Raul writes and the engine reads.

use std::fmt;

use nvplay_contract::game::Game;
use serde::{Deserialize, Serialize};

use crate::{
    CLOCK_SLACK_SECONDS, DEFAULT_OFFLINE_SECONDS, Invalid, OwnershipRecord, RENEW_AFTER_SECONDS,
    Store,
};

/// The version of the document.
pub const SCHEMA_VERSION: u32 = 1;

/// A text that is no document of this version. It does not repeat anything of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotRead;

impl fmt::Display for NotRead {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the ownership record cannot be read")
    }
}

impl std::error::Error for NotRead {}

/// Every check that still counts. A player can own one game on one store and the other game on another, and can have more
/// than one copy of a game on the disk, so there is a record for each store and data folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ownership {
    /// The version of the document.
    pub schema_version: u32,
    /// The latest time that Raul or the engine has seen, in seconds since the Unix epoch.
    pub latest_time_seen: u64,
    /// The checks.
    pub records: Vec<OwnershipRecord>,
    /// Set only by [`Ownership::for_tests`].
    #[cfg(all(feature = "test-record", debug_assertions))]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) counts_for_all: bool,
}

impl Default for Ownership {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            latest_time_seen: 0,
            records: Vec::new(),
            #[cfg(all(feature = "test-record", debug_assertions))]
            counts_for_all: false,
        }
    }
}

impl Ownership {
    /// The record for tests: it allows every game, every copy and every day. A program that is built without the feature
    /// `test-record`, or without debug assertions, reads it as a document without a check. No release has either, and
    /// `cargo xtask deps` keeps it so.
    #[cfg(all(feature = "test-record", debug_assertions))]
    #[must_use]
    pub fn for_tests() -> Self {
        Self {
            counts_for_all: true,
            ..Self::default()
        }
    }

    /// Reads the document.
    ///
    /// # Errors
    ///
    /// Returns [`NotRead`] when the text is no document, or one of a version that this program does not know.
    pub fn from_json(text: &str) -> Result<Self, NotRead> {
        let read: Self = serde_json::from_str(text).map_err(|_| NotRead)?;
        if read.schema_version == SCHEMA_VERSION {
            Ok(read)
        } else {
            Err(NotRead)
        }
    }

    /// The document as text.
    #[must_use]
    pub fn to_json(&self) -> String {
        // Numbers, texts and lists always have a JSON.
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }

    /// Whether the clock was set back since the last start, so that nobody can say how old a check is.
    #[must_use]
    pub const fn is_clock_set_back(&self, now: u64) -> bool {
        now.saturating_add(CLOCK_SLACK_SECONDS) < self.latest_time_seen
    }

    /// The time that counts at `now`: it never goes back.
    const fn time(&self, now: u64) -> u64 {
        if now < self.latest_time_seen {
            self.latest_time_seen
        } else {
            now
        }
    }

    /// Decides whether a start at time `now` with the data folder `data_folder_id` is allowed for all of `games`. They may
    /// be covered by different records. Gives the time until which it is.
    ///
    /// # Errors
    ///
    /// Returns [`Invalid`] with the reason for the first game that is not covered.
    pub fn allows(&self, now: u64, data_folder_id: &str, games: &[Game]) -> Result<u64, Invalid> {
        self.until(now, Some(data_folder_id), games)
    }

    /// Until when a start of `games` is allowed: with the copy `data_folder_id`, or with the copy for which it is allowed
    /// longest, before anybody looks which one it is.
    pub(crate) fn until(
        &self,
        now: u64,
        data_folder_id: Option<&str>,
        games: &[Game],
    ) -> Result<u64, Invalid> {
        self.may_allow(now)?;
        let ends = games
            .iter()
            .map(|&game| self.covers(self.time(now), data_folder_id, game))
            .collect::<Result<Vec<_>, _>>()?;
        ends.into_iter().min().ok_or(Invalid::GameNotOwned)
    }

    /// Whether there is a record at all, and a clock that says how old it is.
    pub(crate) const fn may_allow(&self, now: u64) -> Result<(), Invalid> {
        if self.records.is_empty() {
            Err(Invalid::NoRecord)
        } else if self.is_clock_set_back(now) {
            Err(Invalid::ClockSetBack)
        } else {
            Ok(())
        }
    }

    /// Which of `games` no account owns that was checked.
    pub(crate) fn missing(&self, games: &[Game]) -> Vec<Game> {
        let is_owned = |game: &Game| self.records.iter().any(|own| own.games.contains(game));
        games
            .iter()
            .copied()
            .filter(|game| !is_owned(game))
            .collect()
    }

    /// Until when one game is covered, for one copy or for any.
    fn covers(&self, now: u64, copy: Option<&str>, game: Game) -> Result<u64, Invalid> {
        let (mut end, mut why) = (None, Invalid::GameNotOwned);
        let owns = |record: &&OwnershipRecord| record.games.contains(&game);
        for record in self.records.iter().filter(owns) {
            let copy = copy.unwrap_or(&record.data_folder_id);
            match record.validate(now, copy, DEFAULT_OFFLINE_SECONDS) {
                Ok(()) => end = end.max(Some(record.ends())),
                // A check of this folder that ran out says more than one of another folder.
                Err(Invalid::OtherDataFolder) if why != Invalid::GameNotOwned => {}
                Err(reason) => why = reason,
            }
        }
        end.ok_or(why)
    }

    /// Whether it is time to check again: a record is older than [`RENEW_AFTER_SECONDS`], or the clock was set back.
    #[must_use]
    pub fn is_due(&self, now: u64) -> bool {
        self.is_clock_set_back(now)
            || self.records.iter().any(|record| {
                self.time(now).saturating_sub(record.checked_at) > RENEW_AFTER_SECONDS
            })
    }

    /// Takes what a check of `store` at time `now` found in place of what an earlier check of it found. The clock is taken
    /// as it is now, also when it was set back: the store has just been asked.
    pub fn checked(&mut self, store: Store, now: u64, records: Vec<OwnershipRecord>) {
        self.forget(store);
        self.records.extend(records);
        self.records
            .sort_by(|a, b| (a.store, &a.data_folder_id).cmp(&(b.store, &b.data_folder_id)));
        let others = self.records.iter().filter(|record| record.store != store);
        let others = others.map(|record| record.checked_at).max();
        self.latest_time_seen = if self.is_clock_set_back(now) {
            now.max(others.unwrap_or(0))
        } else {
            self.time(now)
        };
    }

    /// Remembers that somebody looked at the time `now`. Gives whether that changed the document.
    pub fn seen(&mut self, now: u64) -> bool {
        let later = now > self.latest_time_seen;
        if later {
            self.latest_time_seen = now;
        }
        later
    }

    /// Drops the records of `store`.
    pub fn forget(&mut self, store: Store) {
        self.records.retain(|record| record.store != store);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 24 * 60 * 60;
    const DAY_ONE: u64 = 1_700_000_000;
    const ONE: Game = Game::ALL[0];
    const TWO: Game = Game::ALL[1];

    fn record(store: Store, checked_at: u64, folder: &str, games: &[Game]) -> OwnershipRecord {
        OwnershipRecord {
            store,
            account_hash: "made-up-hash".to_owned(),
            checked_at,
            data_folder_id: folder.to_owned(),
            games: games.to_vec(),
        }
    }

    fn checked(store: Store, at: u64, folder: &str, games: &[Game]) -> Ownership {
        let mut ownership = Ownership::default();
        ownership.checked(store, at, vec![record(store, at, folder, games)]);
        ownership
    }

    #[test]
    fn a_check_allows_a_start_for_thirty_days_and_not_a_second_longer() {
        let mine = checked(Store::Steam, DAY_ONE, "a", &[ONE]);
        let end = DAY_ONE + 30 * DAY;
        assert_eq!(mine.allows(DAY_ONE, "a", &[ONE]), Ok(end));
        assert_eq!(mine.allows(end, "a", &[ONE]), Ok(end));
        assert_eq!(mine.allows(end + 1, "a", &[ONE]), Err(Invalid::Expired));
        assert_eq!(
            Ownership::default().allows(DAY_ONE, "a", &[ONE]),
            Err(Invalid::NoRecord)
        );
    }

    #[test]
    fn another_folder_another_game_and_no_game_at_all_are_refused() {
        let mine = checked(Store::Gog, DAY_ONE, "a", &[ONE]);
        for (folder, games, why) in [
            ("b", &[ONE][..], Invalid::OtherDataFolder),
            ("a", &[TWO][..], Invalid::GameNotOwned),
            ("a", &[ONE, TWO][..], Invalid::GameNotOwned),
            ("a", &[][..], Invalid::GameNotOwned),
        ] {
            assert_eq!(mine.allows(DAY_ONE, folder, games), Err(why), "{games:?}");
        }
    }

    #[test]
    fn two_games_in_one_may_come_from_two_stores_and_the_first_end_counts() {
        let mut mine = checked(Store::Steam, DAY_ONE, "a", &[ONE]);
        let later = DAY_ONE + 5 * DAY;
        let two = record(Store::Gog, later, "a", &[TWO]);
        mine.checked(Store::Gog, later, vec![two]);
        assert_eq!(mine.allows(later, "a", &[ONE, TWO]), Ok(DAY_ONE + 30 * DAY));
        mine.forget(Store::Gog);
        assert_eq!(
            mine.allows(later, "a", &[ONE, TWO]),
            Err(Invalid::GameNotOwned)
        );
        assert!(mine.allows(later, "a", &[ONE]).is_ok());
    }

    #[test]
    fn a_folder_that_ran_out_is_told_before_a_folder_that_was_never_checked() {
        for order in [["a", "b"], ["b", "a"]] {
            let mut mine = Ownership::default();
            let records = order.map(|folder| record(Store::Steam, DAY_ONE, folder, &[ONE]));
            mine.checked(Store::Steam, DAY_ONE, records.to_vec());
            let late = DAY_ONE + 31 * DAY;
            assert_eq!(mine.allows(late, "a", &[ONE]), Err(Invalid::Expired));
            assert_eq!(
                mine.allows(late, "c", &[ONE]),
                Err(Invalid::OtherDataFolder)
            );
        }
    }

    #[test]
    fn a_clock_that_was_set_back_does_not_extend_the_period_and_a_new_check_heals_it() {
        let mut mine = checked(Store::Steam, DAY_ONE, "a", &[ONE]);
        let late = DAY_ONE + 29 * DAY;
        assert!(mine.seen(late) && !mine.seen(late) && !mine.seen(DAY_ONE));
        // Some hours are a computer that disagrees with itself. The time stands still for them and does not go back.
        let hours = late - DAY / 2;
        assert_eq!(mine.allows(hours, "a", &[ONE]), Ok(DAY_ONE + 30 * DAY));
        let back = DAY_ONE + 2 * DAY;
        assert_eq!(mine.allows(back, "a", &[ONE]), Err(Invalid::ClockSetBack));
        assert!(mine.is_due(back));
        let again = record(Store::Steam, back, "a", &[ONE]);
        mine.checked(Store::Steam, back, vec![again]);
        assert_eq!(mine.allows(back, "a", &[ONE]), Ok(back + 30 * DAY));
        assert!(!mine.is_due(back));
    }

    #[test]
    fn it_is_due_after_a_week() {
        let mine = checked(Store::Steam, DAY_ONE, "a", &[ONE]);
        assert!(!mine.is_due(DAY_ONE + 7 * DAY));
        assert!(mine.is_due(DAY_ONE + 7 * DAY + 1));
        assert!(!Ownership::default().is_due(DAY_ONE));
    }

    #[test]
    fn a_new_check_of_a_store_replaces_all_that_it_said_before() {
        let mut mine = checked(Store::Steam, DAY_ONE, "a", &[ONE]);
        mine.checked(Store::Steam, DAY_ONE + DAY, Vec::new());
        assert_eq!(
            mine.allows(DAY_ONE + DAY, "a", &[ONE]),
            Err(Invalid::NoRecord)
        );
    }

    #[test]
    fn it_is_read_as_it_was_written_and_another_version_or_nonsense_is_refused() {
        let mine = checked(Store::Gog, DAY_ONE, "a", &[ONE, TWO]);
        let text = mine.to_json();
        assert_eq!(Ownership::from_json(&text), Ok(mine));
        for wrong in [
            text.replace("\"schema_version\": 1", "\"schema_version\": 2"),
            text.replace("gog", "made-up-store"),
            text.replace("fallout3", "made-up-game"),
            "{}".to_owned(),
            String::new(),
        ] {
            assert_eq!(Ownership::from_json(&wrong), Err(NotRead), "{wrong}");
        }
    }

    #[cfg(all(feature = "test-record", debug_assertions))]
    #[test]
    fn the_record_for_tests_counts_for_all() {
        assert!(Ownership::for_tests().counts_for_all);
    }
}
