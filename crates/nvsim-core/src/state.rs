// SPDX-License-Identifier: GPL-3.0-only

//! [`WorldState`]: what a world is at the end of a tick, and [`TickChanges`]: what one tick made of it.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use nvbase_digest::Sha256;

use crate::event::{EventLog, EventRecord, EventSeq};
use crate::form::made::Numbers;
use crate::hash::{Precision, StateHash};
use crate::ids::Tick;
use crate::stores::{Stores, StoresWritten};

/// How many worlds this program made, which gives each its own number.
static WORLDS: AtomicU64 = AtomicU64::new(0);

/// What a world is at the end of a tick: its stores with all forms, and what happened in the last ticks. This is what
/// everybody reads. `E` is the event of the game.
///
/// A [`SimWorld`](crate::SimWorld) has one and moves it on. A clone of it stands still, so somebody can read it while the
/// world makes the next tick on another thread, and [`WorldState::follow`] brings it one tick further afterwards. A reader
/// that was told of one of the two goes on with the other.
#[derive(Clone)]
pub struct WorldState<E> {
    /// Of which world this is, among those of this program. It is no state: it is never hashed or saved, and only
    /// tells a reader that its place belongs to another world, such as the one before a load.
    id: u64,
    /// The last tick that was made.
    tick: Tick,
    pub(crate) stores: Stores,
    pub(crate) events: EventLog<E>,
    /// How many ticks before the present one are remembered, by the event log and by the marks of the stores.
    keep: u64,
}

impl<E> fmt::Debug for WorldState<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WorldState")
            .field("tick", &self.tick)
            .field("stores", &self.stores)
            .finish_non_exhaustive()
    }
}

/// What one tick made of a [`WorldState`]: every value that it wrote or removed, every form that it made or changed, and
/// what happened. It is as large as the change and not as the world.
pub struct TickChanges<E> {
    world: u64,
    tick: Tick,
    stores: StoresWritten,
    events: Vec<EventRecord<E>>,
}

impl<E> fmt::Debug for TickChanges<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TickChanges")
            .field("tick", &self.tick)
            .finish_non_exhaustive()
    }
}

impl<E> TickChanges<E> {
    /// The tick that made them.
    #[must_use]
    pub const fn tick(&self) -> Tick {
        self.tick
    }

    /// What happened in the tick, the oldest first.
    #[must_use]
    pub fn events(&self) -> &[EventRecord<E>] {
        &self.events
    }
}

impl<E> WorldState<E> {
    /// The state before the first tick.
    pub(crate) fn new(mut stores: Stores, keep: u64) -> Self {
        // What the stores begin with was made by no tick.
        stores.end();
        Self {
            id: WORLDS.fetch_add(1, Ordering::Relaxed),
            tick: Tick(0),
            stores,
            events: EventLog::new(keep, EventSeq(0)),
            keep,
        }
    }

    /// Of which world this is, for [`Subscription`](crate::Subscription).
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
        stores.end();
        // The number goes on behind every position that somebody can hold, so none of them is taken for one of this
        // log. A world without an event has no such position, and the number is exactly that of the save.
        let end = self.events.end();
        let next = if end == EventSeq(0) {
            next_event
        } else {
            next_event.max(EventSeq(end.0 + 1))
        };
        let new = Self {
            id: WORLDS.fetch_add(1, Ordering::Relaxed),
            tick,
            stores,
            events: EventLog::new(self.keep, next),
            keep: self.keep,
        };
        std::mem::replace(self, new).stores
    }

    /// Begins the next tick, and forgets what is too old.
    pub(crate) fn begin(&mut self, tick: Tick) {
        debug_assert_eq!(tick, self.tick.next(), "the loop makes every tick once");
        self.tick = tick;
        self.events.begin(tick);
        self.stores.begin();
        if let Some(old) = tick.0.checked_sub(self.keep.saturating_add(1)) {
            self.stores.forget_through(Tick(old));
        }
    }
}

impl<E: Clone> WorldState<E> {
    /// What the last tick made of this state. Ask before anything else happens to it: a repair between two ticks counts
    /// with the next one.
    #[must_use]
    pub fn changes(&self) -> TickChanges<E> {
        TickChanges {
            world: self.id,
            tick: self.tick,
            stores: self.stores.written_in(self.tick),
            events: self.events.of_the_tick().cloned().collect(),
        }
    }

