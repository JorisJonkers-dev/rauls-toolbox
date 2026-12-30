// SPDX-License-Identifier: GPL-3.0-only

//! What the picture gets of somebody on a piece of furniture.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::forms::idle::Idle;
use crate::seat::Seat;
use crate::stores::seats::SEATS;

/// Somebody who sits, lies or leans, by the reference that is his body. Where he is and how he is turned is in his
/// `PersonRow`, as for everybody. Whoever has no row here is on his feet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatRow {
    /// The place.
    pub seat: Seat,
    /// The file with the animation in which he rests, by its path in the game. Nothing when he stands at his place.
    pub file: Option<Arc<str>>,
}

impl Projection for SeatRow {
    type Value = Seat;
    type Row = Self;
    const STORE: StoreKey<Seat> = SEATS;

    fn row(_: FormId, seat: &Seat, forms: Forms<'_>) -> Self {
        let idle = seat.pose.and_then(|pose| forms.get::<Idle>(pose));
        Self {
            seat: *seat,
            file: idle.and_then(|idle| idle.file.clone()),
        }
    }
}
