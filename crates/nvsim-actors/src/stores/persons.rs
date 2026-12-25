// SPDX-License-Identifier: GPL-3.0-only

//! What is shown of every person in the world.

use nvsim_core::{HashState, Start, StateHash, StoreKey};

use crate::rows::person::PersonRow;

/// The row of every person in the world, by the reference that is their body. A row is made from one store, and what it
/// says comes from several, so it is put together here. A person who is not in the world has no row.
///
/// One system of this crate writes it, in every tick, and nothing else may: what somebody else writes here is wrong on
/// one machine alone, and no comparison finds it. Nothing in the simulation reads it.
pub const PERSONS: StoreKey<PersonRow> = StoreKey::new("actors.persons");

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(PERSONS, []);
}

/// None of it is state. Where a person is, how they look, move and stand and who plays them follow from other stores, which
/// two machines compare already. The two counters belong to the readers of one machine.
impl HashState for PersonRow {
    fn hash_state(&self, _: &mut StateHash) {}
}
