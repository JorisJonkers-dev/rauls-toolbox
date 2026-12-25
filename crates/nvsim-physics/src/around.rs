// SPDX-License-Identifier: GPL-3.0-only

//! [`Around`]: what this domain asks of the others, and [`Move`]: the system that moves every body.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, SimSystem, SystemId, TickClock};

use crate::cache::SolidsCache;
use crate::cell::CellKey;
use crate::mover::{Body, Wish, step_body};
use crate::rules::Rules;
use crate::solids::Contents;
use crate::stores::motion::{MOTION, forget_all_but, set_motion};

/// A body that moves in this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moving {
    /// Its reference.
    pub id: FormId,
    /// What its place counts in: a worldspace, or a cell that is a room of its own.
    pub space: FormId,
    /// Whether the space is such a room, which has no grid.
    pub room: bool,
    /// Where the middle of its feet is, with the axes and the unit of a plugin file.
    pub at: [f32; 3],
    /// What it wants.
    pub wish: Wish,
}

/// Who has a body, what it wants, and what is around it.
///
/// This domain knows neither people nor references. Whoever joins the domains answers for them from their stores, and a test
/// answers with a list. Every answer follows from the state alone.
pub trait Around<E>: Send + Sync {
    /// Adds the stores that the other functions read, and those that [`Around::moved`] writes to.
    fn access(&self, access: Access) -> Access;

