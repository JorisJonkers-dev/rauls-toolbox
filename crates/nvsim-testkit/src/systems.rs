// SPDX-License-Identifier: GPL-3.0-only

//! Made-up systems, so that a tick does more than its commands. None of them is a rule of any game.

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, SimSystem, SystemId, Tick};
use nvsim_game::Event;
use nvsim_world::stores::positions::{POSITIONS, move_reference};

/// The systems of a replay, which move every reference in every tick. The result of a tick depends on their order and
/// on every position, and they use only what gives the same bits on every machine.
///
/// In the tick `slip` one number of one reference comes out wrong. That stands for whatever could make a tick differ
/// between two machines, and a test that compares hashes has to see it.
#[must_use]
pub fn systems(slip: Option<Tick>) -> Vec<Box<dyn SimSystem<Event>>> {
    vec![Box::new(Turn { slip }), Box::new(Follow)]
}

fn places(change: &Change<'_, Event>) -> Vec<(FormId, [f32; 3])> {
    let positions = change.read(POSITIONS).iter();
    positions.map(|(id, at)| (id, at.xyz())).collect()
}

fn put(change: &mut Change<'_, Event>, id: FormId, to: [f32; 3]) {
    move_reference(change, id, to).expect("the numbers stay small");
}

/// Turns every reference around the middle of the world.
struct Turn {
    slip: Option<Tick>,
}

impl Turn {
    const ID: SystemId = SystemId("test.turn");
}

impl SimSystem<Event> for Turn {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        Access::new().writes(POSITIONS)
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        for (id, [x, y, z]) in places(change) {
            put(change, id, [x * 0.8 - y * 0.6, x * 0.6 + y * 0.8, z]);
        }
        if self.slip == Some(change.tick()) {
            let (first, [x, y, z]) = places(change)[0];
            put(change, first, [x, y, z + 1.0]);
        }
    }
}

/// Moves every reference a quarter of the way to the one before it, which has moved already.
struct Follow;

impl SimSystem<Event> for Follow {
    fn id(&self) -> SystemId {
        SystemId("test.follow")
    }

    fn access(&self) -> Access {
        Access::new().writes(POSITIONS).after(Turn::ID)
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        let mut before: Option<[f32; 3]> = None;
        for (id, mut at) in places(change) {
            if let Some(before) = before {
                for (at, before) in at.iter_mut().zip(before) {
                    *at += (before - *at) * 0.25;
                }
                put(change, id, at);
            }
            before = Some(at);
        }
    }
}
