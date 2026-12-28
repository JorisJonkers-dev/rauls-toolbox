// SPDX-License-Identifier: GPL-3.0-only

//! One step of the simulation.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_save::{Damage, Part, SaveError, SessionKeys};

use crate::change::Change;
use crate::command::{Answer, Answered, CommandBatch, CommandSource, Gate, Refusal};
use crate::event::{EventLog, EventSeq, Origin};
use crate::form::made::Numbers;
use crate::hash::{Precision, StateHash};
use crate::ids::{StoreId, SystemId, Tick};
use crate::schedule::Schedule;
use crate::shard::{RepairReport, ShardMap, ShardSnapshot};
use crate::stores::Stores;

/// Applies the commands of a game. The crate that joins the domains implements it once, and hands each command to
/// the function of its domain.
///
/// It exists so that the core can apply a command without knowing what it says. A function with these arguments is
/// an `Apply`.
pub trait Apply<C, E>: Send + Sync {
    /// Applies one command and returns the form it made, when it made one. What it changes and says goes through
    /// `change`, which carries the command as its origin.
    ///
    /// # Errors
    ///
    /// Returns the [`Refusal`] that the sender gets when the command cannot be done. It has to find that out before
    /// it changes or says anything, because nothing is taken back. A build with debug assertions stops when it does
    /// not.
    fn apply(&self, command: &C, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal>;
}

impl<C, E, F> Apply<C, E> for F
where
    F: Fn(&C, &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> + Send + Sync,
{
    fn apply(&self, command: &C, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
        self(command, change)
    }
}

/// What one step did with the commands it was given. What happened in the game is in the event log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepReport {
    /// The tick that was made.
    pub tick: Tick,
    /// One answer for every command of the batch, in the order of the batch.
    pub answers: Vec<Answered>,
}

/// A system states a store that the world does not have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoStore {
    /// The system.
    pub system: SystemId,
    /// The store it states.
    pub store: StoreId,
}

impl fmt::Display for NoStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the system `{}` states the store `{}`, which was never added",
            self.system, self.store
        )
    }
}

impl std::error::Error for NoStore {}

/// How many worlds this program made, which gives each its own number.
static WORLDS: AtomicU64 = AtomicU64::new(0);

/// The whole simulation: its state, its event log, its systems, and what applies and checks its commands.
///
/// It exists so that there is one thing that owns the state and one way to move it on. From outside it can only be
/// read. A step and a repair are made by a [`SimLoop`](crate::SimLoop) and by nothing else, which the compiler holds: the
/// functions are not public. `C` is the command of the game and `E` its event; the core knows neither.
pub struct SimWorld<C, E> {
    /// Which world this is, among those of this program. It is no state: it is never hashed or saved, and only
    /// tells a reader that its place belongs to another world, such as the one before a load.
    id: u64,
    /// The last tick that was made.
    tick: Tick,
    stores: Stores,
    events: EventLog<E>,
    schedule: Schedule<E>,
    apply: Box<dyn Apply<C, E>>,
    gate: Box<dyn Gate<C>>,
    /// How many ticks before the present one are remembered, by the event log and by the marks of the stores.
    keep: u64,
}

impl<C, E> fmt::Debug for SimWorld<C, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SimWorld")
            .field("tick", &self.tick)
            .field("stores", &self.stores)
            .field("schedule", &self.schedule)
            .finish_non_exhaustive()
    }
}

impl<C, E> SimWorld<C, E> {
    /// A world before its first tick. `stores` holds the state the game starts with. Events and the marks of what
    /// changed are remembered for the present tick and `keep` ticks before it; a reader that falls further behind
    /// starts again from the present state.
    ///
    /// # Errors
    ///
    /// Returns [`NoStore`] when a system states a store that `stores` does not have.
    pub fn new(
        stores: Stores,
        schedule: Schedule<E>,
        apply: impl Apply<C, E> + 'static,
        gate: impl Gate<C> + 'static,
        keep: u64,
    ) -> Result<Self, NoStore> {
        if let Some((system, store)) = schedule
            .stated_stores()
            .find(|(_, store)| !stores.has(*store))
        {
            return Err(NoStore { system, store });
        }
        Ok(Self {
            id: WORLDS.fetch_add(1, Ordering::Relaxed),
            tick: Tick(0),
            stores,
            events: EventLog::new(keep, EventSeq(0)),
            schedule,
            apply: Box::new(apply),
            gate: Box::new(gate),
            keep,
        })
    }

    /// Which world this is, for [`Subscription`](crate::Subscription).
    pub(crate) const fn id(&self) -> u64 {
        self.id
    }

