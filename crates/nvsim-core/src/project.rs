// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get: owned rows, and after the first time only what changed.

use std::fmt;
use std::marker::PhantomData;

use nvdata_resolve::FormId;

use crate::event::EventSeq;
use crate::form::Forms;
use crate::ids::{StoreId, Tick};
use crate::state::WorldState;
use crate::store::{Seen, StoreKey};
use crate::stores::Stores;

/// A kind of row that a reader can subscribe to: which store it is made from, and how.
///
/// It exists so that a reader never holds a reference into the simulation. A row is a plain copy of what the reader
/// needs, made only when somebody asked for this kind.
pub trait Projection: 'static {
    /// The values of the store.
    type Value: 'static;
    /// What the reader gets for one form.
    type Row;
    /// The store that the rows belong to: there is a row for every form that has a value here, and for no other. Its marks
    /// say which rows are made again.
    const STORE: StoreKey<Self::Value>;
    /// The stores beside it, whose marks make a row again too. They say more about a form that has a value in
    /// [`Projection::STORE`]: a value of one that has none there makes no row. Most kinds have none.
    const BESIDE: &'static [StoreId] = &[];

    /// The row of one form. `forms` gives what the plugins say about it, such as its base object. A row is made again
    /// when the value changes, or when one beside it does, and for no other reason.
    fn row(id: FormId, value: &Self::Value, forms: Forms<'_>) -> Self::Row;

    /// The row of one form, with what the stores beside the own one say about it. This is what a reader gets. A kind that
    /// names stores in [`Projection::BESIDE`] writes it, and asks `stores` for those and for no other: what it takes from
    /// another one is old as soon as that one changes. It asks each for the value of this form and of no other form, for
    /// the same reason.
    fn row_beside(id: FormId, value: &Self::Value, stores: &Stores) -> Self::Row {
        Self::row(id, value, stores.forms())
    }
}

/// The place of one reader: up to which tick of which world it was told. The reader keeps it and hands it in with
/// every [`WorldState::project`], so the world keeps no list of readers. Handed to another world, such as the one
/// that a load made, it starts again with a full delivery.
pub struct Subscription<P> {
    world: u64,
    told: Tick,
    kind: PhantomData<fn() -> P>,
}

impl<P> fmt::Debug for Subscription<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Subscription")
            .field("told", &self.told)
            .finish_non_exhaustive()
    }
}

/// What changed for one reader since it was last told, as owned data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectionDelta<R> {
    /// The state is that of the end of this tick.
    pub tick: Tick,
    /// The position in the event log that belongs to this delivery: the events from here on happened after it. A
    /// reader that starts with a full delivery reads events from here, so it misses none and sees none twice.
    pub events: EventSeq,
    /// The reader drops what it had: `added` holds everything. This is so for the first delivery, and when the
    /// reader was not told for longer than the world remembers.
    pub full: bool,
    /// Forms that the reader does not have yet, in the order of their ids.
    pub added: Vec<(FormId, R)>,
    /// Forms that the reader has, with their new row, in the order of their ids.
    pub changed: Vec<(FormId, R)>,
    /// Forms that the reader has and that are gone, in the order of their ids.
    pub removed: Vec<FormId>,
}

impl<E> WorldState<E> {
    /// Starts a reader of one kind of row. The first delivery comes at once and holds everything.
    ///
    /// # Panics
    ///
    /// Panics like [`Stores::get`](crate::Stores::get) when the world has no store for this kind, also when it is one
    /// beside its own.
    #[must_use]
    pub fn subscribe<P: Projection>(&self) -> (Subscription<P>, ProjectionDelta<P::Row>) {
        let subscription = Subscription {
            world: self.id(),
            told: self.tick(),
            kind: PhantomData,
        };
        (subscription, self.delta::<P>(None))
    }

