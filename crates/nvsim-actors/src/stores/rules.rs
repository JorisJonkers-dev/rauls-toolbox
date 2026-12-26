// SPDX-License-Identifier: GPL-3.0-only

//! The rules of the values, where a system and a function in a tick find them.

use nvdata_resolve::FormId;
use nvsim_core::{Start, Store, StoreKey, Stores, Tick};

use crate::ValueRules;

/// The rules. They belong to no form, so the store has one value, under [`HOME`]. Nothing changes them in play, and no
/// save has them: they follow from what is played and from its plugins.
pub const RULES: StoreKey<ValueRules> = StoreKey::new("actors.rules");

/// The id under which the one value stands. No form has it.
const HOME: FormId = FormId::MAX;

/// Adds the store of this file. The build calls it. Nothing is known before [`hand_in`].
pub fn register(start: &mut Start<'_>) {
    start.store(RULES, [(HOME, ValueRules::default())]);
}

/// Hands the rules in. Whoever starts a game calls it before the first tick, and again when a save is read into new
/// stores.
///
/// # Panics
///
/// Panics when [`register`] did not fill these stores, and when they were changed in a tick already.
pub fn hand_in(stores: &mut Stores, rules: ValueRules) {
    let mut store = stores.get_mut(RULES).at(Tick(0), &Start::ORIGIN);
    store.insert(HOME, rules);
}

/// The rules in this store.
pub(crate) fn of(store: &Store<ValueRules>) -> &ValueRules {
    store.get(HOME).expect("a game starts with its rules")
}
