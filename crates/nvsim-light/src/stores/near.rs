// SPDX-License-Identifier: GPL-3.0-only

//! The light near the players: what all other stores say together, for whoever draws and for whoever has to see.

use nvdata_resolve::FormId;
use nvsim_core::{HashState, Start, StateHash, StoreKey};
use nvsim_world::{Position, Space, Turn};

use crate::{Lamp, RoomLight};

/// The light of every room in which a player is, by the cell. [`NearLight`](crate::NearLight) alone writes it.
pub const ROOMS: StoreKey<LitRoom> = StoreKey::new("light.rooms");

/// Every lamp that hangs near a player, by its reference: in one of the cells that [`Near`] has. One that is off is here
/// too. [`NearLight`](crate::NearLight) alone writes it.
///
/// [`Near`]: nvsim_world::stores::attended::Near
pub const HANGING: StoreKey<HangingLamp> = StoreKey::new("light.hanging");

/// Every lamp that is in another cell than the one in which its plugin hangs it, or that was hung in play.
/// [`NearLight`](crate::NearLight) alone writes it, and finds all others by their first cell.
pub(crate) const STRAYS: StoreKey<Stray> = StoreKey::new("light.strays");

/// Adds the stores of this file. The build calls it.
///
/// Nobody plays yet, so nothing is near a player, and every lamp is where its plugin hangs it.
pub fn register(start: &mut Start<'_>) {
    start.store(ROOMS, []);
    start.store(HANGING, []);
    start.store(STRAYS, []);
}

/// The light of a room as it is now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LitRoom {
    /// Its values, with those of its template. Nothing when neither the room nor a template says anything: then whoever
    /// draws takes a light of their own.
    pub light: Option<RoomLight>,
    /// Whether it behaves like the outside. Then the light of its weather takes the place of this one: claim C6.
    pub is_like_outside: bool,
}

impl HashState for LitRoom {
    fn hash_state(&self, hash: &mut StateHash) {
        let Self {
            light,
            is_like_outside,
        } = self;
        hash.put(light);
        hash.put(is_like_outside);
    }
}

/// A lamp that hangs somewhere, as it is now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HangingLamp {
    /// Which lamp it is.
    pub lamp: FormId,
    /// How it shines, with the own radius of this place when it has one: claim C21.
    pub shines: Lamp,
    /// Whether it shines at all: its reference is switched on, and the lamp has no mark to start off (claim C19).
    pub is_on: bool,
    /// What gives the glow of its model its colour, when that is not the lamp itself: claim C24.
    pub glow: Option<FormId>,
    /// What its position counts in.
    pub space: Space,
    /// Where it hangs.
    pub position: Position,
    /// How it is turned, which is where a spot points.
    pub turn: Turn,
}

impl HashState for HangingLamp {
    fn hash_state(&self, hash: &mut StateHash) {
        let Self {
            lamp,
            shines,
            is_on,
            glow,
            space,
            position,
            turn,
        } = self;
        hash.put(lamp);
        hash.put(shines);
        hash.put(is_on);
        hash.put(glow);
        hash.put(space);
        hash.put(position);
        hash.put(turn);
    }
}

/// The mark of a lamp that is not where its plugin hangs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stray;

/// That it is there says it all.
impl HashState for Stray {
    fn hash_state(&self, _: &mut StateHash) {}
}
