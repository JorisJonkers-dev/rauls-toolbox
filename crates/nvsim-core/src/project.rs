// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get: owned rows, and after the first time only what changed.

use std::fmt;
use std::marker::PhantomData;

use nvdata_resolve::FormId;

use crate::event::EventSeq;
use crate::form::Forms;
use crate::ids::Tick;
use crate::store::{Seen, StoreKey};
use crate::world::SimWorld;

/// A kind of row that a reader can subscribe to: which store it is made from, and how.
///
/// It exists so that a reader never holds a reference into the simulation. A row is a plain copy of what the reader
/// needs, made only when somebody asked for this kind.
pub trait Projection: 'static {
    /// The values of the store.
    type Value: 'static;
    /// What the reader gets for one form.
    type Row;
    /// The store that the rows are made from. Its marks say which rows are made again.
    const STORE: StoreKey<Self::Value>;

    /// The row of one form. `forms` gives what the plugins say about it, such as its base object. A row is made again
    /// when the value changes, and for no other reason, so it holds nothing of another store.
    fn row(id: FormId, value: &Self::Value, forms: Forms<'_>) -> Self::Row;
}

/// The place of one reader: up to which tick of which world it was told. The reader keeps it and hands it in with
/// every [`SimWorld::project`], so the world keeps no list of readers. Handed to another world, such as the one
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

impl<C, E> SimWorld<C, E> {
    /// Starts a reader of one kind of row. The first delivery comes at once and holds everything.
    ///
    /// # Panics
    ///
    /// Panics like [`Stores::get`](crate::Stores::get) when the world has no store for this kind.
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
    /// Panics like [`SimWorld::subscribe`].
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
        let store = self.stores().get(P::STORE);
        let forms = self.stores().forms();
        delta.full = store.visit_since(since, |id, seen| match seen {
            Seen::Added(value) => delta.added.push((id, P::row(id, value, forms))),
            Seen::Changed(value) => delta.changed.push((id, P::row(id, value, forms))),
            Seen::Removed => delta.removed.push(id),
        });
        delta
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{CommandSource, Inbox};
    use crate::testing::{COUNTS, Happened, Order, form, from, world};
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
}
