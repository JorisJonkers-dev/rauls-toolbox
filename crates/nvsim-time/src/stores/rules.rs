// SPDX-License-Identifier: GPL-3.0-only

//! The rules of this domain that come from the settings of the game.

use nvsim_core::{HashState, Start, StateHash, Store, StoreKey, Stores, Tick};

use super::clock::HOME;

/// The rules, under [`HOME`]. Nothing changes them in play, and no save has them: they follow from what is played and
/// from its plugins.
pub const RULES: StoreKey<TimeRules> = StoreKey::new("time.rules");

/// The rules of this domain that are not the same in every game. This crate knows no game and reads no setting: whoever
/// starts a game makes them once and hands them in with [`hand_in`]. By default nothing is known.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TimeRules {
    /// After how many whole hours of the game a cell expires. `[documented]`, claim C7 of
    /// `specs/world/time-and-cell-reset.md`: the setting [`TimeRules::HOURS_TO_RESPAWN`]. When nobody knows it, no cell
    /// expires by itself, and one that a script marks still does.
    pub hours_to_respawn: Option<u32>,
}

impl TimeRules {
    /// The setting that [`TimeRules::hours_to_respawn`] is.
    pub const HOURS_TO_RESPAWN: &str = "iHoursToRespawnCell";

    /// The hours that a number of that setting stands for. A number below 0 is none: no page says what the original does
    /// with one.
    #[must_use]
    pub fn hours(number: i32) -> Option<u32> {
        u32::try_from(number).ok()
    }
}

impl HashState for TimeRules {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.hours_to_respawn);
    }
}

/// Adds the store of this file. The build calls it. Nothing is known before [`hand_in`].
pub fn register(start: &mut Start<'_>) {
    start.store(RULES, [(HOME, TimeRules::default())]);
}

/// Hands the rules in. Whoever starts a game calls it before the first tick, and again when a save is read into new
/// stores.
///
/// # Panics
///
/// Panics when [`register`] did not fill these stores, and when they were changed in a tick already.
pub fn hand_in(stores: &mut Stores, rules: TimeRules) {
    let mut store = stores.get_mut(RULES).at(Tick(0), &Start::ORIGIN);
    store.insert(HOME, rules);
}

/// The rules in this store.
pub(crate) fn of(store: &Store<TimeRules>) -> TimeRules {
    *store.get(HOME).expect("a game starts with its rules")
}
