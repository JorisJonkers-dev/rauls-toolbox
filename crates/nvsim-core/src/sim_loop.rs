// SPDX-License-Identifier: GPL-3.0-only

//! The loop that makes the ticks.

use std::time::Duration;

use crate::clock::{Advance, TickClock};
use crate::command::{CommandEnvelope, Inbox, NotTaken};
use crate::ids::{ModId, Tick};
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
            clock,
            mods,
        }
    }

    /// The world, to read it.
    #[must_use]
    pub const fn world(&self) -> &SimWorld<C, E> {
        &self.world
    }

    /// The commands that wait. A save holds them.
    #[must_use]
    pub const fn inbox(&self) -> &Inbox<C> {
        &self.inbox
    }

    /// The clock. A save holds its rate.
    #[must_use]
    pub const fn clock(&self) -> &TickClock {
        &self.clock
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
    use crate::hash::Precision;
    use crate::testing::{COUNTS, Happened, Order, form, from, world};
    use nvbase_digest::Sha256;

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
}
