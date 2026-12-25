// SPDX-License-Identifier: GPL-3.0-only

//! Where the scripts go on in the next tick.

use nvdata_resolve::FormId;
use nvsim_core::{Change, HashState, Start, StateHash, StoreKey};

use crate::ScriptEvent;

/// The reference whose script is the first of the next tick, when the last tick had no room for all. It has one entry
/// at most.
pub const NEXT: StoreKey<Next> = StoreKey::new("script.next");

/// Marks the entry of [`NEXT`], which says nothing but its id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Next;

impl HashState for Next {
    fn hash_state(&self, _: &mut StateHash) {}
}

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(NEXT, []);
}

/// The reference where the scripts of this tick begin, when it is not the first one.
#[must_use]
pub fn next<E>(change: &Change<'_, E>) -> Option<FormId> {
    change.read(NEXT).iter().next().map(|(id, _)| id)
}

/// Says where the next tick begins: at this reference, or at the first one. The first tick of several that have no room
/// for all says so with one event.
pub fn begin_at<E: From<ScriptEvent>>(change: &mut Change<'_, E>, reference: Option<FormId>) {
    let before = next(change);
    if before == reference {
        return;
    }
    let mut next = change.write(NEXT);
    if let Some(before) = before {
        next.remove(before);
    }
    if let Some(reference) = reference {
        next.insert(reference, Next);
        if before.is_none() {
            change.emit(ScriptEvent::Waits(reference).into());
        }
    }
}
