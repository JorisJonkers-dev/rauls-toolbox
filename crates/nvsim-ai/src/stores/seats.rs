// SPDX-License-Identifier: GPL-3.0-only

//! Who is on which piece of furniture.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Start, StoreKey};

use crate::seat::Seat;

/// Everybody who sits, lies or leans somewhere, by the reference that is his body.
pub const SEATS: StoreKey<Seat> = StoreKey::new("ai.seats");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(SEATS, []);
}

/// This person is not on a piece of furniture any more, so somebody else can have the mark. He is not put anywhere: whoever lets
/// him fall off it calls it.
pub fn leave<E>(change: &mut Change<'_, E>, person: FormId) {
    if change.read(SEATS).get(person).is_some() {
        change.write(SEATS).remove(person);
    }
}

/// The marks of this piece of furniture on which somebody is, besides this person.
#[must_use]
pub fn taken<E>(change: &Change<'_, E>, furniture: FormId, person: FormId) -> Vec<u8> {
    let seats = change.read(SEATS).iter();
    let others = seats.filter(|(id, seat)| *id != person && seat.furniture == furniture);
    others.map(|(_, seat)| seat.mark).collect()
}