    /// Goes one tick on, as the state did of which this is a clone. The two are equal then, also in what they say of the
    /// ticks before.
    ///
    /// # Panics
    ///
    /// Panics when the changes are of another world or not of the next tick, because this state would be one that never was.
    pub fn follow(&mut self, changes: &TickChanges<E>) {
        let (own, theirs) = ((self.id, self.tick.next()), (changes.world, changes.tick));
        assert_eq!(
            own, theirs,
            "the world and the tick that this state can follow"
        );
        self.begin(changes.tick);
        self.events.push_again(&changes.events);
        self.stores.write_again(changes.tick, &changes.stores);
        self.stores.end();
    }
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;
    use crate::change::Change;
    use crate::command::CommandSource;
    use crate::event::Origin;
    use crate::form::Forms;
    use crate::ids::SystemId;
    use crate::project::{Projection, Subscription};
    use crate::store::StoreKey;
    use crate::testing::{COUNTS, Happened, Order, TOTALS, apply, form, stores, sum};
    use nvdata_resolve::FormId;

    type State = WorldState<Happened>;

    /// Four counts. The state remembers 4 ticks.
    fn state() -> State {
        WorldState::new(stores(4), 4)
    }

    /// Makes a tick from these orders. One that is refused changes nothing.
    fn tick(state: &mut State, orders: &[Order]) {
        let tick = state.tick().next();
        state.begin(tick);
        for (seq, order) in (0..).zip(orders) {
            let source = CommandSource::Input;
            let origin = Origin::Command { source, seq };
            let mut change = Change::new(&mut state.stores, &mut state.events, tick, origin);
            let _ = apply(order, &mut change);
        }
        let origin = Origin::System(SystemId("total"));
        let total = state.stores.get(COUNTS).len() as u64;
        let mut totals = state.stores.get_mut(TOTALS).at(tick, &origin);
        totals.insert(sum(), total);
        state.stores.end();
    }

    /// Everything that somebody can learn from a state.
    fn all_of(state: &State) -> (Sha256, String) {
        let said = format!(
            "{:?}",
            (
                state.tick(),
                state.stores().get(COUNTS),
                state.stores().get(TOTALS),
                state.stores().numbers(),
                state.events(),
            )
        );
        (state.hash(Precision::Exact), said)
    }

    fn order() -> impl Strategy<Value = Order> {
        let local = 1_u32..7;
        prop_oneof![
            (local.clone(), 0_u64..9).prop_map(|(local, count)| Order::Set(local, count)),
            (local.clone(), 1_u64..9).prop_map(|(local, more)| Order::Add(local, more)),
            local.prop_map(Order::Remove),
            (0_u32..9).prop_map(Order::Make),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(128))]

