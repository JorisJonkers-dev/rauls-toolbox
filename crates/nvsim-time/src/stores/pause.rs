// SPDX-License-Identifier: GPL-3.0-only

//! Whether the player has stopped the world.

use nvsim_core::{Change, Start, Store, StoreKey, Stores, Tick};

use super::clock::HOME;

/// Whether the menu is open that stops the world, as state, because a choice in it can need a tick. It belongs to no form,
/// so the store has one value, under [`HOME`].
///
/// This domain only keeps it. Whoever joins the domains knows whether the player is alone, and lets the world rest.
pub const PAUSE: StoreKey<bool> = StoreKey::new("time.pause");

/// Adds the store of this file. The build calls it. No game starts in the menu.
pub fn register(start: &mut Start<'_>) {
    start.store(PAUSE, [(HOME, false)]);
}

/// Whether the menu is open.
#[must_use]
pub fn is_paused(store: &Store<bool>) -> bool {
    store.get(HOME) == Some(&true)
}

/// Opens or closes the menu. What it is already changes nothing.
pub fn pause<E>(change: &mut Change<'_, E>, on: bool) {
    if is_paused(change.read(PAUSE)) != on {
        change.write(PAUSE).insert(HOME, on);
    }
}

/// Closes the menu when a player loads a save that was made in it. The menu is no part of what was saved, and a world that
/// rests with nothing to be seen would never go on.
pub fn close(stores: &mut Stores) {
    if is_paused(stores.get(PAUSE)) {
        let mut pause = stores.get_mut(PAUSE).at(Tick(0), &Start::ORIGIN);
        pause.insert(HOME, false);
    }
}
