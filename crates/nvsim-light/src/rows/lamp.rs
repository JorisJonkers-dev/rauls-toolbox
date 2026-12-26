// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a lamp near a player.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::stores::near::{HANGING, HangingLamp};

/// A lamp near a player, under the id of its reference. It is made again when it is moved, turned or switched, or when a
/// value of it changes, and `removed` when it is near nobody any more. One that is off has a row too.
///
/// What it looks like is in the [`ReferenceRow`](nvsim_world::rows::reference::ReferenceRow) of the same id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LampRow;

impl Projection for LampRow {
    type Value = HangingLamp;
    type Row = HangingLamp;
    const STORE: StoreKey<HangingLamp> = HANGING;

    fn row(_: FormId, lamp: &HangingLamp, _: Forms<'_>) -> HangingLamp {
        *lamp
    }
}