    /// The last tick that was made: 0 before the first.
    #[must_use]
    pub const fn tick(&self) -> Tick {
        self.tick
    }

    /// All state, to read it.
    #[must_use]
    pub const fn stores(&self) -> &Stores {
        &self.stores
    }

    /// What happened in the last ticks.
    #[must_use]
    pub const fn events(&self) -> &EventLog<E> {
        &self.events
    }

    /// The systems in their order.
    #[must_use]
    pub const fn schedule(&self) -> &Schedule<E> {
        &self.schedule
    }

    /// One digest of the tick and of all state. Two worlds that got the same commands have the same digest after
    /// every tick, on every machine.
    #[must_use]
    pub fn hash(&self, precision: Precision) -> Sha256 {
        let mut hash = StateHash::new(precision);
        hash.put(&self.tick);
        hash.put(self.stores.digest(precision).as_bytes().as_slice());
        hash.finish()
    }

    /// Puts the state of a save in the place of this one. `next_event` is the number of the next event in that game.
    ///
    /// For every reader this is another world. The state that was here comes back.
    pub(crate) fn load(
        &mut self,
        tick: Tick,
        mut stores: Stores,
        numbers: Numbers,
        next_event: EventSeq,
    ) -> Stores {
        assert!(
            stores.ids().eq(self.stores.ids()),
            "a world that has {:?} was given {stores:?}",
            self.stores
        );
        stores.go_on_with(numbers);
        // Whoever asks a store what changed since a tick of the game before this one is told to start again.
        stores.forget_through(tick);
        // The number goes on behind every position that somebody can hold, so none of them is taken for one of this
        // log. A world without an event has no such position, and the number is exactly that of the save.
        let end = self.events.end();
        let next = if end == EventSeq(0) {
            next_event
        } else {
            next_event.max(EventSeq(end.0 + 1))
        };
        self.id = WORLDS.fetch_add(1, Ordering::Relaxed);
        self.tick = tick;
        self.events = EventLog::new(self.keep, next);
        std::mem::replace(&mut self.stores, stores)
    }

    /// Puts the shards of another machine in the place of these, as they were there at the end of the same tick. It
    /// sends no event. A reader learns of it like of a change in the next tick, whether it was told of this one or not.
    pub(crate) fn repair(
        &mut self,
        shards: &ShardMap,
        snapshot: &ShardSnapshot,
        keys: SessionKeys<'_>,
    ) -> Result<RepairReport, SaveError> {
        if snapshot.tick() != self.tick {
            let problem = format!(
                "it is of tick {}, and this is {}",
                snapshot.tick(),
                self.tick
            );
            return Err(SaveError::Damaged {
                part: Part::Head,
                damage: Damage::Value { at: 0, problem },
            });
        }
        shards.set(&mut self.stores, self.tick.next(), snapshot, keys)
    }

