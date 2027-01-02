// SPDX-License-Identifier: GPL-3.0-only

//! The rules of the values and of the levels, where a system and a function in a tick find them.

use nvdata_resolve::FormId;
use nvsim_core::{Start, Store, StoreKey, Stores, Tick};

use crate::{LevelRules, ValueRules};

/// The rules of the values. They belong to no form, so the store has one value, under [`HOME`]. Nothing changes them in
/// play, and no save has them: they follow from what is played and from its plugins.
pub const RULES: StoreKey<ValueRules> = StoreKey::new("actors.rules");

/// The rules of the levels, under [`HOME`], as [`RULES`] is for the values.
pub const LEVEL_RULES: StoreKey<LevelRules> = StoreKey::new("actors.level-rules");

/// The id under which the one value stands. No form has it.
const HOME: FormId = FormId::MAX;

/// Adds the stores of this file. The build calls it. Nothing is known before [`hand_in`] and [`hand_in_levels`].
pub fn register(start: &mut Start<'_>) {
    start.store(RULES, [(HOME, ValueRules::default())]);
    start.store(LEVEL_RULES, [(HOME, LevelRules::default())]);
}

/// Hands the rules of the values in. Whoever starts a game calls it before the first tick, and again when a save is
/// read into new stores.
///
/// # Panics
///
/// Panics when [`register`] did not fill these stores, and when they were changed in a tick already.
pub fn hand_in(stores: &mut Stores, rules: ValueRules) {
    let mut store = stores.get_mut(RULES).at(Tick(0), &Start::ORIGIN);
    store.insert(HOME, rules);
}

/// Hands the rules of the levels in. Whoever starts a game calls it before the first tick, and again when a save is
/// read into new stores.
///
/// # Panics
///
/// Panics when [`register`] did not fill these stores, and when they were changed in a tick already.
pub fn hand_in_levels(stores: &mut Stores, rules: LevelRules) {
    let mut store = stores.get_mut(LEVEL_RULES).at(Tick(0), &Start::ORIGIN);
    store.insert(HOME, rules);
}

/// The rules of the values in this store.
pub(crate) fn of(store: &Store<ValueRules>) -> &ValueRules {
    store.get(HOME).expect("a game starts with its rules")
}

/// The rules of the levels in this store.
pub(crate) fn of_levels(store: &Store<LevelRules>) -> LevelRules {
    *store.get(HOME).expect("a game starts with its rules")
}