    /// What changed for this reader since it was last told. Rows are made for those forms only.
    ///
    /// # Panics
    ///
    /// Panics like [`WorldState::subscribe`].
    pub fn project<P: Projection>(
        &self,
        subscription: &mut Subscription<P>,
    ) -> ProjectionDelta<P::Row> {
        let told = (subscription.world == self.id()).then_some(subscription.told);
        let delta = self.delta::<P>(told);
        subscription.world = self.id();
        subscription.told = self.tick();
        delta
    }

    fn delta<P: Projection>(&self, since: Option<Tick>) -> ProjectionDelta<P::Row> {
        let mut delta = ProjectionDelta {
            tick: self.tick(),
            events: self.events().end(),
            full: false,
            added: Vec::new(),
            changed: Vec::new(),
            removed: Vec::new(),
        };
        let stores = self.stores();
        let store = stores.get(P::STORE);
        let beside = Self::beside::<P>(stores, since);
        // Who has to be told everything by one of the stores is told everything by all of them.
        let since = since.filter(|_| beside.is_some());
        delta.full = store.visit_since(since, |id, seen| match seen {
            Seen::Added(value) => delta.added.push((id, P::row_beside(id, value, stores))),
            Seen::Changed(value) => delta.changed.push((id, P::row_beside(id, value, stores))),
            Seen::Removed => delta.removed.push(id),
        });
        let beside = beside.filter(|beside| !delta.full && !beside.is_empty());
        let Some(beside) = beside else { return delta };
        let of_own_store = delta.changed.len();
        for id in beside {
            let is_told = |rows: &[(FormId, P::Row)]| rows.binary_search_by_key(&id, |row| row.0);
            let is_told =
                is_told(&delta.added).is_ok() || is_told(&delta.changed[..of_own_store]).is_ok();
            // What the own store says nothing of has the value that it had, so the reader has a row of it.
            if let Some(value) = store.get(id).filter(|_| !is_told) {
                delta.changed.push((id, P::row_beside(id, value, stores)));
            }
        }
        delta.changed.sort_by_key(|(id, _)| *id);
        delta
    }

