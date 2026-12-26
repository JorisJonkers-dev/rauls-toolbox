// SPDX-License-Identifier: GPL-3.0-only

//! What holds a body in the world.

pub use nvsim_physics::{PhysicsCommand as Command, PhysicsEvent as Event};

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_actors::stores::wishes::{self, WISHES};
use nvsim_core::{Access, Change, Forms};
use nvsim_physics::{
    Around, CellKey, Contents, Move, Moving, PhysicsSection, Rules, SolidsCache, Wish,
};
use nvsim_world::Space;
use nvsim_world::forms::cell::CellForm;
use nvsim_world::forms::land::LandForm;
use nvsim_world::stores::attended::{CENTRES, Near, SIDE};
use nvsim_world::stores::positions::{POSITIONS, move_reference};
use nvsim_world::stores::spaces::{SPACES, space_of};

use crate::Parts;
use crate::parts::{Kept, Phase};

/// The answers of the other domains to the mover.
struct World {
    /// The ground of every cell. Nothing in play changes it, so it is worked out once.
    cells: BTreeMap<CellKey, Contents>,
}

/// The ground of every cell that has some. Of two lands of one cell the one with the highest id counts, as in the rows.
fn cells(forms: Forms<'_>) -> BTreeMap<CellKey, Contents> {
    let lands = forms.ids_of::<LandForm>().filter_map(|id| {
        let land = forms.get::<LandForm>(id)?;
        let CellForm { space, grid } = *forms.get(land.cell?)?;
        let Space::World(space) = space else {
            return None;
        };
        let cell = CellKey {
            space,
            grid: Some(grid?),
        };
        let contents = Contents {
            land: Some(Arc::clone(land.ground.heights())),
            things: Arc::default(),
        };
        Some((cell, contents))
    });
    lands.collect()
}

impl Around<crate::Event> for World {
    fn access(&self, access: Access) -> Access {
        let access = access.writes(POSITIONS).reads(WISHES);
        access.reads(CENTRES).reads(SIDE).reads(SPACES)
    }

    /// Whoever is far from every player stands still.
    fn bodies(&self, change: &Change<'_, crate::Event>) -> Option<Vec<Moving>> {
        let (forms, spaces) = (change.forms(), change.read(SPACES));
        let near = Near::of(change.read(CENTRES), change.read(SIDE));
        let bodies = wishes::bodies(change).into_iter();
        let moving = bodies.filter_map(|(id, at, wish)| {
            // A body in no space stands nowhere, so nothing can hold it.
            let space = space_of(forms, spaces, id)?;
            if !near.holds(space, at) {
                return None;
            }
            let (space, room) = match space {
                Space::World(space) => (space, false),
                Space::Inside(cell) => (cell, true),
            };
            let (walk, jump) = (wish.over_ground(), wish.jump);
            let (at, wish) = (at.xyz(), Wish { walk, jump });
            Some(Moving {
                id,
                space,
                room,
                at,
                wish,
            })
        });
        Some(moving.collect())
    }

    fn contents(&self, _: &Change<'_, crate::Event>, cell: CellKey) -> Contents {
        self.cells.get(&cell).cloned().unwrap_or_default()
    }

    fn moved(&self, change: &mut Change<'_, crate::Event>, body: FormId, to: [f32; 3]) {
        // It is there, because it was in the list, and what the mover gives is a place.
        let _ = move_reference(change, body, to);
    }
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    parts.stores.push(nvsim_physics::stores::register);
    parts.systems_from.push((Phase::Moves, |given| {
        let world = World {
            cells: cells(given.forms),
        };
        let cache = Arc::new(SolidsCache::new());
        Some(Box::new(Move::new(world, Rules::default(), cache)))
    }));
    parts.sections.push(Kept::of::<PhysicsSection>());
}
