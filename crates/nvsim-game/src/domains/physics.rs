// SPDX-License-Identifier: GPL-3.0-only

//! What holds a body in the world, and how it falls when nothing in it does.

pub use nvsim_physics::{PhysicsCommand as Command, PhysicsEvent as Event};

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use nvdata_resolve::FormId;
use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::stores::values::VALUES;
use nvsim_actors::stores::wishes::{self, WISHES};
use nvsim_actors::{ActorValue, NOTICES, People, Wish as Wants};
use nvsim_ai::stores::seats::{SEATS, leave};
use nvsim_core::{Access, Change, SimSystem, SystemId, Tick};
use nvsim_physics::limp::{Fall, FallenSection, Hit, Limp, Stands};
use nvsim_physics::stores::fallen::{FALLEN, fall};
use nvsim_physics::stores::motion::MOTION;
use nvsim_physics::{Around, CellKey, Contents, Move, Moving, PhysicsSection, Wish};
use nvsim_time::stores::rate::{RATE, rate};
use nvsim_world::forms::reference::{ReferenceForm, find};
use nvsim_world::stores::attended::{CENTRES, Near, SIDE};
use nvsim_world::stores::positions::{POSITIONS, move_reference};
use nvsim_world::stores::turns::{TURNS, turn_of};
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
        access.reads(CENTRES).reads(SIDE).writes(SEATS)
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

    fn limp(&self, change: &Change<'_, Any>, body: FormId) -> Option<Limp> {
        let near = Near::of(change.read(CENTRES), change.read(SIDE));
        let (space, at) = moves_at(change, &near, body)?;
        let stands = stands(change, &near, body, (space, at));
        let (space, room) = room_of(space);
        let limbs = self.0.limbs(change.forms(), body);
        // Only until the fall begins: then somebody else can have the seat.
        let seat = change.read(SEATS).get(body).filter(|_| limbs.is_some());
        let on = seat.map(|seat| self.0.fell_off(change.forms(), body, seat));
        Some(Limp {
            space,
            room,
            stands,
            limbs,
            on,
        })
    }

    fn moved(&self, change: &mut Change<'_, Any>, body: FormId, to: [f32; 3]) {
        // It is there, because it was in the list, and what the mover gives is a place.
        let _ = move_reference(change, body, to);
        // Whoever falls off a chair leaves it free in the tick in which the fall begins. Nobody else has a seat here, because
        // the mover leaves them out. And whoever does not fall, because nothing can move him or nobody can read his skeleton,
        // is not moved, and keeps the seat.
        leave(change, body);
    }
}

/// How somebody stands who begins to fall. The picture has them like that as well, so the fall does not turn them round.
///
/// Whoever walks looks where they go, and whoever sits looks as their place wants it. Everybody else looks at the nearest player
/// who is so near that they notice them. When there is none, they look where they wanted to, or as the plugin has put them.
fn stands(
    change: &Change<'_, Any>,
    near: &Near,
    body: FormId,
    (space, at): (Space, Position),
) -> Stands {
    let wish = change
        .read(WISHES)
        .get(body)
        .map(|wish| wish.in_tick(change.tick()));
    let from = at.xyz();
    let far = |to: [f32; 3]| (to[0] - from[0]).powi(2) + (to[1] - from[1]).powi(2);
    let players = change.read(PLAYERS).iter().filter(|(id, _)| *id != body);
    let there = players.filter_map(|(id, _)| moves_at(change, near, id));
    let there = there
        .filter(|(other, _)| *other == space)
        .map(|(_, at)| at.xyz());
    let nearest = there.min_by(|one, other| far(*one).total_cmp(&far(*other)));
    let noticed = nearest.filter(|to| (1.0..NOTICES * NOTICES).contains(&far(*to)));
    let walks = wish.is_some_and(|wish| wish.walk.share > 0);
    let sits = change.read(SEATS).get(body).is_some();
    match (noticed, wish) {
        (Some(player), _) if !walks && !sits => Stands::looking(from, player),
        (_, Some(wish)) => {
            let around = f32::from(wish.look.around());
            Stands::turned(from, around * (std::f32::consts::TAU / 65_536.0))
        }
        (_, None) => {
            let turn = turn_of(change.forms(), change.read(TURNS), body);
            Stands::turned(from, turn.radians()[2])
        }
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

/// Lets everybody fall down who has no health left.
///
/// Nobody knows yet what a death in the game does besides, so this looks at what changed and not at a death. A player does not
/// fall: that needs a picture for them first.
///
/// The system stands still while the world rests, because `Moves` does. Values can change then all the same: a command writes
/// them in `Players`, which goes on. So it remembers the tick whose changes it last saw and looks further back than one tick,
/// and nobody who died during a rest is left standing when it ends. A store that has forgotten that tick says `full`, and then
/// everybody is looked at.
struct Dies {
    /// The changes up to this tick were seen. None before the first run, which looks at its own tick only.
    seen: Mutex<Option<Tick>>,
}

impl Dies {
    fn seen(&self) -> MutexGuard<'_, Option<Tick>> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl SimSystem<Any> for Dies {
    fn id(&self) -> SystemId {
        SystemId("game.dies")
    }

    fn access(&self) -> Access {
        let access = People::reads(Access::new()).reads(PLAYERS).reads(MOTION);
        // Both write to one store. So whoever dies in this tick begins to fall in the next one.
        access.writes(FALLEN).after(Fall::<World>::ID)
    }

    fn run(&self, change: &mut Change<'_, Any>) {
        let now = change.tick();
        let since = self.seen().unwrap_or(Tick(now.0.saturating_sub(1)));
        let new = change.read(VALUES).changed_since(since);
        let is_dead = |id: &FormId| {
            let people = People::during(change);
            // Of whom no record says a health, nobody knows whether they have any.
            let whole = people.whole(*id, ActorValue::HEALTH);
            let now = people.now(*id, ActorValue::HEALTH);
            let is_dead = whole.is_ok_and(|whole| whole > 0.0) && now.is_ok_and(|now| now <= 0.0);
            let is_played = change.read(PLAYERS).get(*id).is_some();
            is_dead && !is_played && change.read(FALLEN).get(*id).is_none()
        };
        let dead: Vec<_> = new
            .added
            .into_iter()
            .chain(new.changed)
            .filter(is_dead)
            .collect();
        for id in dead {
            // The push of a hit comes from whoever hits. There is nothing to refuse in none.
            let _ = fall(change, id, Hit::default());
        }
        // More can still change in this tick, so the next run sees all of it again.
        *self.seen() = Some(Tick(now.0.saturating_sub(1)));
    }
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    parts.stores.push(nvsim_physics::stores::register);
    parts.systems_from.push((Phase::Moves, |given| {
        let world = World(Arc::clone(given.ground));
        let (rules, cache) = (*given.ground.rules(), Arc::clone(given.ground.cache()));
        Some(Box::new(Move::new(world, rules, cache)))
    }));
    parts.systems_from.push((Phase::Moves, |_| {
        Some(Box::new(Dies {
            seen: Mutex::new(None),
        }))
    }));
    parts.systems_from.push((Phase::Moves, |given| {
        let world = World(Arc::clone(given.ground));
        let (rules, cache) = (*given.ground.rules(), Arc::clone(given.ground.cache()));
        Some(Box::new(Fall::new(world, rules, cache)))
    }));
    parts.sections.push(Kept::of::<PhysicsSection>());
    parts.sections.push(Kept::of::<FallenSection>());
}