    /// The forms with a mark since then in a store beside the own one of this kind, each once and in the order of the ids.
    /// Nothing when one of the stores forgot what changed since then, or nobody was told before.
    fn beside<P: Projection>(stores: &Stores, since: Option<Tick>) -> Option<Vec<FormId>> {
        let changes = P::BESIDE.iter();
        // Every store is asked before anything else, so the first reader of all is told of one that is missing.
        let changes: Vec<_> = changes
            .map(|store| stores.changed_since(*store, since))
            .collect();
        let mut ids = Vec::new();
        for changes in changes {
            let changes = changes?;
            if changes.full {
                return None;
            }
            ids.extend(changes.added);
            ids.extend(changes.changed);
            ids.extend(changes.removed);
        }
        ids.sort_unstable();
        ids.dedup();
        Some(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{CommandSource, Inbox};
    use crate::testing::{COUNTS, Happened, Order, form, from, world};
    use crate::world::SimWorld;
    use proptest::prelude::*;
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    type World = SimWorld<Order, Happened>;

    /// What a display would show for a form: its count as text.
    struct Labels;

    impl Projection for Labels {
        type Value = u64;
        type Row = String;
        const STORE: StoreKey<u64> = COUNTS;

        fn row(_: FormId, count: &u64, _: Forms<'_>) -> String {
            format!("{count} pieces")
        }
    }

    /// Makes the next tick from these orders of the player.
    fn step(world: &mut World, seq: &mut u64, orders: Vec<Order>) {
        let tick = world.tick().next();
        let mut inbox = Inbox::new(tick);
        for order in orders {
            *seq += 1;
            let envelope = from(CommandSource::Input, *seq, tick.0, order);
            inbox.take_in(envelope).unwrap();
        }
        world.step(inbox.next_batch(&[]));
    }

    fn labelled(rows: &[(u32, &str)]) -> Vec<(FormId, String)> {
        rows.iter()
            .map(|(local, label)| (form(*local), (*label).to_owned()))
            .collect()
    }

    #[test]
    fn the_first_delivery_is_full_and_the_next_holds_only_changes() {
        let mut world = world(3);
        let mut seq = 0;
        step(&mut world, &mut seq, vec![Order::Add(1, 1)]);
        let (mut reader, first) = world.subscribe::<Labels>();
        assert_eq!(
            first,
            ProjectionDelta {
                tick: Tick(1),
                events: world.events().end(),
                full: true,
                added: labelled(&[(1, "11 pieces"), (2, "10 pieces"), (3, "10 pieces")]),
                changed: Vec::new(),
                removed: Vec::new(),
            }
        );
        // Nothing happened since: nothing is told.
        let nothing = world.project(&mut reader);
        assert!(!nothing.full);
        assert_eq!(
            (
                nothing.added.len(),
                nothing.changed.len(),
                nothing.removed.len()
            ),
            (0, 0, 0)
        );

        let events = world.events().end();
        step(
            &mut world,
            &mut seq,
            vec![Order::Add(2, 5), Order::Set(8, 1)],
        );
        step(
            &mut world,
            &mut seq,
            vec![Order::Remove(3), Order::Add(2, 5)],
        );
        let next = world.project(&mut reader);
        assert_eq!(
            next,
            ProjectionDelta {
                tick: Tick(3),
                events: world.events().end(),
                full: false,
                added: labelled(&[(8, "1 pieces")]),
                changed: labelled(&[(2, "20 pieces")]),
                removed: vec![form(3)],
            }
        );
        // The events from the position of a delivery on are those that happened after it.
        let since: Vec<Tick> = world
            .events()
            .since(events)
            .unwrap()
            .map(|record| record.tick)
            .collect();
        assert!(!since.is_empty() && since.iter().all(|tick| *tick > first.tick));
        assert_eq!(format!("{reader:?}"), "Subscription { told: Tick(3), .. }");
    }

    #[test]
    fn a_reader_that_was_not_told_for_too_long_gets_everything_again() {
        let mut world = world(2);
        let mut seq = 0;
        let (mut reader, _) = world.subscribe::<Labels>();
        // The world of the tests remembers 4 ticks before the present one.
        for _ in 0..5 {
            step(&mut world, &mut seq, vec![Order::Add(1, 1)]);
        }
        let mut in_time = Subscription {
            world: reader.world,
            told: reader.told,
            kind: PhantomData::<fn() -> Labels>,
        };
        assert!(!world.project(&mut in_time).full);
        step(&mut world, &mut seq, vec![Order::Remove(2)]);
        let late = world.project(&mut reader);
        assert!(late.full);
        assert_eq!(late.added, labelled(&[(1, "15 pieces")]));
        assert_eq!((late.changed.len(), late.removed.len()), (0, 0));
        assert!(!world.project(&mut reader).full);
    }

    #[test]
    fn a_subscription_of_another_world_starts_again() {
        let mut before = world(2);
        let mut seq = 0;
        step(&mut before, &mut seq, vec![Order::Add(1, 1)]);
        let (mut reader, _) = before.subscribe::<Labels>();
        // Another world at the same tick, as a load would make it, with other counts.
        let mut after = world(3);
        step(&mut after, &mut seq, vec![]);
        let first = after.project(&mut reader);
        assert!(first.full);
        assert_eq!(first.added.len(), 3);
        // From then on the reader follows the new world.
        step(&mut after, &mut seq, vec![Order::Remove(3)]);
        let next = after.project(&mut reader);
        assert_eq!((next.full, next.removed), (false, vec![form(3)]));
    }

    static ROWS_MADE: AtomicUsize = AtomicUsize::new(0);

    /// Counts how often a row is made. Only one test uses it.
    struct Counted;

    impl Projection for Counted {
        type Value = u64;
        type Row = u64;
        const STORE: StoreKey<u64> = COUNTS;

        fn row(_: FormId, count: &u64, _: Forms<'_>) -> u64 {
            ROWS_MADE.fetch_add(1, Ordering::Relaxed);
            *count
        }
    }

    #[test]
    fn a_kind_without_a_reader_builds_no_row() {
        let mut world = world(50);
        let mut seq = 0;
        for _ in 0..3 {
            step(
                &mut world,
                &mut seq,
                vec![Order::Add(1, 1), Order::Add(2, 1)],
            );
        }
        // Another kind has a reader. That makes no row of this kind.
        let (mut other, _) = world.subscribe::<Labels>();
        step(&mut world, &mut seq, vec![Order::Add(3, 1)]);
        let _ = world.project(&mut other);
        assert_eq!(ROWS_MADE.load(Ordering::Relaxed), 0);

        let (mut reader, first) = world.subscribe::<Counted>();
        assert_eq!(
            (first.added.len(), ROWS_MADE.load(Ordering::Relaxed)),
            (50, 50)
        );
        // After that a row is made for a form that changed, and for no other.
        step(
            &mut world,
            &mut seq,
            vec![Order::Add(3, 1), Order::Add(3, 1), Order::Add(4, 1)],
        );
        let delta = world.project(&mut reader);
        assert_eq!(
            (delta.changed.len(), ROWS_MADE.load(Ordering::Relaxed)),
            (2, 52)
        );
    }

    fn orders() -> impl Strategy<Value = Order> {
        prop_oneof![
            (1_u32..8, any::<u64>()).prop_map(|(local, count)| Order::Set(local, count)),
            (1_u32..8, 1_u64..5).prop_map(|(local, more)| Order::Add(local, more)),
            (1_u32..8).prop_map(Order::Remove),
        ]
    }

    proptest! {
        /// A reader that is told now and then, sometimes too late, and adds up what it is told has what the world has.
        #[test]
        fn the_deltas_added_up_equal_the_state(
            ticks in prop::collection::vec(
                (prop::collection::vec(orders(), 0..4), prop::bool::weighted(0.4)),
                0..40,
            ),
        ) {
            let mut world = world(4);
            let mut seq = 0;
            let (mut reader, first) = world.subscribe::<Labels>();
            prop_assert!(first.full);
            let mut copy: BTreeMap<FormId, String> = first.added.into_iter().collect();
            let mut read = first.events;
            for (orders, look) in ticks {
                step(&mut world, &mut seq, orders);
                if !look {
                    continue;
                }
                let delta = world.project(&mut reader);
                prop_assert_eq!(delta.tick, world.tick());
                if delta.full {
                    copy.clear();
                }
                for id in &delta.removed {
                    prop_assert!(copy.remove(id).is_some(), "{id:?} was not there to be removed");
                }
                for (id, row) in delta.added {
                    prop_assert!(copy.insert(id, row).is_none(), "{id:?} was there before it was added");
                }
                for (id, row) in delta.changed {
                    prop_assert!(copy.insert(id, row).is_some(), "{id:?} was not there to be changed");
                }
                let state: BTreeMap<FormId, String> = world
                    .stores()
                    .get(COUNTS)
                    .iter()
                    .map(|(id, count)| (id, Labels::row(id, count, world.stores().forms())))
                    .collect();
                prop_assert_eq!(&copy, &state);
                // The events between two deliveries are those of the ticks between them, when they are still kept.
                if let Ok(events) = world.events().since(read) {
                    prop_assert!(events.into_iter().all(|record| record.tick <= delta.tick));
                }
                prop_assert_eq!(delta.events, world.events().end());
                read = delta.events;
            }
        }
    }

    /// The tests of rows that are made from a store and from another one beside it.
    mod beside {
        use super::*;
        use crate::change::Change;
        use crate::command::{CommandEnvelope, Gate, Refusal};
        use crate::schedule::Schedule;

        /// What is written on a form, beside its count.
        const NOTES: StoreKey<u8> = StoreKey::new("test.notes");
        /// Another store beside it.
        const COLOURS: StoreKey<u8> = StoreKey::new("test.colours");
        /// A store that no row is made from.
        const OTHERS: StoreKey<u8> = StoreKey::new("test.others");

        /// A value for a form in one of the stores, or none any more.
        #[derive(Debug, Clone, Copy)]
        enum Write {
            Count(u32, Option<u64>),
            /// In the store with this name.
            Beside(&'static str, u32, Option<u8>),
        }

        impl Write {
            fn apply(self, change: &mut Change<'_, ()>) {
                match self {
                    Self::Count(local, value) => put(change, COUNTS, local, value),
                    Self::Beside(store, local, value) => {
                        put(change, StoreKey::new(store), local, value);
                    }
                }
            }
        }

        fn put<T: 'static>(
            change: &mut Change<'_, ()>,
            store: StoreKey<T>,
            local: u32,
            value: Option<T>,
        ) {
            let mut store = change.write(store);
            match value {
                Some(value) => store.insert(form(local), value),
                None => store.remove(form(local)),
            };
        }

        struct Open;

        impl Gate<Write> for Open {
            fn check(&self, _: &CommandEnvelope<Write>) -> Result<(), Refusal> {
                Ok(())
            }
        }

        type Noted = SimWorld<Write, ()>;

        /// A world that remembers 4 ticks, in which the forms 1 to 3 have the count 10.
        fn noted() -> Noted {
            let mut stores = crate::testing::stores(3);
            for store in [NOTES, COLOURS, OTHERS] {
                stores.add(store).unwrap();
            }
            let apply = |write: &Write, change: &mut Change<'_, ()>| {
                write.apply(change);
                Ok(None)
            };
            SimWorld::new(stores, Schedule::new([]).unwrap(), apply, Open, 4).unwrap()
        }

        /// Makes the next tick from these writes.
        fn tick(world: &mut Noted, writes: &[Write]) {
            let tick = world.tick().next();
            let mut inbox = Inbox::new(tick);
            for (at, write) in (1..).zip(writes) {
                let (source, seq) = (CommandSource::Input, tick.0 * 100 + at);
                let command = *write;
                let envelope = CommandEnvelope {
                    source,
                    seq,
                    tick,
                    command,
                };
                inbox.take_in(envelope).unwrap();
            }
            world.step(inbox.next_batch(&[]));
        }

        /// The count of a form, and what stands beside it.
        type Row = (u64, Option<u8>, Option<u8>);

        static ROWS_MADE: AtomicUsize = AtomicUsize::new(0);

        struct WithNotes;

        impl Projection for WithNotes {
            type Value = u64;
            type Row = Row;
            const STORE: StoreKey<u64> = COUNTS;
            const BESIDE: &'static [StoreId] = &[NOTES.id(), COLOURS.id()];

            fn row(_: FormId, count: &u64, _: Forms<'_>) -> Row {
                (*count, None, None)
            }

            fn row_beside(id: FormId, count: &u64, stores: &Stores) -> Row {
                let beside = |store| stores.get(store).get(id).copied();
                (*count, beside(NOTES), beside(COLOURS))
            }
        }

        /// The same, and counts its rows. Only one test uses it.
        struct CountedNotes;

        impl Projection for CountedNotes {
            type Value = u64;
            type Row = Row;
            const STORE: StoreKey<u64> = COUNTS;
            const BESIDE: &'static [StoreId] = WithNotes::BESIDE;

            fn row(id: FormId, count: &u64, forms: Forms<'_>) -> Row {
                WithNotes::row(id, count, forms)
            }

            fn row_beside(id: FormId, count: &u64, stores: &Stores) -> Row {
                ROWS_MADE.fetch_add(1, Ordering::Relaxed);
                WithNotes::row_beside(id, count, stores)
            }
        }

        fn note(local: u32, note: impl Into<Option<u8>>) -> Write {
            Write::Beside(NOTES.id().0, local, note.into())
        }

        fn colour(local: u32, colour: impl Into<Option<u8>>) -> Write {
            Write::Beside(COLOURS.id().0, local, colour.into())
        }

        fn count(local: u32, count: impl Into<Option<u64>>) -> Write {
            Write::Count(local, count.into())
        }

        #[test]
        fn a_row_is_made_again_once_when_both_its_stores_change_in_one_tick() {
            let mut world = noted();
            let (mut reader, first) = world.subscribe::<CountedNotes>();
            assert_eq!(first.added.len(), 3);
            assert_eq!(ROWS_MADE.swap(0, Ordering::Relaxed), 3);
            tick(
                &mut world,
                &[count(2, 5), note(2, 7), colour(2, 8), note(2, 9)],
            );
            let next = world.project(&mut reader);
            assert_eq!(next.changed, [(form(2), (5, Some(9), Some(8)))]);
            assert!(!next.full && next.added.is_empty() && next.removed.is_empty());
            assert_eq!(ROWS_MADE.swap(0, Ordering::Relaxed), 1);
            // Also when a mark is in one of the stores beside it alone, and in more than one tick.
            tick(&mut world, &[note(1, 1)]);
            tick(&mut world, &[note(1, None), colour(1, 2)]);
            let next = world.project(&mut reader);
            assert_eq!(next.changed, [(form(1), (10, None, Some(2)))]);
            assert_eq!(ROWS_MADE.load(Ordering::Relaxed), 1);
        }

        #[test]
        fn the_rows_stay_in_the_order_of_the_ids() {
            let mut world = noted();
            let (mut reader, _) = world.subscribe::<WithNotes>();
            let writes = [
                colour(3, 3),
                count(9, 1),
                count(2, 5),
                note(1, 1),
                count(8, 1),
                note(9, 4),
            ];
            tick(&mut world, &writes);
            let next = world.project(&mut reader);
            let ten = |note, colour| (10, note, colour);
            let changed = [
                (form(1), ten(Some(1), None)),
                (form(2), (5, None, None)),
                (form(3), ten(None, Some(3))),
            ];
            assert_eq!(next.changed, changed);
            assert_eq!(
                next.added,
                [(form(8), (1, None, None)), (form(9), (1, Some(4), None))]
            );
        }

        #[test]
        fn what_only_a_store_beside_it_has_makes_no_row() {
            let mut world = noted();
            tick(&mut world, &[note(7, 1)]);
            let (mut reader, first) = world.subscribe::<WithNotes>();
            assert_eq!(first.added.len(), 3);
            tick(&mut world, &[note(7, 2), colour(6, 1), note(7, None)]);
            let nothing = world.project(&mut reader);
            assert!(nothing.added.is_empty() && nothing.changed.is_empty());
            assert!(nothing.removed.is_empty() && !nothing.full);
            // It is there as soon as its own store has it, with what was beside it all the time.
            tick(&mut world, &[count(6, 4)]);
            let next = world.project(&mut reader);
            assert_eq!(next.added, [(form(6), (4, None, Some(1)))]);
        }

        #[test]
        fn a_form_that_goes_away_is_told_once_whatever_stands_beside_it() {
            let mut world = noted();
            let (mut reader, _) = world.subscribe::<WithNotes>();
            tick(
                &mut world,
                &[count(1, None), note(1, 1), note(2, 1), count(2, None)],
            );
            let next = world.project(&mut reader);
            assert_eq!(next.removed, [form(1), form(2)]);
            assert!(next.added.is_empty() && next.changed.is_empty());
            // A mark on what is gone already is none of the reader's.
            tick(&mut world, &[note(1, None)]);
            let next = world.project(&mut reader);
            assert!(next.removed.is_empty() && next.changed.is_empty());
        }

        #[test]
        fn a_reader_that_goes_on_in_another_world_gets_what_stands_beside_its_rows() {
            let mut before = noted();
            tick(&mut before, &[note(1, 1)]);
            let (mut reader, _) = before.subscribe::<WithNotes>();
            // As a load makes it: another world at the same tick, with another state.
            let mut after = noted();
            tick(&mut after, &[note(2, 2), count(1, None)]);
            let first = after.project(&mut reader);
            assert!(first.full && first.changed.is_empty());
            let ten = |note| (10, note, None);
            assert_eq!(first.added, [(form(2), ten(Some(2))), (form(3), ten(None))]);
            tick(&mut after, &[note(2, None)]);
            let next = after.project(&mut reader);
            assert_eq!(
                (next.full, next.changed),
                (false, vec![(form(2), ten(None))])
            );
        }

        static BARE_ROWS_MADE: AtomicUsize = AtomicUsize::new(0);

        /// A kind that names no store beside its own. Only one test uses it.
        struct Bare;

        impl Projection for Bare {
            type Value = u64;
            type Row = u64;
            const STORE: StoreKey<u64> = COUNTS;

            fn row(_: FormId, count: &u64, _: Forms<'_>) -> u64 {
                BARE_ROWS_MADE.fetch_add(1, Ordering::Relaxed);
                *count
            }
        }

        #[test]
        fn a_kind_that_names_no_store_beside_its_own_is_told_of_no_other_and_makes_no_row_for_it() {
            let mut world = noted();
            let (mut reader, _) = world.subscribe::<Bare>();
            BARE_ROWS_MADE.store(0, Ordering::Relaxed);
            let others = Write::Beside(OTHERS.id().0, 1, Some(1));
            tick(&mut world, &[note(1, 1), colour(2, 1), others]);
            let next = world.project(&mut reader);
            assert!(next.changed.is_empty() && next.added.is_empty());
            // Not even a list is made for the stores beside it.
            assert_eq!(
                WorldState::<()>::beside::<Bare>(world.stores(), Some(Tick(0)))
                    .unwrap()
                    .capacity(),
                0
            );
            assert_eq!(BARE_ROWS_MADE.load(Ordering::Relaxed), 0);
            // One that names others is not told of a store that it does not name.
            let (mut reader, _) = world.subscribe::<WithNotes>();
            tick(&mut world, &[others]);
            assert_eq!(world.project(&mut reader).changed, []);
        }

        #[test]
        #[should_panic(expected = "no store was added under `test.notes`")]
        fn a_store_beside_it_that_the_world_does_not_have_is_a_fault() {
            // Also before there is a row for which it would be asked.
            let _ = world(0).subscribe::<WithNotes>();
        }

        fn writes() -> impl Strategy<Value = Write> {
            let (value, local) = (|| prop::option::of(0_u8..3), 1_u32..6);
            prop_oneof![
                (local.clone(), value())
                    .prop_map(|(local, count)| Write::Count(local, count.map(u64::from))),
                (local.clone(), value()).prop_map(|(local, value)| note(local, value)),
                (local, value()).prop_map(|(local, value)| colour(local, value)),
            ]
        }

        proptest! {
            /// A reader that adds up what it is told has the rows that a new reader gets, whichever store changed.
            #[test]
            fn the_deltas_added_up_equal_a_first_delivery(
                ticks in prop::collection::vec(
                    (prop::collection::vec(writes(), 0..5), prop::bool::weighted(0.5)),
                    0..30,
                ),
            ) {
                let mut world = noted();
                let (mut reader, first) = world.subscribe::<WithNotes>();
                let mut copy: BTreeMap<FormId, Row> = first.added.into_iter().collect();
                for (writes, look) in ticks {
                    tick(&mut world, &writes);
                    if !look {
                        continue;
                    }
                    let delta = world.project(&mut reader);
                    if delta.full {
                        copy.clear();
                    }
                    for rows in [&delta.added, &delta.changed] {
                        prop_assert!(rows.windows(2).all(|two| two[0].0 < two[1].0));
                    }
                    for id in &delta.removed {
                        prop_assert!(copy.remove(id).is_some());
                    }
                    for (id, row) in delta.added {
                        prop_assert!(copy.insert(id, row).is_none());
                    }
                    for (id, row) in delta.changed {
                        prop_assert!(copy.insert(id, row).is_some());
                    }
                    let (_, state) = world.subscribe::<WithNotes>();
                    prop_assert_eq!(&copy, &state.added.into_iter().collect());
                }
            }
        }
    }
}
