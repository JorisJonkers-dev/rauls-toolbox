// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of the light of a room.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::stores::near::{LitRoom, ROOMS};

/// The light of a room in which a player is, under the id of its cell. It is made again when a value of the room or of its
/// template changes, and `removed` when nobody is there any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomRow;

impl Projection for RoomRow {
    type Value = LitRoom;
    type Row = LitRoom;
    const STORE: StoreKey<LitRoom> = ROOMS;

    fn row(_: FormId, room: &LitRoom, _: Forms<'_>) -> LitRoom {
        *room
    }
}