    /// The bodies that move, in the order of their ids. One that is not in the list stays where it is, and its motion is
    /// forgotten. Nothing when the whole world stands still in this tick, as in a conversation: then no body moves, and
    /// each goes on afterwards as it was.
    fn bodies(&self, change: &Change<'_, E>) -> Option<Vec<Moving>>;

    /// What is solid in a cell. A body is not: bodies do not hold each other. When nothing has changed, hand in the same
    /// lists as in the tick before, because comparing two of them costs time.
    fn contents(&self, change: &Change<'_, E>, cell: CellKey) -> Contents;

    /// A body is somewhere else now. It is called only when the place has changed.
    fn moved(&self, change: &mut Change<'_, E>, body: FormId, to: [f32; 3]);
}

/// Moves every body by its wish, after everything that sets a wish or moves a thing.
#[derive(Debug)]
pub struct Move<A> {
    around: A,
    rules: Rules,
    cache: Arc<SolidsCache>,
}

impl<A> Move<A> {
    /// Its name. A system that needs to know where a body is now runs after it.
    pub const ID: SystemId = SystemId("physics.move");

    /// The system with these answers and rules. Solids that somebody makes beforehand go into the cache.
    pub const fn new(around: A, rules: Rules, cache: Arc<SolidsCache>) -> Self {
        Self {
            around,
            rules,
            cache,
        }
    }
}

impl<E, A: Around<E>> SimSystem<E> for Move<A> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        self.around.access(Access::new().writes(MOTION))
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let Some(bodies) = self.around.bodies(change) else {
            return;
        };
        let seconds = seconds_per_tick();
        // Every cell is asked for once in a tick, however many bodies are near it.
        let mut contents = BTreeMap::new();
        let mut contents = |cell| {
            let contents = contents.entry(cell);
            contents
                .or_insert_with(|| self.around.contents(change, cell))
                .clone()
        };
        let mut around = BTreeMap::new();
        let step = |moving: &Moving| {
            let Moving { at, wish, .. } = *moving;
            let motion = change.read(MOTION).get(moving.id).copied();
            let motion = motion.unwrap_or_default();
            let body = Body { at, motion };
            // Where the grid ends there is nothing that could hold a body, and no world is that large.
            let Some(cell) = CellKey::at(moving.space, moving.room, at) else {
                return body;
            };
            let solids = around
                .entry(cell)
                .or_insert_with(|| self.cache.around(cell, &mut contents));
            step_body(body, wish, &self.rules, seconds, solids)
        };
        let stepped: Vec<_> = bodies.iter().map(step).collect();
        for (moving, body) in bodies.iter().zip(stepped) {
            set_motion(change, moving.id, body.motion);
            if body.at.map(f32::to_bits) != moving.at.map(f32::to_bits) {
                self.around.moved(change, moving.id, body.at);
            }
        }
        forget_all_but(change, bodies.iter().map(|moving| moving.id));
        self.cache.end_tick();
    }
}

/// How long a tick is. The rate belongs to the save, and a system is not told it, so this is the one with which every game
/// starts, as in `nvsim-time`.
#[must_use]
pub fn seconds_per_tick() -> f32 {
    let rate = TickClock::default().per_second().get();
    #[allow(clippy::cast_precision_loss, reason = "it is 60")]
    let rate = rate as f32;
    1.0 / rate
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use nvsim_core::{EventLog, EventSeq, Origin, Stores, Tick};

    use super::*;
    use crate::motion::Motion;
    use crate::testing::{WORLD, block, id, stores};

    /// Says what was handed to it, and notes who was moved.
    #[derive(Default)]
    struct Told {
        bodies: Option<Vec<Moving>>,
        cells: BTreeMap<CellKey, Contents>,
        moved: Mutex<Vec<(FormId, [f32; 3])>>,
    }

    impl Around<()> for Told {
        fn access(&self, access: Access) -> Access {
            access
        }

        fn bodies(&self, _: &Change<'_, ()>) -> Option<Vec<Moving>> {
            self.bodies.clone()
        }

        fn contents(&self, _: &Change<'_, ()>, cell: CellKey) -> Contents {
            self.cells.get(&cell).cloned().unwrap_or_default()
        }

        fn moved(&self, _: &mut Change<'_, ()>, body: FormId, to: [f32; 3]) {
            self.moved.lock().unwrap().push((body, to));
        }
    }

    fn body(local: u32, space: FormId, room: bool, at: [f32; 3]) -> Moving {
        Moving {
            id: id(local),
            space,
            room,
            at,
            wish: Wish::default(),
        }
    }

    /// Makes one tick and tells who was moved.
    fn tick(stores: &mut Stores, told: Told) -> Vec<(FormId, [f32; 3])> {
        let mover = Move::new(told, Rules::default(), Arc::default());
        let mut events = EventLog::new(4, EventSeq(0));
        let origin = Origin::System(Move::<Told>::ID);
        mover.run(&mut Change::new(stores, &mut events, Tick(1), origin));
        mover.around.moved.into_inner().unwrap()
    }

    fn with(bodies: Vec<Moving>) -> Told {
        let bodies = Some(bodies);
        Told {
            bodies,
            ..Told::default()
        }
    }

    #[test]
    fn a_world_that_rests_keeps_every_motion_and_who_leaves_the_list_is_forgotten() {
        let mut stores = stores();
        let two = [1, 2].map(|local| body(local, WORLD, false, [0.0; 3]));
        let moved = tick(&mut stores, with(two.to_vec()));
        assert_eq!(moved.len(), 2, "both fall");
        assert_eq!(tick(&mut stores, Told::default()), []);
        assert_eq!(stores.get(MOTION).len(), 2);
        assert_eq!(tick(&mut stores, with(two[1..].to_vec())).len(), 1);
        let left: Vec<_> = stores.get(MOTION).iter().map(|(id, _)| id).collect();
        assert_eq!(left, [id(2)]);
    }

    #[test]
    fn a_room_and_a_worldspace_do_not_share_what_is_in_them() {
        let room = id(0x20);
        let floor = block(1, [-500.0, -500.0, -10.0], [500.0, 500.0, 0.0]);
        let key = CellKey {
            space: room,
            grid: None,
        };
        let contents = Contents {
            land: None,
            things: [floor].into(),
        };
        let cells = [(key, contents)].into();
        // One of them is so far out that it would be in another cell, if a room had cells.
        let bodies = vec![
            body(1, WORLD, false, [0.0, 0.0, 0.125]),
            body(2, room, true, [0.0, 0.0, 0.125]),
            body(3, room, true, [-400.0, 0.0, 0.125]),
        ];
        let mut stores = stores();
        let told = with(bodies);
        tick(&mut stores, Told { cells, ..told });
        let motions = stores.get(MOTION).iter();
        let stand: Vec<_> = motions.map(|(_, motion)| motion.on_ground).collect();
        assert_eq!(stand, [false, true, true]);
    }

    #[test]
    fn a_body_that_is_nowhere_stays_there() {
        let places = [[f32::NAN, 0.0, 0.0], [0.0, 1e30, 0.0]];
        let bodies = places.map(|at| body(1, WORLD, false, at));
        for nowhere in bodies {
            let mut stores = stores();
            assert_eq!(tick(&mut stores, with(vec![nowhere])), []);
            assert_eq!(stores.get(MOTION).get(id(1)), Some(&Motion::default()));
        }
    }
}
