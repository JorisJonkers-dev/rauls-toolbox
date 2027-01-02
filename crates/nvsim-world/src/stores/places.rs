// SPDX-License-Identifier: GPL-3.0-only

//! Which places were found and which were visited.

use nvdata_resolve::FormId;
use nvsim_core::{HashState, Start, StateHash, Store, StoreKey};

use crate::family::Families;
use crate::forms::mark::MarkForm;
use crate::forms::reference::find;
use crate::stores::disabled::is_start_disabled;

/// The mark of a place that was found by a player coming near.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found;

/// That it is there says it all.
impl HashState for Found {
    fn hash_state(&self, _: &mut StateHash) {}
}

/// Every place that was found, by the reference of its mark. [`Discover`](crate::Discover) alone writes it in play,
/// and a place that one player finds is found for all: the choice taken in `docs/design/co-op.md`, open to change. A
/// mark whose record says it is visible from the start is in it from the start, without an event.
pub const FOUND: StoreKey<Found> = StoreKey::new("world.found");

/// The mark of a place that was visited by a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visited;

/// That it is there says it all.
impl HashState for Visited {
    fn hash_state(&self, _: &mut StateHash) {}
}

/// Every place that was visited, by the reference of its mark. [`Discover`](crate::Discover) alone writes it, and it
/// is shared by the same choice as [`FOUND`].
pub const VISITED: StoreKey<Visited> = StoreKey::new("world.visited");

/// Adds the stores of this file. The build calls it.
///
/// A mark whose record says it is visible from the start is found when the game starts, without an event: claim C12
/// of `specs/world/places.md`. One that is switched off then is not, and that is decided by its enable parent when it
/// has one, not by its own flag alone.
pub fn register(start: &mut Start<'_>) {
    let forms = start.forms();
    let families = Families::new(forms);
    let visible = forms.ids_of::<MarkForm>().filter(|id| {
        let mark = forms
            .get::<MarkForm>(*id)
            .and_then(|form| form.mark.as_ref());
        let Some(mark) = mark else { return false };
        if !mark.visible {
            return false;
        }
        find(forms, *id).is_some() && !is_start_disabled(forms, &families, *id)
    });
    start.store(FOUND, visible.map(|id| (id, Found)));
    start.store(VISITED, []);
}

/// Whether this place was found.
#[must_use]
pub fn is_found(found: &Store<Found>, place: FormId) -> bool {
    found.get(place).is_some()
}

/// Whether this place was visited.
#[must_use]
pub fn is_visited(visited: &Store<Visited>, place: FormId) -> bool {
    visited.get(place).is_some()
}
