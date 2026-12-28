// SPDX-License-Identifier: GPL-3.0-only

//! What everybody does.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Start, StoreKey};

use crate::doing::Doing;
use crate::stores::routes::ROUTES;
use crate::stores::seats::SEATS;

/// What every person does who was in an attended cell, by the reference that is his body.
pub const TASKS: StoreKey<Doing> = StoreKey::new("ai.tasks");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(TASKS, []);
}

/// This person is not in the world any more. Whoever takes a reference out of the world calls it. When it comes back, he
/// begins as somebody who was never here.
pub fn forget<E>(change: &mut Change<'_, E>, person: FormId) {
    if change.read(TASKS).get(person).is_some() {
        change.write(TASKS).remove(person);
    }
    if change.read(ROUTES).get(person).is_some() {
        change.write(ROUTES).remove(person);
    }
    if change.read(SEATS).get(person).is_some() {
        change.write(SEATS).remove(person);
    }
}
