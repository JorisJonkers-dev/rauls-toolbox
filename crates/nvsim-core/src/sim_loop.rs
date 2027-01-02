// SPDX-License-Identifier: GPL-3.0-only

//! The loop that makes the ticks.

use std::num::NonZeroU32;
use std::time::Duration;

use nvsim_save::{SaveError, SessionKeys};

use crate::clock::{Advance, TickClock};
use crate::command::{CommandEnvelope, Inbox, NotTaken};
use crate::ids::{ModId, Tick};
use crate::save::CoreSection;
use crate::shard::{RepairReport, ShardMap, ShardSnapshot};
use crate::stores::Stores;
use crate::world::{SimWorld, StepReport};

/// A world with the commands that wait for it and the clock that says when a tick is due.
///
/// It exists so that the engine, a server without a window and the lab all make a tick in the same way: this is the
/// only caller of the step. Everything that belongs to one tick happens in the function that is handed in, once per
/// tick, so the result does not depend on how many ticks one frame holds.
#[derive(Debug)]
pub struct SimLoop<C, E> {
    world: SimWorld<C, E>,
    inbox: Inbox<C>,
    clock: TickClock,
    /// The rate that a save gets. It is the one of the clock until somebody chooses another.
    rate_of_saves: NonZeroU32,
    /// The order of the mods, which is the same on every machine of a session.
    mods: Vec<ModId>,
}

/// One tick that was just made, for whoever follows the simulation: read what happened, and queue what it leads to.
pub struct Stepped<'a, C, E> {
    /// The world after the tick.
    pub world: &'a SimWorld<C, E>,
    /// The answers to the commands of the tick.
    pub report: StepReport,
    inbox: &'a mut Inbox<C>,
}

impl<C, E> Stepped<'_, C, E> {
    /// The next tick that will be made. A command that follows from this tick is sent for that one.
    #[must_use]
    pub const fn next_tick(&self) -> Tick {
        self.inbox.next_tick()
    }

    /// Takes a command for a later tick, like [`SimLoop::queue`].
    ///
    /// # Errors
    ///
    /// Returns [`NotTaken`] like [`SimLoop::queue`].
    pub fn queue(&mut self, envelope: CommandEnvelope<C>) -> Result<(), NotTaken> {
        self.inbox.take_in(envelope)
    }
}

impl<C, E> SimLoop<C, E> {
    /// A loop that goes on from where `world` is. `mods` is the order of the mods.
    #[must_use]
    pub fn new(world: SimWorld<C, E>, clock: TickClock, mods: Vec<ModId>) -> Self {
        Self {
            inbox: Inbox::new(world.tick().next()),
            world,
            rate_of_saves: clock.per_second(),
            clock,
            mods,
        }
    }

    /// The world, to read it.
    #[must_use]
    pub const fn world(&self) -> &SimWorld<C, E> {
        &self.world
    }

    /// What a save holds of the loop itself, beside the sections of the domains.
    #[must_use]
    pub fn core(&self) -> CoreSection<C>
    where
        C: Clone,
    {
        CoreSection {
            inbox: self.inbox.clone(),
            per_second: self.rate_of_saves,
            next_event: self.world.events().end(),
            numbers: self.world.stores().numbers().clone(),
        }
    }

    /// Goes on from a save. `stores` is the state that the sections of the domains gave, in stores that a
    /// [`Start`](crate::Start) has just filled.
    ///
    /// Everything of the present game is gone after it: its state, the commands that wait and the numbers that were
    /// taken from each source. The mods, the systems and the gate stay. Every reader starts again with a full delivery.
    /// The state comes back, because dropping that of a large game takes long and can be done elsewhere.
    ///
    /// # Panics
    ///
    /// Panics when `stores` does not have the stores of this world, which is a fault in the code that made them.
    pub fn load(&mut self, core: CoreSection<C>, stores: Stores) -> Stores {
        let before = self
            .world
            .load(core.tick(), stores, core.numbers, core.next_event);
        self.clock = self.clock.with_rate(core.per_second);
        self.rate_of_saves = core.per_second;
        self.inbox = core.inbox;
        before
    }

