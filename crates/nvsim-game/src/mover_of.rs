// SPDX-License-Identifier: GPL-3.0-only

//! [`MoverOf`]: how a body would move if a tick were made now.

use std::fmt;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_actors::stores::wishes::WISHES;
use nvsim_physics::{CellKey, Rules, Solids};
use nvsim_time::stores::rate::rate_in;
use nvsim_world::stores::attended::{CENTRES, Near, SIDE};

use crate::Simulation;
use crate::ground::{Ground, moves_at, room_of};
use crate::rest::rests;

/// How the next tick would move a body: what [`step_body`](nvsim_physics::step_body) needs beside the body and its wish.
///
/// It exists for a program that shows a body before the simulation has moved it, as a guest of a session does with his own.
/// Everything in it is what the mover of the simulation itself takes, so both come to the same bits.
pub struct MoverOf<'a> {
    /// What the place of the body counts in: a worldspace, or a cell that is a room of its own.
    pub space: FormId,
    /// Whether the space is such a room, which has no grid.
    pub room: bool,
    /// The numbers of a body.
    pub rules: Rules,
    /// How long a tick is, in seconds.
    pub seconds: f32,
    simulation: &'a Simulation,
}

impl fmt::Debug for MoverOf<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MoverOf")
            .field("space", &self.space)
            .field("room", &self.room)
            .field("rules", &self.rules)
            .field("seconds", &self.seconds)
            .finish_non_exhaustive()
    }
}

impl MoverOf<'_> {
    /// What is solid in a cell and around it now.
    #[must_use]
    pub fn around(&self, cell: CellKey) -> Vec<Arc<Solids>> {
        self.ground().around(self.simulation.sim.world(), cell)
    }

    fn ground(&self) -> &Ground {
        &self.simulation.ground
    }
}

impl Simulation {
    /// How this body would move if a tick were made now. Nothing while the world rests, and for whoever has no body, is
    /// switched off, or is far from every player.
    #[must_use]
    pub fn mover_of(&self, body: FormId) -> Option<MoverOf<'_>> {
        let world = self.sim.world();
        let stores = world.stores();
        if rests(world) || stores.get(WISHES).get(body).is_none() {
            return None;
        }
        let near = Near::of(stores.get(CENTRES), stores.get(SIDE));
        let (space, _) = moves_at(world, &near, body)?;
        let (space, room) = room_of(space);
        self.ground.look(world);
        Some(MoverOf {
            space,
            room,
            rules: *self.ground.rules(),
            seconds: rate_in(stores).seconds_per_tick(),
            simulation: self,
        })
    }
}
