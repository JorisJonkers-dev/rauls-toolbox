// SPDX-License-Identifier: GPL-3.0-only

//! [`Around`]: what this domain asks of the others, and [`Move`]: the system that moves every body.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, SimSystem, SystemId, TickClock};

use crate::cache::SolidsCache;
use crate::cell::CellKey;
use crate::limp::Limp;
use crate::mover::{Body, Wish, step_body};
use crate::rules::Rules;
use crate::solids::Contents;
use crate::stores::fallen::FALLEN;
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
    /// forgotten. Whoever has [fallen](crate::stores::fallen) is
    /// passed over. Nothing when the whole world stands still in this tick, as in a conversation: then no body moves, and
    /// each goes on afterwards as it was.
    fn bodies(&self, change: &Change<'_, E>) -> Option<Vec<Moving>>;

    /// What is solid in a cell. A body is not: bodies do not hold each other. When nothing has changed, hand in the same
    /// lists as in the tick before, because comparing two of them costs time.
    fn contents(&self, change: &Change<'_, E>, cell: CellKey) -> Contents;

    /// How long this tick is, in seconds. It is asked once in a tick. When it is not above zero, longer than a second or no
    /// number, nobody moves: no rate has such a tick.
    ///
    /// The rate belongs to the save. Whoever joins the domains and lets a save have a rate of its own has to answer with
    /// that. Without an answer of theirs it is [`seconds_per_tick`], and in a save with another rate every body is too fast
    /// or too slow.
    fn seconds(&self, _change: &Change<'_, E>) -> f32 {
        seconds_per_tick()
    }

    /// Where somebody is who has fallen, and what their body consists of. Nothing when they do not move in this tick, for the
    /// same reasons as in [`Around::bodies`]: then they go on falling afterwards. Without an answer of theirs nobody falls.
    fn limp(&self, _change: &Change<'_, E>, _body: FormId) -> Option<Limp> {
        None
    }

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
        self.around
            .access(Access::new().reads(FALLEN).writes(MOTION))
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let Some(mut bodies) = self.around.bodies(change) else {
            return;
        };
        // Nothing in somebody who has fallen holds them up.
        let fallen = change.read(FALLEN);
        bodies.retain(|body| fallen.get(body.id).is_none());
        let seconds = self.around.seconds(change);
        if !(seconds > 0.0 && seconds <= 1.0) {
            return;
        }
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

/// How long a tick is with the rate with which every game starts, as in `nvsim-time`. The rate belongs to the save, so a game
/// that knows it says it with [`Around::seconds`].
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
        /// Another length of a tick than the usual one.
        seconds: Option<f32>,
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

        fn seconds(&self, _: &Change<'_, ()>) -> f32 {
            self.seconds.unwrap_or_else(seconds_per_tick)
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

    /// Over a floor, up a step, down from it and over a ledge, 1,050 units in three seconds. With another rate the body is at
    /// the same place at the same time, but for the way of one tick that a step can cost, 11.7 units with 30 ticks in a
    /// second. While it falls it is up to 7 units lower or higher. Afterwards it stands as high.
    #[test]
    fn the_same_walk_ends_at_the_same_place_with_another_rate() {
        let floor = |local, low, high| block(local, low, high);
        let things = [
            floor(1, [0.0, 0.0, 90.0], [600.0, 400.0, 100.0]),
            floor(2, [300.0, 0.0, 100.0], [400.0, 400.0, 120.0]),
            floor(3, [600.0, 0.0, -10.0], [2000.0, 400.0, 0.0]),
        ];
        let key = CellKey::at(WORLD, false, [0.0; 3]).unwrap();
        // Where it is after each fifteenth of a second, in the three seconds of its way.
        let walk = |rate: u8| {
            let mut stores = stores();
            let mut at = [100.0, 200.0, 100.125];
            let mut ways = Vec::new();
            // In the first tick it comes to stand.
            for tick in 0..=u32::from(rate) * 3 {
                let mut body = body(1, WORLD, false, at);
                body.wish.walk = [if tick > 0 { 1.0 } else { 0.0 }, 0.0];
                let contents = Contents {
                    land: None,
                    things: things.to_vec().into(),
                };
                let told = Told {
                    cells: [(key, contents)].into(),
                    seconds: (rate != 60).then(|| 1.0 / f32::from(rate)),
                    ..with(vec![body])
                };
                let moved = self::tick(&mut stores, told);
                at = moved.first().map_or(at, |(_, to)| *to);
                if tick > 0 && tick.is_multiple_of(u32::from(rate) / 15) {
                    ways.push(at);
                }
            }
            ways
        };
        let usual = walk(60);
        assert!((usual[44][0] - 1150.0).abs() < 1.0, "{:?}", usual[44]);
        for rate in [30, 120] {
            // As far as it goes in the longer one of the two ticks.
            let most = 350.0 / f32::from(rate.min(60)) + 0.1;
            for (one, other) in usual.iter().zip(&walk(rate)) {
                let far = [0, 1, 2].map(|axis| (one[axis] - other[axis]).abs());
                let is_near = far[0] < most && far[1] < 0.1 && far[2] < 7.0;
                assert!(is_near, "{rate}: {one:?} {other:?}");
                // Where it stands it is as high.
                assert!(one[0] < 1000.0 || far[2] < 0.1, "{rate}: {one:?} {other:?}");
            }
        }
    }

    #[test]
    fn a_tick_that_no_rate_has_moves_nobody() {
        for seconds in [0.0, -1.0, 1.1, 1e30, f32::NAN, f32::INFINITY] {
            let mut stores = stores();
            let told = Told {
                seconds: Some(seconds),
                ..with(vec![body(1, WORLD, false, [0.0; 3])])
            };
            assert_eq!(tick(&mut stores, told), []);
            assert_eq!(stores.get(MOTION).len(), 0);
        }
    }
}