        /// A repair is a change between two ticks, which counts with the next one.
        #[test]
        fn a_copy_that_follows_is_the_same_in_every_answer(
            ticks in vec((vec(order(), 0..6), any::<bool>()), 1..14),
            copied in 0_usize..14,
            copied_after_the_repair in any::<bool>(),
        ) {
            let mut first = state();
            let mut copy = None;
            for (number, (orders, is_repaired)) in ticks.iter().enumerate() {
                let is_now = number == copied.min(ticks.len() - 1);
                if is_now && !copied_after_the_repair {
                    copy = Some(first.clone());
                }
                if *is_repaired {
                    let origin = Origin::System(SystemId("repair"));
                    let next = first.tick().next();
                    first.stores.get_mut(COUNTS).at(next, &origin).insert(form(3), 77);
                }
                if is_now && copied_after_the_repair {
                    copy = Some(first.clone());
                }
                tick(&mut first, orders);
                if let Some(copy) = &mut copy {
                    copy.follow(&first.changes());
                    prop_assert_eq!(all_of(copy), all_of(&first));
                }
            }
        }
    }

    /// The count of a form.
    struct Counts;

    impl Projection for Counts {
        type Value = u64;
        type Row = u64;
        const STORE: StoreKey<u64> = COUNTS;

        fn row(_: FormId, count: &u64, _: Forms<'_>) -> u64 {
            *count
        }
    }

    #[test]
    fn a_reader_goes_on_with_a_copy_and_is_told_of_each_tick() {
        let mut first = state();
        let mut copy = first.clone();
        let (mut of_first, _) = first.subscribe::<Counts>();
        let (mut of_both, _) = first.subscribe::<Counts>();
        for orders in [[Order::Add(1, 1)], [Order::Remove(2)], [Order::Make(5)]] {
            tick(&mut first, &orders);
            copy.follow(&first.changes());
            let delta = copy.project(&mut of_both);
            assert!(!delta.full);
            assert_eq!(delta, first.project(&mut of_first));
        }
    }

    #[test]
    fn a_copy_that_follows_gives_the_same_parts_of_a_full_delivery() {
        let mut first = state();
        let mut copy = first.clone();
        // Two readers that take a full delivery in parts of one row, one of each state.
        let mut of_first = Subscription::<Counts>::default();
        let mut of_copy = Subscription::<Counts>::default();
        of_first.takes(1);
        of_copy.takes(1);
        let first_part = first.project(&mut of_first);
        assert!(first_part.full && first_part.added.len() == 1);
        assert_eq!(first_part, copy.project(&mut of_copy));
        assert!(of_first.is_behind());
        for orders in [
            [Order::Add(1, 1)],
            [Order::Remove(2)],
            [Order::Make(5)],
            [Order::Set(4, 3)],
            [Order::Add(3, 2)],
        ] {
            tick(&mut first, &orders);
            copy.follow(&first.changes());
            // What the tick changed is told the same in both, and so is the next part, as the rows are now.
            assert_eq!(first.project(&mut of_first), copy.project(&mut of_copy));
            assert_eq!(
                first.project_more(&mut of_first),
                copy.project_more(&mut of_copy)
            );
            assert_eq!(first.still_to_come(&of_first), copy.still_to_come(&of_copy));
            assert_eq!(all_of(&copy), all_of(&first));
        }
        assert!(!of_first.is_behind() && !of_copy.is_behind());
    }

    #[test]
    fn a_copy_that_follows_after_a_load_is_the_same_in_every_answer() {
        let mut first = state();
        tick(&mut first, &[Order::Add(1, 1)]);
        tick(&mut first, &[Order::Remove(2)]);
        // Two readers that were told of the game before the load.
        let (mut of_first, _) = first.subscribe::<Counts>();
        let (mut of_copy, _) = first.subscribe::<Counts>();
        // A load puts the state of a save in the place of this one, and the old state comes back.
        let before = first.load(Tick(2), stores(3), Numbers::default(), EventSeq(0));
        assert_eq!(before.get(COUNTS).len(), 3);
        let mut copy = first.clone();
        for orders in [[Order::Add(1, 1)], [Order::Make(4)], [Order::Remove(3)]] {
            tick(&mut first, &orders);
            copy.follow(&first.changes());
            assert_eq!(all_of(&copy), all_of(&first));
            // A reader of the game before the load is told everything again, and then what each tick
            // changed, the same in both.
            assert_eq!(first.project(&mut of_first), copy.project(&mut of_copy));
            // So is what a reader that asks for changes since a tick of the game before the load is told.
            for since in 0..=2 {
                assert_eq!(
                    first.stores().get(COUNTS).changed_since(Tick(since)),
                    copy.stores().get(COUNTS).changed_since(Tick(since))
                );
            }
            // And what a save looks at.
            for key in [COUNTS, TOTALS] {
                assert_eq!(
                    first.stores().get(key).touched().collect::<Vec<_>>(),
                    copy.stores().get(key).touched().collect::<Vec<_>>()
                );
            }
        }
    }

    #[test]
    fn changes_hold_the_events_of_their_tick_and_nothing_older() {
        let mut state = state();
        tick(&mut state, &[Order::Set(1, 5), Order::Set(2, 6)]);
        tick(&mut state, &[Order::Set(3, 7)]);
        let changes = state.changes();
        assert_eq!(changes.tick(), Tick(2));
        let happened = changes.events().iter().map(|record| &record.event);
        let counted = Happened::Counted(form(3), 7);
        assert_eq!(happened.collect::<Vec<_>>(), [&counted]);
    }

    #[test]
    #[should_panic(expected = "the world and the tick that this state can follow")]
    fn a_state_follows_no_tick_but_the_next() {
        let mut first = state();
        let mut copy = first.clone();
        tick(&mut first, &[]);
        tick(&mut first, &[]);
        copy.follow(&first.changes());
    }

    #[test]
    #[should_panic(expected = "the world and the tick that this state can follow")]
    fn a_state_follows_no_other_world() {
        let mut first = state();
        tick(&mut first, &[]);
        state().follow(&first.changes());
    }
}
