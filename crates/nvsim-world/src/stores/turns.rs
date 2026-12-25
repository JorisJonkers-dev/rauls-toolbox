// SPDX-License-Identifier: GPL-3.0-only

//! How every placed reference is turned in play.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Forms, Start, Store, StoreKey};

use crate::Turn;
use crate::forms::reference::ReferenceForm;

/// The turn of every reference that is turned otherwise than it was put first. Any other is turned as its form says: ask
/// [`turn_of`]. So a world in which nothing turns costs nothing here, however many references it has.
///
/// It has nothing to do with where the reference stands, and it stays when the reference leaves the world, because it can
/// come back.
pub const TURNS: StoreKey<Turn> = StoreKey::new("world.turns");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(TURNS, []);
}

/// How a reference is turned now. One that nobody knows is not turned.
#[must_use]
pub fn turn_of(forms: Forms<'_>, turns: &Store<Turn>, reference: FormId) -> Turn {
    let turned = turns.get(reference).copied();
    turned.unwrap_or_else(|| first(forms, reference))
}

/// How a reference was turned when it was put first.
fn first(forms: Forms<'_>, reference: FormId) -> Turn {
    let form = forms.get::<ReferenceForm>(reference);
    form.map_or(Turn::NONE, |form| form.turn)
}

/// Turns a reference that is there, and returns whether that changed something.
pub(crate) fn set_turn<E>(change: &mut Change<'_, E>, reference: FormId, to: Turn) -> bool {
    let forms = change.forms();
    let is_new = turn_of(forms, change.read(TURNS), reference) != to;
    if is_new {
        if first(forms, reference) == to {
            change.write(TURNS).remove(reference);
        } else {
            change.write(TURNS).insert(reference, to);
        }
    }
    is_new
}
