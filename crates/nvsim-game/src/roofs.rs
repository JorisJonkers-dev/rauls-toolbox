// SPDX-License-Identifier: GPL-3.0-only

//! [`Roofs`]: what a place has above it.

use std::sync::Arc;

use nvsim_physics::{CellKey, Solids};
use nvsim_world::Space;

use crate::Simulation;
use crate::ground::room_of;

/// What stands in the cell of a place and in those around it, seen from above.
///
/// It exists for whoever draws something that comes from the sky and ends on what is solid, such as rain on a roof. It is as things
/// were when it was asked for, cheap to clone, and another thread can ask it.
#[derive(Debug, Clone, Default)]
pub struct Roofs(Vec<Arc<Solids>>);

impl Roofs {
    /// How high the highest thing is over or under a place on the map, in units of a plugin file. Nothing where no thing stands. The
    /// ground is no thing.
    #[must_use]
    pub fn top(&self, at: [f32; 2]) -> Option<f32> {
        let tops = self.0.iter().filter_map(|solids| solids.top_of_things(at));
        tops.reduce(f32::max)
    }
}

/// Two are equal when nothing was put there, taken away or moved between them.
impl PartialEq for Roofs {
    fn eq(&self, other: &Self) -> bool {
        let pairs = self.0.iter().zip(&other.0);
        self.0.len() == other.0.len() && { pairs }.all(|(one, other)| Arc::ptr_eq(one, other))
    }
}

impl Simulation {
    /// The roofs around a place now, whether the world rests or not.
    ///
    /// Near a player all of it is there already, because the tick needed it. Elsewhere it is made here.
    #[must_use]
    pub fn roofs_around(&self, space: Space, place: [f32; 3]) -> Roofs {
        let (space, room) = room_of(space);
        let Some(cell) = CellKey::at(space, room, place) else {
            return Roofs::default();
        };
        let world = self.sim.world();
        self.ground.look(world);
        Roofs(self.ground.around(world, cell))
    }
}
