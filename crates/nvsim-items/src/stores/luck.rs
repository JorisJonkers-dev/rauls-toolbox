// SPDX-License-Identifier: GPL-3.0-only

//! The random numbers in play.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Start, Store, StoreKey};

use crate::Luck;

/// The random numbers. They belong to no form, so the store has one value, under [`HOME`].
pub const LUCK: StoreKey<Luck> = StoreKey::new("items.luck");

/// The id under which the one value stands. No form has it.
pub const HOME: FormId = FormId::MAX;

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(LUCK, [(HOME, Luck::default())]);
}

/// Begins the random numbers of a seed. What was worked out already stays.
pub fn set_seed<E>(change: &mut Change<'_, E>, seed: u64) {
    let level = luck(change.read(LUCK)).level;
    let drawn = 0;
    change.write(LUCK).insert(HOME, Luck { seed, drawn, level });
}

/// Sets the level that counts for whatever is looked into from now on. The domain that knows the level of the player
/// calls it.
pub fn set_level<E>(change: &mut Change<'_, E>, level: u32) {
    let luck = luck(change.read(LUCK));
    if luck.level != level {
        change.write(LUCK).insert(HOME, Luck { level, ..luck });
    }
}

/// The random numbers as they are.
pub(crate) fn luck(store: &Store<Luck>) -> Luck {
    store.get(HOME).copied().unwrap_or_default()
}