    /// Makes one tick: every command of the batch passes the gate and is applied, in the order of the batch, and
    /// then every system runs once.
    pub(crate) fn step(&mut self, batch: CommandBatch<C>) -> StepReport {
        let tick = batch.tick();
        debug_assert_eq!(tick, self.tick.next(), "the loop makes every tick once");
        self.tick = tick;
        self.events.begin(tick);
        if let Some(old) = tick.0.checked_sub(self.keep.saturating_add(1)) {
            self.stores.forget_through(Tick(old));
        }

        let mut answers = Vec::with_capacity(batch.commands().len());
        // The commands of one source stand together. This is the source of the last one, and which of its commands
        // in this tick that was.
        let mut run: Option<(CommandSource, u32)> = None;
        for envelope in batch.into_commands() {
            let nth = match &mut run {
                Some((source, nth)) if *source == envelope.source => {
                    *nth = nth.saturating_add(1);
                    *nth
                }
                _ => {
                    run = Some((envelope.source.clone(), 1));
                    1
                }
            };
            let answer = if nth > self.gate.most_in_a_tick(&envelope.source) {
                Answer::Dropped
            } else if let Err(refusal) = self.gate.check(&envelope) {
                Answer::Refused(refusal)
            } else {
                let origin = Origin::Command {
                    source: envelope.source.clone(),
                    seq: envelope.seq,
                };
                let mut change = Change::new(&mut self.stores, &mut self.events, tick, origin);
                match self.apply.apply(&envelope.command, &mut change) {
                    Ok(created) => Answer::Applied { tick, created },
                    Err(refusal) => {
                        debug_assert!(
                            !change.wrote(),
                            "a command of {:?} was refused after it changed something: {refusal}",
                            envelope.source
                        );
                        Answer::Refused(refusal)
                    }
                }
            };
            answers.push(Answered {
                source: envelope.source,
                seq: envelope.seq,
                answer,
            });
        }

        self.schedule.run(&mut self.stores, &mut self.events, tick);
        StepReport { tick, answers }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Inbox;
    use crate::ids::ModId;
    use crate::schedule::{Access, SimSystem};
    use crate::store::StoreKey;
    use crate::testing::{COUNTS, COUNTS_WRITE, Happened, Order, TOTALS, form, from, sum, world};

    /// Makes the next tick of `world` from these commands, which may come in any order.
    fn step(
        world: &mut SimWorld<Order, Happened>,
        commands: Vec<(CommandSource, u64, Order)>,
    ) -> StepReport {
        let tick = world.tick().next();
        let mut inbox = Inbox::new(tick);
        for (source, seq, order) in commands {
            inbox.take_in(from(source, seq, tick.0, order)).unwrap();
        }
        world.step(inbox.next_batch(&[]))
    }

    fn player(seq: u64, order: Order) -> (CommandSource, u64, Order) {
        (CommandSource::Input, seq, order)
    }

    fn applied(tick: u64, created: Option<FormId>) -> Answer {
        Answer::Applied {
            tick: Tick(tick),
            created,
        }
    }

    fn said(world: &SimWorld<Order, Happened>, from: EventSeq) -> Vec<(Tick, Origin, Happened)> {
        world
            .events()
            .since(from)
            .unwrap()
            .map(|record| (record.tick, record.origin.clone(), record.event.clone()))
            .collect()
    }

    #[test]
    fn a_command_is_applied_before_the_systems_run() {
        let mut world = world(2);
        assert_eq!(world.tick(), Tick(0));
        let report = step(&mut world, vec![player(1, Order::Set(1, 32))]);
        assert_eq!((report.tick, world.tick()), (Tick(1), Tick(1)));
        // The system of the same tick has seen what the command changed.
        assert_eq!(world.stores().get(TOTALS).get(sum()), Some(&42));
        let command = Origin::Command {
            source: CommandSource::Input,
            seq: 1,
        };
        assert_eq!(
            said(&world, EventSeq(0)),
            [
                (Tick(1), command.clone(), Happened::Counted(form(1), 32)),
                (
                    Tick(1),
                    Origin::System(SystemId("total")),
                    Happened::Summed(42)
                ),
            ]
        );
        assert_eq!(
            world.stores().get(COUNTS).mark(form(1)).unwrap().origin,
            command
        );
    }

    #[test]
    fn a_command_that_is_applied_names_its_tick_and_the_form_it_made() {
        let mut world = world(1);
        step(&mut world, vec![]);
        let report = step(
            &mut world,
            vec![player(1, Order::Set(7, 1)), player(2, Order::Set(7, 2))],
        );
        let answers: Vec<_> = report
            .answers
            .into_iter()
            .map(|answered| answered.answer)
            .collect();
        assert_eq!(answers, [applied(2, Some(form(7))), applied(2, None)]);
    }

    #[test]
    fn a_refused_command_changes_nothing_and_is_answered() {
        let commands = |with_refused: bool| {
            let mut commands = vec![player(1, Order::Add(1, 5))];
            if with_refused {
                commands.push(player(2, Order::Add(9, 5)));
                commands.push(player(3, Order::Remove(9)));
                let a_mod = CommandSource::CodeMod("apple".parse::<ModId>().unwrap());
                commands.push((a_mod, 1, Order::Set(1, 0)));
            }
            commands.push(player(4, Order::Remove(2)));
            commands
        };
        let mut plain = world(2);
        let mut with_refused = world(2);
        step(&mut plain, commands(false));
        let report = step(&mut with_refused, commands(true));

        let answers: Vec<_> = report
            .answers
            .iter()
            .map(|answered| (answered.seq, answered.answer.clone()))
            .collect();
        let no_count = |local| {
            Answer::Refused(Refusal::Impossible {
                reason: format!("{:?} has no count", form(local)),
            })
        };
        let not_allowed = Answer::Refused(Refusal::NotAllowed {
            permission: COUNTS_WRITE,
        });
        assert_eq!(
            answers,
            [
                (1, applied(1, None)),
                (2, no_count(9)),
                (3, no_count(9)),
                (4, applied(1, None)),
                (1, not_allowed),
            ]
        );
        // Those before and after a refused command were applied, and nothing else happened.
        assert_eq!(
            with_refused.hash(Precision::Exact),
            plain.hash(Precision::Exact)
        );
        assert_eq!(said(&with_refused, EventSeq(0)), said(&plain, EventSeq(0)));
        assert_eq!(
            with_refused.stores().get(COUNTS).changed_since(Tick(0)),
            plain.stores().get(COUNTS).changed_since(Tick(0))
        );
    }

    #[test]
    fn what_a_source_sends_over_the_limit_of_a_tick_is_dropped_and_answered() {
        let mut world = world(1);
        let mut commands: Vec<_> = (1..=5)
            .map(|seq| (CommandSource::Console, seq, Order::Add(1, 1)))
            .collect();
        // The limit counts for one source, and one that is refused counts too.
        commands[1].2 = Order::Add(9, 1);
        commands.extend((1..=5).map(|seq| player(seq, Order::Add(1, 100))));
        let report = step(&mut world, commands);
        let console: Vec<bool> = report
            .answers
            .iter()
            .filter(|answered| answered.source == CommandSource::Console)
            .map(|answered| answered.answer == Answer::Dropped)
            .collect();
        assert_eq!(console, [false, false, false, true, true]);
        assert_eq!(report.answers.len(), 10);
        assert_eq!(world.stores().get(COUNTS).get(form(1)), Some(&512));
        // The next tick starts to count again.
        let report = step(
            &mut world,
            vec![(CommandSource::Console, 6, Order::Add(1, 1))],
        );
        assert_eq!(report.answers[0].answer, applied(2, None));
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "was refused after it changed something")]
    fn a_command_that_writes_and_then_refuses_is_a_fault() {
        step(&mut world(1), vec![player(1, Order::WriteThenRefuse(1))]);
    }

