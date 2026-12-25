// SPDX-License-Identifier: GPL-3.0-only

//! Who has a body in the world, and what everybody wants.

pub use nvsim_actors::{ActorCommand as Command, ActorEvent as Event};

use nvdata_resolve::FormId;
use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::stores::wishes::{WISHES, halt};
use nvsim_actors::{ActorsSection, Motion};
use nvsim_core::{Access, Change, SimSystem, SystemId, Tick};
use nvsim_items::stores::held::{HELD, look};
use nvsim_items::stores::luck::LUCK;
use nvsim_physics::stores::motion::MOTION;
use nvsim_quests::stores::players as shared;
use nvsim_quests::{Seat, Seat::Peer};
use nvsim_world::stores::positions::POSITIONS;

use crate::parts::{Kept, Phase};
use crate::rest::{reads, rests};
use crate::{Event as Any, Parts};

/// Tells the other domains who plays.
///
/// A quest is shared, so `nvsim-quests` has to know whom a reward is for. It has a list of its own, and here is the one
/// place that keeps it the same as the characters who are in the world. A list that names somebody whom `nvsim-actors`
/// does not know was made by a test or a tool, and stays.
struct Here;

impl Here {
    const ID: SystemId = SystemId("game.players");
}

impl SimSystem<Any> for Here {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        let access = Access::new().reads(PLAYERS).reads(POSITIONS);
        let access = access.writes(shared::PLAYERS);
        access.writes(HELD).writes(LUCK)
    }

    fn run(&self, change: &mut Change<'_, Any>) {
        let seats = change.read(shared::PLAYERS);
        let characters = change.read(PLAYERS).iter();
        let seats = characters.map(|(body, character)| {
            let seat = character.player().map(Peer);
            (body, seat, seats.get(body).copied().map(Seat::player))
        });
        let differ = seats.filter(|(_, seat, before)| seat.map(Seat::player) != *before);
        let differ: Vec<_> = differ.map(|(body, seat, _)| (body, seat)).collect();
        // Whoever has left goes first, because somebody else can have the seat now.
        let (leave, join): (Vec<_>, _) = differ.into_iter().partition(|(_, seat)| seat.is_none());
        for (body, seat) in leave.into_iter().chain(join) {
            // The body of a character is a reference, so there is nothing to refuse. A plugin can be gone that had it, and
            // then he waits for it like the body does.
            let _ = shared::set_player(change, body, seat);
            if seat.is_some() {
                // What he has is worked out now, so a condition about his things has an answer. A body that is no person
                // holds nothing.
                let _ = look(change, body);
            }
        }
    }
}

/// Lets everybody stand when the world rests, so that nobody walks on afterwards with a wish from before.
struct Halt;

impl Halt {
    const ID: SystemId = SystemId("game.halt");
}

impl SimSystem<Any> for Halt {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        reads(Access::new().writes(WISHES))
    }

    fn run(&self, change: &mut Change<'_, Any>) {
        if rests(change) {
            halt(change);
        }
    }
}

/// What the mover did with a body. One that it has not moved yet stands where it is, and while the world rests nothing moves,
/// also what is in the air.
fn motion(change: &Change<'_, Any>, body: FormId) -> Motion {
    let motion = change.read(MOTION).get(body).copied();
    let (velocity, on_ground) = motion.map_or(([0.0; 3], true), |it| (it.speed, it.on_ground));
    let velocity = if rests(change) { [0.0; 3] } else { velocity };
    Motion {
        velocity,
        on_ground,
    }
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_actors::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_actors::stores::register);
    parts.systems.push((Phase::Players, Box::new(Here)));
    parts.systems.push((Phase::End, Box::new(Halt)));
    for system in nvsim_actors::systems(reads(Access::new().reads(MOTION)), motion) {
        parts.systems.push((Phase::End, system));
    }
    parts.sections.push(Kept {
        // It takes the bodies of those who are not there out of the world, so the world has to be there first.
        comes_last: true,
        // Nobody can want something in a tick after that of the save. The section does not know that tick itself.
        load: |file, stores, keys, met| {
            if let Some(section) = file.get::<ActorsSection>(keys)? {
                section.check(Tick(file.header.tick))?;
            }
            (Kept::of::<ActorsSection>().load)(file, stores, keys, met)
        },
        ..Kept::of::<ActorsSection>()
    });
}
