// SPDX-License-Identifier: GPL-3.0-only

//! What holds a body in the world.

pub use nvsim_physics::{PhysicsCommand as Command, PhysicsEvent as Event};

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_actors::Wish as Wants;
use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::stores::wishes::{self, WISHES};
use nvsim_ai::stores::seats::SEATS;
use nvsim_core::{Access, Change};
use nvsim_physics::stores::motion::MOTION;
use nvsim_physics::{Around, CellKey, Contents, Move, Moving, PhysicsSection, Wish};
use nvsim_time::stores::rate::{RATE, rate};
use nvsim_world::forms::reference::{ReferenceForm, find};
use nvsim_world::stores::attended::{CENTRES, Near, SIDE};
use nvsim_world::stores::positions::{POSITIONS, move_reference};
use nvsim_world::{Position, Space};

use crate::ground::{Ground, moves_at, room_of};
use crate::parts::{Kept, Phase};
use crate::{Event as Any, Parts};

/// The answers of the other domains to the mover.
struct World(Arc<Ground>);

impl Around<Any> for World {
    fn access(&self, access: Access) -> Access {
        let access = Ground::reads(access).writes(POSITIONS);
        let access = access.reads(WISHES).reads(PLAYERS).reads(RATE);
        access.reads(CENTRES).reads(SIDE).reads(SEATS)
    }

    /// Whoever is far from every player stands still, and so does who is switched off. Whoever sits or lies is held by the
    /// furniture: he is where its mark says, which can be inside of the solid shapes of the piece.
    fn bodies(&self, change: &Change<'_, Any>) -> Option<Vec<Moving>> {
        self.0.look(change);
        let near = Near::of(change.read(CENTRES), change.read(SIDE));
        let bodies = wishes::bodies(change).into_iter();
        let moving = bodies.filter_map(|(id, _, wish)| {
            if change.read(SEATS).get(id).is_some() {
                return None;
            }
            let (space, at) = moves_at(change, &near, id)?;
            let rests = rests_where_it_was_put(change, id, (space, at), wish);
            (!rests).then(|| moving(id, space, at, wish))
        });
        Some(moving.collect())
    }

    fn contents(&self, change: &Change<'_, Any>, cell: CellKey) -> Contents {
        self.0.contents(change, cell)
    }

    fn seconds(&self, change: &Change<'_, Any>) -> f32 {
        rate(change).seconds_per_tick()
    }

    fn moved(&self, change: &mut Change<'_, Any>, body: FormId, to: [f32; 3]) {
        // It is there, because it was in the list, and what the mover gives is a place.
        let _ = move_reference(change, body, to);
    }
}

/// A body with its wish, as the mover wants it.
fn moving(id: FormId, space: Space, at: Position, wish: Wants) -> Moving {
    let (space, room) = room_of(space);
    let (walk, jump) = (wish.over_ground(), wish.jump);
    Moving {
        id,
        space,
        room,
        at: at.xyz(),
        wish: Wish { walk, jump },
    }
}

/// Whether this is somebody whom no player plays, who stands where the plugin has put them and wants to stay there.
///
/// Nothing moves them, and that costs nothing. It is also what the plugin says: a place that is a little above the floor or
/// a seat is meant like that. From the first step on they are a body like any other.
fn rests_where_it_was_put(
    change: &Change<'_, Any>,
    id: FormId,
    (space, at): (Space, Position),
    wish: Wants,
) -> bool {
    let stands = wish == Wants::stand(wish.look) && change.read(MOTION).get(id).is_none();
    let is_played = || change.read(PLAYERS).get(id).is_some();
    let put = |form: &ReferenceForm| form.space == Some(space) && form.position == at;
    stands && !is_played() && find(change.forms(), id).is_some_and(put)
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    parts.stores.push(nvsim_physics::stores::register);
    parts.systems_from.push((Phase::Moves, |given| {
        let world = World(Arc::clone(given.ground));
        let (rules, cache) = (*given.ground.rules(), Arc::clone(given.ground.cache()));
        Some(Box::new(Move::new(world, rules, cache)))
    }));
    parts.sections.push(Kept::of::<PhysicsSection>());
}