    /// Puts some shards of another machine, as they were there at the end of the last tick that was made here, in the
    /// place of these. `shards` is the map with which they were taken.
    ///
    /// Nothing else changes: no command is applied, no system runs, and no event is sent, because what followed from the
    /// events of that machine is in its state already. The change counts as one of the next tick, so every reader learns
    /// of it.
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] when the snapshot is of another tick or cannot be read. Nothing is changed then.
    pub fn repair(
        &mut self,
        shards: &ShardMap,
        snapshot: &ShardSnapshot,
        keys: &SessionKeys<'_>,
    ) -> Result<RepairReport, SaveError> {
        self.world.repair(shards, snapshot, *keys)
    }

    /// The commands that wait. A save holds them.
    #[must_use]
    pub const fn inbox(&self) -> &Inbox<C> {
        &self.inbox
    }

    /// The clock. A save holds its rate, unless [`SimLoop::set_rate_from_next_load`] chose another.
    #[must_use]
    pub const fn clock(&self) -> &TickClock {
        &self.clock
    }

    /// How many ticks a second has after the load of a save that is made now.
    #[must_use]
    pub const fn rate_from_next_load(&self) -> NonZeroU32 {
        self.rate_of_saves
    }

    /// Chooses how many ticks a second has. Every save from now on holds this rate, so it counts from its load on. The
    /// game that runs keeps the rate that it has, because a rate never changes in the middle of a game.
    pub const fn set_rate_from_next_load(&mut self, per_second: NonZeroU32) {
        self.rate_of_saves = per_second;
    }

    /// Asks for at most this many ticks in one [`SimLoop::advance`]. It is a matter of the machine and not of the game:
    /// no tick depends on it and no save holds it, so it counts at once.
    pub const fn set_most_ticks_at_once(&mut self, most_at_once: NonZeroU32) {
        self.clock.set_most_at_once(most_at_once);
    }

    /// The next tick that will be made.
    #[must_use]
    pub const fn next_tick(&self) -> Tick {
        self.inbox.next_tick()
    }

    /// Takes a command for the tick it names. This is the only way into the simulation.
    ///
    /// # Errors
    ///
    /// Returns [`NotTaken`] when the command was taken before or its tick is over. The sender has to be told.
    pub fn queue(&mut self, envelope: CommandEnvelope<C>) -> Result<(), NotTaken> {
        self.inbox.take_in(envelope)
    }

    /// Adds the wall time since the last call and makes the ticks that are due, with `each` after every one.
    pub fn advance(&mut self, wall: Duration, each: impl FnMut(Stepped<'_, C, E>)) -> Advance {
        let advance = self.clock.advance(wall);
        self.run(advance.ticks, each);
        advance
    }

    /// Makes this many ticks now, whatever the clock says, with `each` after every one. A replay and a machine that
    /// catches up use it.
    pub fn run(&mut self, ticks: u32, mut each: impl FnMut(Stepped<'_, C, E>)) {
        for _ in 0..ticks {
            let batch = self.inbox.next_batch(&self.mods);
            let report = self.world.step(batch);
            each(Stepped {
                world: &self.world,
                report,
                inbox: &mut self.inbox,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{Answer, CommandSource};
    use crate::event::EventSeq;
    use crate::form::testing::Chest;
    use crate::form::{Creator, Forms};
    use crate::hash::Precision;
    use crate::project::Projection;
    use crate::store::StoreKey;
    use crate::testing::{COUNTS, Happened, Order, form, from, stores, world};
    use nvbase_digest::Sha256;
    use nvdata_resolve::{FormId, LocalId};
    use std::num::NonZeroU32;

    type Sim = SimLoop<Order, Happened>;

    fn sim() -> Sim {
        SimLoop::new(world(3), TickClock::default(), Vec::new())
    }

    /// What a mod would do: whenever a count becomes odd, it asks for one more in the next tick.
    struct Follower {
        seq: u64,
        read: EventSeq,
        hashes: Vec<Sha256>,
        answers: Vec<Answer>,
    }

    impl Follower {
        const fn new() -> Self {
            Self {
                seq: 100,
                read: EventSeq(0),
                hashes: Vec::new(),
                answers: Vec::new(),
            }
        }

        fn each(&mut self, mut stepped: Stepped<'_, Order, Happened>) {
            self.hashes.push(stepped.world.hash(Precision::Exact));
            self.answers.extend(
                stepped
                    .report
                    .answers
                    .iter()
                    .map(|answered| answered.answer.clone()),
            );
            let odd: Vec<u32> = stepped
                .world
                .events()
                .since(self.read)
                .unwrap()
                .filter_map(|record| match record.event {
                    Happened::Counted(id, count) if count % 2 == 1 => {
                        (1..=3).find(|local| form(*local) == id)
                    }
                    _ => None,
                })
                .collect();
            self.read = stepped.world.events().end();
            for local in odd {
                self.seq += 1;
                let tick = stepped.next_tick().0;
                stepped
                    .queue(from(
                        CommandSource::Lab,
                        self.seq,
                        tick,
                        Order::Add(local, 1),
                    ))
                    .unwrap();
            }
        }
    }

    /// One sixtieth of a second, a little long, so that every piece holds one whole tick.
    const TICK: Duration = Duration::from_nanos(16_666_667);

    #[test]
    fn two_ticks_in_one_frame_equal_two_frames_of_one_tick() {
        let queue = |sim: &mut Sim| {
            sim.queue(from(CommandSource::Input, 1, 1, Order::Add(1, 1)))
                .unwrap();
            sim.queue(from(CommandSource::Input, 2, 2, Order::Add(2, 3)))
                .unwrap();
            sim.queue(from(CommandSource::Input, 3, 4, Order::Remove(3)))
                .unwrap();
        };
        let (mut one_frame, mut many_frames) = (sim(), sim());
        let (mut in_one, mut in_many) = (Follower::new(), Follower::new());
        queue(&mut one_frame);
        queue(&mut many_frames);

        let all = one_frame.advance(TICK * 4, |stepped| in_one.each(stepped));
        assert_eq!(all.ticks, 4);
        let mut ticks = 0;
        for _ in 0..4 {
            ticks += many_frames
                .advance(TICK, |stepped| in_many.each(stepped))
                .ticks;
        }
        assert_eq!(ticks, 4);

        assert_eq!(in_one.hashes.len(), 4);
        assert_eq!(in_one.hashes, in_many.hashes);
        assert_eq!(in_one.answers, in_many.answers);
        // What followed from a tick was applied in the next one, also within one frame.
        assert_eq!(in_one.answers.len(), 5);
        assert_eq!(
            one_frame.world().stores().get(COUNTS).get(form(1)),
            Some(&12)
        );
        assert_eq!(
            one_frame.world().stores().get(COUNTS).get(form(2)),
            Some(&14)
        );
        let events = |sim: &Sim| {
            let records = sim.world().events().since(EventSeq(0)).unwrap();
            records.cloned().collect::<Vec<_>>()
        };
        assert_eq!(events(&one_frame), events(&many_frames));
    }

    /// The same commands at 20, 60 and 500 frames in a second give the same state after every tick (#765).
    #[test]
    fn the_same_commands_at_20_60_and_500_frames_in_a_second_give_the_same_state() {
        let queue = |sim: &mut Sim| {
            for tick in 1..=60 {
                sim.queue(from(CommandSource::Input, tick, tick, Order::Add(1, 1)))
                    .unwrap();
            }
        };
        // One second of wall time at each rate: 20 frames of 50 ms, 60 of a sixtieth, 500 of 2 ms.
        let rates = [
            (20, Duration::from_millis(50)),
            (60, TICK),
            (500, Duration::from_millis(2)),
        ];
        let mut all = Vec::new();
        for (frames, wall) in rates {
            let mut sim = sim();
            queue(&mut sim);
            let mut follower = Follower::new();
            let mut ticks = 0;
            for _ in 0..frames {
                ticks += sim.advance(wall, |stepped| follower.each(stepped)).ticks;
            }
            assert_eq!(ticks, 60, "{frames} frames of {wall:?}");
            all.push(follower.hashes);
        }
        assert_eq!(all[0].len(), 60);
        assert_eq!(all[0], all[1], "20 and 60 frames in a second");
        assert_eq!(all[1], all[2], "60 and 500 frames in a second");
    }

    #[test]
    fn a_frame_that_is_too_long_makes_only_as_many_ticks_as_the_clock_allows() {
        let mut sim = sim();
        let mut made = Vec::new();
        let late = sim.advance(Duration::from_secs(1), |stepped| {
            made.push(stepped.report.tick);
        });
        assert_eq!((late.ticks, late.skipped), (5, 55));
        assert_eq!(made, (1..=5).map(Tick).collect::<Vec<_>>());
        assert_eq!((sim.world().tick(), sim.next_tick()), (Tick(5), Tick(6)));
        assert_eq!(sim.clock().per_second().get(), 60);
        // No time, no tick.
        assert_eq!(sim.advance(Duration::ZERO, |_| unreachable!()).ticks, 0);
    }

    #[test]
    fn a_replay_makes_its_ticks_without_the_clock() {
        let mut sim = sim();
        sim.queue(from(CommandSource::Lab, 1, 3, Order::Set(9, 9)))
            .unwrap();
        let mut answered = Vec::new();
        sim.run(3, |stepped| {
            answered.push((stepped.report.tick, stepped.report.answers.len()));
        });
        assert_eq!(answered, [(Tick(1), 0), (Tick(2), 0), (Tick(3), 1)]);
        assert_eq!(sim.world().stores().get(COUNTS).get(form(9)), Some(&9));
    }

    #[test]
    fn a_command_is_taken_once_and_not_for_a_tick_that_is_over() {
        let mut sim = sim();
        let order = || Order::Add(1, 1);
        assert_eq!(sim.queue(from(CommandSource::Input, 1, 2, order())), Ok(()));
        assert_eq!(
            sim.queue(from(CommandSource::Input, 1, 2, order())),
            Err(NotTaken::Repeated)
        );
        assert_eq!(sim.inbox().waiting().count(), 1);
        sim.run(1, |mut stepped| {
            let late = from(CommandSource::Console, 1, 1, order());
            assert_eq!(stepped.queue(late), Err(NotTaken::Late));
        });
        assert_eq!(
            sim.queue(from(CommandSource::Console, 1, 1, order())),
            Err(NotTaken::Late)
        );
        // A loop goes on from where its world is.
        let SimLoop { world, clock, .. } = sim;
        let again: Sim = SimLoop::new(world, clock, Vec::new());
        assert_eq!(again.next_tick(), Tick(2));
    }

    fn clock(per_second: u32, most_at_once: u32) -> TickClock {
        let number = |number| NonZeroU32::new(number).unwrap();
        TickClock::new(number(per_second), number(most_at_once))
    }

    #[test]
    fn a_loop_goes_on_from_a_save_with_its_tick_its_commands_and_its_rate() {
        let mut saved: Sim = SimLoop::new(world(2), clock(30, 5), Vec::new());
        let order = || Order::Add(1, 5);
        saved
            .queue(from(CommandSource::Lab, 7, 6, order()))
            .unwrap();
        saved.run(4, |_| ());

        // The other loop has another rate and a command of its own that waits.
        let mut again: Sim = SimLoop::new(world(2), clock(60, 2), Vec::new());
        again
            .queue(from(CommandSource::Console, 1, 9, Order::Remove(1)))
            .unwrap();
        again.run(1, |_| ());
        again.load(saved.core(), stores(2));
        assert_eq!(
            (again.world().tick(), again.next_tick()),
            (Tick(4), Tick(5))
        );
        assert_eq!(
            again.queue(from(CommandSource::Lab, 7, 9, order())),
            Err(NotTaken::Repeated)
        );
        // How many ticks one call makes is a setting of the program and not of the save.
        let mut answers = 0;
        let second = again.advance(Duration::from_secs(1), |stepped| {
            answers += stepped.report.answers.len();
        });
        assert_eq!((second.ticks, second.skipped), (2, 28));
        assert_eq!(answers, 1);
        assert_eq!(again.world().stores().get(COUNTS).get(form(1)), Some(&15));
        again.run(5, |stepped| assert_eq!(stepped.report.answers, []));
    }

    #[test]
    fn a_new_rate_is_in_every_save_and_counts_from_its_load() {
        let mut playing = SimLoop::new(world(3), clock(60, 4), Vec::new());
        assert_eq!(playing.rate_from_next_load().get(), 60);
        playing.set_rate_from_next_load(NonZeroU32::new(30).unwrap());
        // The game goes on as before.
        let frame = Duration::from_millis(50);
        assert_eq!(playing.advance(frame, |_| ()).ticks, 3);
        assert_eq!(playing.clock().per_second().get(), 60);

        let mut other = SimLoop::new(world(3), clock(60, 4), Vec::new());
        other.set_most_ticks_at_once(NonZeroU32::new(2).unwrap());
        assert_eq!(other.advance(frame, |_| ()).ticks, 2);
        other.load(playing.core(), stores(3));
        assert_eq!(other.clock().per_second().get(), 30);
        assert_eq!(other.rate_from_next_load().get(), 30);
        // The most ticks at once are of this machine and stay.
        assert_eq!(other.clock().most_at_once().get(), 2);
        assert_eq!(other.advance(frame, |_| ()).ticks, 1);
    }

    #[test]
    fn after_a_load_nobody_goes_on_from_a_place_of_before() {
        let mut sim = sim();
        let early = sim.core();
        sim.run(3, |_| ());
        let (mut reader, first) = sim.world().subscribe::<Counted>();
        let told = first.events;
        assert_eq!(told, EventSeq(1));

        // The save is older than the reader. The next event of that game has a number that the reader knows.
        sim.load(early.clone(), stores(1));
        let delta = sim.world().project(&mut reader);
        assert_eq!(
            (delta.full, delta.tick, delta.added.len()),
            (true, Tick(0), 1)
        );
        assert!(delta.events > told);
        for seen in 0..=told.0 {
            assert!(sim.world().events().since(EventSeq(seen)).is_err());
        }

        // The numbers of a longer game go on as they were, and so do those of any game in a program that just started.
        let late = CoreSection {
            inbox: Inbox::new(Tick(9)),
            next_event: EventSeq(40),
            ..early.clone()
        };
        sim.load(late, stores(1));
        assert_eq!(sim.world().events().end(), EventSeq(40));
        let changes = |since| sim.world().stores().get(COUNTS).changed_since(Tick(since));
        assert!(changes(7).full, "tick 7 was in another game");
        assert!(!changes(8).full);
        let mut new = super::tests::sim();
        new.load(early, stores(1));
        assert_eq!(new.world().events().end(), EventSeq(0));
    }

    /// The forms that the next three commands make.
    fn three_more(sim: &mut Sim) -> Vec<String> {
        for seq in 1..=3 {
            let order = from(
                CommandSource::Editor,
                seq,
                sim.next_tick().0,
                Order::Make(1),
            );
            sim.queue(order).unwrap();
        }
        let mut made = Vec::new();
        sim.run(1, |stepped| {
            for answered in stepped.report.answers {
                match answered.answer {
                    Answer::Applied { created, .. } => made.push(created.unwrap().to_string()),
                    other => panic!("{other:?}"),
                }
            }
        });
        made
    }

    #[test]
    fn a_load_frees_only_what_nothing_refers_to() {
        let mut saved = sim();
        for seq in 1..=5 {
            let order = from(CommandSource::Lab, seq, 1, Order::Make(10));
            saved.queue(order).unwrap();
        }
        saved.run(1, |_| ());
        let core = saved.core();
        // The domain that made them has saved the forms 1 and 4, and something names the 3. The 7 is named by a command
        // that expects it, and was never made.
        let made = |number| FormId::run_time(LocalId::new(number).unwrap());
        let chest = |count| Chest { count, lid: None };
        let mut with_two = stores(1);
        for number in [1, 4] {
            with_two.put_back(made(number), chest(number));
        }
        let mut freed = core.clone();
        freed.free_all_but(&[1, 3, 4, 7].map(|number| made(number).local()).into());
        let mut again = sim();
        again.load(freed, with_two);
        let forms = again.world().stores().forms();
        assert_eq!(forms.get::<Chest>(made(4)), Some(&chest(4)));
        let lab = Creator::Source(CommandSource::Lab);
        let creators = [0, 1, 2, 3, 4].map(|number| forms.creator(made(number)).is_some());
        assert_eq!(creators, [false, true, false, true, true]);
        assert_eq!(forms.creator(made(4)), Some(&lab));
        assert_eq!(three_more(&mut again), ["FF000000", "FF000002", "FF000005"]);

        // Without that step nothing is free, also when nothing is there any more.
        let mut again = sim();
        again.load(core, stores(1));
        assert_eq!(three_more(&mut again), ["FF000005", "FF000006", "FF000007"]);
        // The number of a form that is there is spent, whatever the save says.
        let mut with_one = stores(1);
        with_one.put_back(made(0), chest(1));
        let mut again = sim();
        again.load(sim().core(), with_one);
        assert_eq!(three_more(&mut again), ["FF000001", "FF000002", "FF000003"]);
    }

    struct Counted;

    impl Projection for Counted {
        type Value = u64;
        type Row = u64;
        const STORE: StoreKey<u64> = COUNTS;

        fn row(_: FormId, count: &u64, _: Forms<'_>) -> u64 {
            *count
        }
    }

    #[test]
    #[should_panic(expected = "was given {}")]
    fn stores_of_another_world_are_not_taken() {
        let mut sim = sim();
        sim.load(sim.core(), Stores::new());
    }
}