    #[test]
    fn the_hash_covers_the_tick_and_every_store() {
        let mut one = world(3);
        let mut other = world(3);
        assert_eq!(one.hash(Precision::Exact), other.hash(Precision::Exact));
        step(&mut one, vec![]);
        assert_ne!(one.hash(Precision::Exact), other.hash(Precision::Exact));
        step(&mut other, vec![player(1, Order::Add(2, 1))]);
        assert_ne!(one.hash(Precision::Rounded), other.hash(Precision::Rounded));
        step(&mut one, vec![player(1, Order::Add(2, 1))]);
        step(&mut other, vec![]);
        assert_eq!(one.hash(Precision::Exact), other.hash(Precision::Exact));
        assert_eq!(one.hash(Precision::Rounded), other.hash(Precision::Rounded));
    }

    #[test]
    fn events_and_marks_are_kept_for_the_same_ticks() {
        let mut world = world(1);
        for tick in 1..=7 {
            step(&mut world, vec![player(tick, Order::Add(1, 1))]);
        }
        // The world keeps 4 ticks before the present one: the ticks 3 to 7.
        let oldest = world
            .events()
            .since(EventSeq(0))
            .map(drop)
            .unwrap_err()
            .oldest;
        assert_eq!(world.events().get(oldest).unwrap().tick, Tick(3));
        let counts = world.stores().get(COUNTS);
        assert!(!counts.changed_since(Tick(2)).full);
        assert!(counts.changed_since(Tick(1)).full);
    }

    /// States a store that the world of the tests does not have.
    struct Lost;

    impl SimSystem<Happened> for Lost {
        fn id(&self) -> SystemId {
            SystemId("lost")
        }

        fn access(&self) -> Access {
            Access::new()
                .reads(COUNTS)
                .writes(StoreKey::<u8>::new("test.nowhere"))
        }

        fn run(&self, _: &mut Change<'_, Happened>) {}
    }

    #[test]
    fn a_world_is_not_made_when_a_system_states_a_store_that_is_not_there() {
        let mut stores = Stores::new();
        stores.add(COUNTS).unwrap();
        let schedule = Schedule::new([Box::new(Lost) as Box<dyn SimSystem<_>>]).unwrap();
        let refused = SimWorld::new(
            stores,
            schedule,
            crate::testing::apply,
            crate::testing::Door,
            0,
        )
        .unwrap_err();
        assert_eq!(
            refused,
            NoStore {
                system: SystemId("lost"),
                store: StoreId("test.nowhere"),
            }
        );
        assert_eq!(
            refused.to_string(),
            "the system `lost` states the store `test.nowhere`, which was never added"
        );
    }

    #[test]
    fn a_world_can_go_to_another_thread() {
        fn sendable<T: Send + Sync>(_: &T) {}
        let world = world(1);
        sendable(&world);
        let shown = format!("{world:?}");
        assert!(
            shown.starts_with("SimWorld { tick: Tick(0), stores: {StoreId(\"test.counts\")"),
            "{shown}"
        );
    }
}
