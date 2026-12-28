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

/// The marks of this piece of furniture on which somebody is, besides this person.
#[must_use]
pub fn taken<E>(change: &Change<'_, E>, furniture: FormId, person: FormId) -> Vec<u8> {
    let seats = change.read(SEATS).iter();
    let others = seats.filter(|(id, seat)| *id != person && seat.furniture == furniture);
    others.map(|(_, seat)| seat.mark).collect()
}
