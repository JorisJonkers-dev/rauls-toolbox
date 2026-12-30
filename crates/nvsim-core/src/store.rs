// SPDX-License-Identifier: GPL-3.0-only

//! The one home of state: values by form, with a mark on everything that changed.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::marker::PhantomData;
use std::ops::{Bound, Deref};

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;

use crate::event::Origin;
use crate::hash::{HashState, Precision, StateHash};
use crate::ids::{StoreId, Tick};

/// The name of a store together with the type of its values, so that asking for a store gives the right type without
/// a cast at the caller. A domain crate keeps one as a constant beside the type.
pub struct StoreKey<T> {
    id: StoreId,
    values: PhantomData<fn() -> T>,
}

impl<T> StoreKey<T> {
    /// The key of the store with this name.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self {
            id: StoreId(name),
            values: PhantomData,
        }
    }

    /// The name alone.
    #[must_use]
    pub const fn id(self) -> StoreId {
        self.id
    }
}

impl<T> Clone for StoreKey<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for StoreKey<T> {}

/// When a value last changed, and who changed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// The tick of the change.
    pub tick: Tick,
    /// Who made it.
    pub origin: Origin,
}

#[derive(Debug, Clone)]
struct Row<T> {
    value: T,
    mark: Mark,
}

/// The first thing that happened to a form in one tick.
#[derive(Debug, Clone, Copy)]
struct Entry {
    tick: Tick,
    id: FormId,
    /// Whether the form had a value before this tick.
    was_there: bool,
}

/// What a reader has to learn that last looked at a [`Store`] at the end of some tick. The ids are in rising order,
/// and no id is in two lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    /// The store no longer knows what changed since that tick. `added` holds every form, and the reader drops what
    /// it had.
    pub full: bool,
    /// Forms that have a value now and had none then.
    pub added: Vec<FormId>,
    /// Forms that had a value then and were written since.
    pub changed: Vec<FormId>,
    /// Forms that had a value then and have none now.
    pub removed: Vec<FormId>,
}

/// The state of one domain, such as the place of every reference: one value per form.
///
/// It exists so that state has one home that knows what changed. Projections, hashes and saves read that one mark,
/// and nobody keeps a second list. Reading is open. Writing goes through a [`StoreMut`], which carries the tick and
/// the [`Origin`] of the change.
#[derive(Debug, Clone)]
pub struct Store<T> {
    rows: BTreeMap<FormId, Row<T>>,
    /// One entry for every form and tick in which the form changed, the oldest first.
    journal: VecDeque<Entry>,
    /// Forms that lost their value in a tick that is still remembered, with the tick.
    gone: BTreeMap<FormId, Tick>,
    /// Changes up to this tick are forgotten.
    forgotten: Option<Tick>,
    /// The tick of the last write.
    latest: Tick,
    /// Forms whose value was written or taken away since the game started.
    touched: BTreeSet<FormId>,
}

impl<T> Default for Store<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Store<T> {
    /// An empty store.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            rows: BTreeMap::new(),
            journal: VecDeque::new(),
            gone: BTreeMap::new(),
            forgotten: None,
            latest: Tick(0),
            touched: BTreeSet::new(),
        }
    }

    /// The value of a form.
    #[must_use]
    pub fn get(&self, id: FormId) -> Option<&T> {
        self.rows.get(&id).map(|row| &row.value)
    }

    /// When the value of a form last changed, and who changed it.
    #[must_use]
    pub fn mark(&self, id: FormId) -> Option<&Mark> {
        self.rows.get(&id).map(|row| &row.mark)
    }

    /// Every form with its value, in the order of the ids.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (FormId, &T)> {
        self.rows.iter().map(|(id, row)| (*id, &row.value))
    }

    /// How many forms have a value.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether no form has a value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The forms whose value was written or taken away since the plugins gave the store its values, in the order of the ids. A
    /// load writes too. All others are as the plugins have them, so a save needs to look only at these: in a large game they
    /// are a few among a million.
    pub fn touched(&self) -> impl ExactSizeIterator<Item = FormId> {
        self.touched.iter().copied()
    }

    /// The store has the values of the plugins now.
    pub(crate) fn has_started(&mut self) {
        self.touched.clear();
    }

    /// The way to write: every change made through the result is marked with `tick` and `origin`.
    ///
    /// # Panics
    ///
    /// Panics when `tick` is older than a change that was already made, because marks only go forward.
    pub fn at<'a>(&'a mut self, tick: Tick, origin: &'a Origin) -> StoreMut<'a, T> {
        assert!(
            tick >= self.latest,
            "a change in tick {tick} comes after one in tick {}",
            self.latest
        );
        StoreMut {
            store: self,
            tick,
            origin,
            wrote: None,
        }
    }

    /// What changed after the end of `tick`.
    #[must_use]
    pub fn changed_since(&self, tick: Tick) -> Changes {
        let mut changes = Changes::default();
        changes.full = self.visit_since(tick, |id, seen| match seen {
            Seen::Added(_) => changes.added.push(id),
            Seen::Changed(_) => changes.changed.push(id),
            Seen::Removed => changes.removed.push(id),
        });
        changes
    }

    /// Whether a reader that last looked at the end of this tick can be told what changed since, and nothing else.
    pub(crate) fn remembers(&self, since: Tick) -> bool {
        self.forgotten.is_none_or(|lost| since >= lost)
    }

    /// Every form behind this one with its value, or every form there is, in the order of the ids.
    pub(crate) fn behind(&self, last: Option<FormId>) -> impl Iterator<Item = (FormId, &T)> {
        let from = last.map_or(Bound::Unbounded, Bound::Excluded);
        let rows = self.rows.range((from, Bound::Unbounded));
        rows.map(|(id, row)| (*id, &row.value))
    }

    /// Calls `visit` for everything a reader has to learn that last looked at the end of `since`, in the
    /// order of the ids. Returns whether the reader has to drop what it had; everything was then visited as added.
    pub(crate) fn visit_since<'a>(
        &'a self,
        since: Tick,
        mut visit: impl FnMut(FormId, Seen<'a, T>),
    ) -> bool {
        if !self.remembers(since) {
            for (id, row) in &self.rows {
                visit(*id, Seen::Added(&row.value));
            }
            return true;
        }
        let from = self.journal.partition_point(|entry| entry.tick <= since);
        let mut firsts: Vec<(FormId, bool)> = self
            .journal
            .range(from..)
            .map(|entry| (entry.id, entry.was_there))
            .collect();
        // The sort keeps the order of time for one form, so the first entry of each form stays.
        firsts.sort_by_key(|(id, _)| *id);
        firsts.dedup_by_key(|(id, _)| *id);
        for (id, was_there) in firsts {
            match (was_there, self.rows.get(&id)) {
                (false, Some(row)) => visit(id, Seen::Added(&row.value)),
                (true, Some(row)) => visit(id, Seen::Changed(&row.value)),
                (true, None) => visit(id, Seen::Removed),
                // It came and went in between, and the reader never saw it.
                (false, None) => {}
            }
        }
        false
    }

    /// Forgets which forms changed up to the end of `tick`. A reader that looked before that gets everything.
    pub fn forget_through(&mut self, tick: Tick) {
        if self.forgotten.is_some_and(|lost| lost >= tick) {
            return;
        }
        self.forgotten = Some(tick);
        let old = self.journal.partition_point(|entry| entry.tick <= tick);
        self.journal.drain(..old);
        self.gone.retain(|_, removed| *removed > tick);
    }
}

/// What one tick made of one value, for a copy of the store.
#[derive(Debug, Clone)]
pub(crate) struct Written<T> {
    id: FormId,
    /// Whether the form had a value before the tick.
    was_there: bool,
    /// The value after the tick with its mark. Nothing when it was removed.
    row: Option<Row<T>>,
}

impl<T: Clone> Store<T> {
    /// What this tick made of every value that it wrote.
    pub(crate) fn written_in(&self, tick: Tick) -> Vec<Written<T>> {
        let from = self.journal.partition_point(|entry| entry.tick < tick);
        let entries = self.journal.range(from..);
        let of_the_tick = entries.take_while(|entry| entry.tick == tick);
        let written = of_the_tick.map(|entry| Written {
            id: entry.id,
            was_there: entry.was_there,
            row: self.rows.get(&entry.id).cloned(),
        });
        written.collect()
    }

    /// Writes the same as the store of which this is a copy wrote in this tick. The two are equal then, also in what they
    /// say of the ticks before.
    pub(crate) fn write_again(&mut self, tick: Tick, written: &[Written<T>]) {
        // A copy that was made between two ticks can have a part of the next one, because of a repair.
        let from = self.journal.partition_point(|entry| entry.tick < tick);
        let known: BTreeSet<FormId> = self.journal.range(from..).map(|entry| entry.id).collect();
        for Written { id, was_there, row } in written {
            let (id, was_there) = (*id, *was_there);
            if !known.contains(&id) {
                self.journal.push_back(Entry {
                    tick,
                    id,
                    was_there,
                });
            }
            if let Some(row) = row {
                self.gone.remove(&id);
                self.rows.insert(id, row.clone());
            } else {
                self.gone.insert(id, tick);
                self.rows.remove(&id);
            }
            self.touched.insert(id);
            self.latest = tick;
        }
    }
}

impl<T: HashState> Store<T> {
    /// The digest of every value, in the order of the ids. It does not depend on the order in which the values were
    /// put in, nor on when they changed.
    #[must_use]
    pub fn digest(&self, precision: Precision) -> Sha256 {
        let mut hash = StateHash::new(precision);
        hash.len(self.rows.len());
        for (id, row) in &self.rows {
            hash.put(id);
            hash.put(&row.value);
        }
        hash.finish()
    }
}

/// One thing a reader learns from [`Store::visit_since`].
pub(crate) enum Seen<'a, T> {
    /// A form that the reader does not have.
    Added(&'a T),
    /// A form that the reader has, with its new value.
    Changed(&'a T),
    /// A form that the reader has and that is gone.
    Removed,
}

/// A [`Store`] that can be written, for one tick and one [`Origin`].
///
/// It exists so that no change is made without saying who makes it: the origin is fixed when this is handed out, and
/// the code that writes cannot give another. It reads like the store itself.
#[derive(Debug)]
pub struct StoreMut<'a, T> {
    store: &'a mut Store<T>,
    tick: Tick,
    origin: &'a Origin,
    /// Set when something was written, for whoever handed this out.
    wrote: Option<&'a mut bool>,
}

impl<'a, T> StoreMut<'a, T> {
    /// The same, and `wrote` is set at the first change.
    pub(crate) fn telling(mut self, wrote: &'a mut bool) -> Self {
        self.wrote = Some(wrote);
        self
    }

    fn tell(&mut self) {
        if let Some(wrote) = self.wrote.as_deref_mut() {
            *wrote = true;
        }
    }

    fn mark(&self) -> Mark {
        Mark {
            tick: self.tick,
            origin: self.origin.clone(),
        }
    }

    /// Notes that the form changes in this tick: once per form and tick, with whether it had a value before the
    /// tick. `before` is the tick of its last change when it has a value now.
    fn note(&mut self, id: FormId, before: Option<Tick>) {
        self.tell();
        let store = &mut *self.store;
        store.latest = self.tick;
        store.touched.insert(id);
        let noted = before == Some(self.tick) || store.gone.get(&id) == Some(&self.tick);
        if !noted {
            store.journal.push_back(Entry {
                tick: self.tick,
                id,
                was_there: before.is_some(),
            });
        }
    }

    /// The value of a form, to change it. Asking counts as a change.
    pub fn get_mut(&mut self, id: FormId) -> Option<&mut T> {
        let mark = self.mark();
        let store = &mut *self.store;
        let row = store.rows.get_mut(&id)?;
        if let Some(wrote) = self.wrote.as_deref_mut() {
            *wrote = true;
        }
        // A form that has a value is not among those that are gone, so its own mark says whether it was noted.
        if row.mark.tick != self.tick {
            store.journal.push_back(Entry {
                tick: self.tick,
                id,
                was_there: true,
            });
        }
        store.latest = self.tick;
        store.touched.insert(id);
        row.mark = mark;
        Some(&mut row.value)
    }

    /// Gives a form a value and returns the one it had.
    pub fn insert(&mut self, id: FormId, value: T) -> Option<T> {
        let before = self.store.rows.get(&id).map(|row| row.mark.tick);
        self.note(id, before);
        self.store.gone.remove(&id);
        let mark = self.mark();
        self.store
            .rows
            .insert(id, Row { value, mark })
            .map(|row| row.value)
    }

    /// Takes the value of a form away and returns it.
    pub fn remove(&mut self, id: FormId) -> Option<T> {
        let row = self.store.rows.remove(&id)?;
        self.note(id, Some(row.mark.tick));
        self.store.gone.insert(id, self.tick);
        Some(row.value)
    }
}

impl<T> Deref for StoreMut<'_, T> {
    type Target = Store<T>;

    fn deref(&self) -> &Store<T> {
        self.store
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::CommandSource;
    use crate::ids::SystemId;
    use proptest::prelude::*;

    const LOADER: Origin = Origin::System(SystemId("loader"));
    const RULE: Origin = Origin::System(SystemId("rule"));

    fn form(local: u32) -> FormId {
        FormId::from_parts(1, local).unwrap()
    }

    fn forms(locals: &[u32]) -> Vec<FormId> {
        locals.iter().copied().map(form).collect()
    }

    /// A store with the forms 1 to 5, put in before the first tick.
    fn five() -> Store<u32> {
        let mut store = Store::new();
        let mut write = store.at(Tick(0), &LOADER);
        for local in 1..=5 {
            write.insert(form(local), local * 10);
        }
        store
    }

    #[test]
    fn a_store_knows_what_is_not_as_the_plugins_have_it() {
        let mut store = five();
        store.has_started();
        let touched = |store: &Store<u32>| store.touched().collect::<Vec<_>>();
        assert_eq!(touched(&store), []);
        // A load writes in the same tick as the start.
        store.at(Tick(0), &LOADER).insert(form(1), 11);
        store.at(Tick(0), &LOADER).remove(form(2));
        let mut write = store.at(Tick(5), &RULE);
        *write.get_mut(form(4)).unwrap() += 1;
        assert_eq!(write.get_mut(form(9)), None);
        assert_eq!(write.remove(form(2)), None);
        write.insert(form(8), 80);
        write.remove(form(8));
        store.forget_through(Tick(5));
        assert_eq!(touched(&store), forms(&[1, 2, 4, 8]));
    }

    #[test]
    fn a_store_names_what_changed_since_a_tick() {
        let mut store = five();
        assert_eq!(store.changed_since(Tick(0)), Changes::default());

        let mut write = store.at(Tick(1), &RULE);
        *write.get_mut(form(2)).unwrap() += 1;
        write.insert(form(9), 90);
        write.remove(form(4));
        let mut write = store.at(Tick(2), &RULE);
        *write.get_mut(form(5)).unwrap() += 1;
        *write.get_mut(form(2)).unwrap() += 1;
        assert_eq!(write.get_mut(form(4)), None);
        assert_eq!(write.remove(form(4)), None);

        assert_eq!(
            store.changed_since(Tick(0)),
            Changes {
                full: false,
                added: forms(&[9]),
                changed: forms(&[2, 5]),
                removed: forms(&[4]),
            }
        );
        assert_eq!(
            store.changed_since(Tick(1)),
            Changes {
                changed: forms(&[2, 5]),
                ..Changes::default()
            }
        );
        assert_eq!(store.changed_since(Tick(2)), Changes::default());
        assert_eq!(store.changed_since(Tick(7)), Changes::default());
        assert_eq!(store.get(form(2)), Some(&22));
        assert_eq!(store.len(), 5);
    }

    #[test]
    fn every_change_carries_its_tick_and_its_origin() {
        let mut store = five();
        let player = Origin::Command {
            source: CommandSource::Input,
            seq: 3,
        };
        *store.at(Tick(4), &player).get_mut(form(1)).unwrap() = 0;
        store.at(Tick(5), &RULE).insert(form(2), 0);
        let mark = |tick, origin: &Origin| Mark {
            tick: Tick(tick),
            origin: origin.clone(),
        };
        assert_eq!(store.mark(form(1)), Some(&mark(4, &player)));
        assert_eq!(store.mark(form(2)), Some(&mark(5, &RULE)));
        assert_eq!(store.mark(form(3)), Some(&mark(0, &LOADER)));
        assert_eq!(store.mark(form(8)), None);
    }

    #[test]
    fn what_came_and_went_between_two_looks_is_not_named() {
        let mut store = five();
        store.at(Tick(1), &RULE).insert(form(7), 1);
        store.at(Tick(2), &RULE).remove(form(7));
        // In one tick: gone and back is a change, and new and gone is nothing.
        let mut write = store.at(Tick(3), &RULE);
        write.remove(form(1));
        write.insert(form(1), 11);
        write.insert(form(8), 1);
        write.remove(form(8));
        assert_eq!(
            store.changed_since(Tick(0)),
            Changes {
                changed: forms(&[1]),
                ..Changes::default()
            }
        );
        // Whoever looked while it was there learns that it is gone.
        assert_eq!(store.changed_since(Tick(1)).removed, forms(&[7]));
        // Gone in one tick and back in a later one: the reader had it, so it changed.
        store.at(Tick(4), &RULE).remove(form(2));
        store.at(Tick(5), &RULE).insert(form(2), 0);
        assert_eq!(store.changed_since(Tick(3)).changed, forms(&[2]));
        assert_eq!(store.changed_since(Tick(4)).added, forms(&[2]));
    }

    #[test]
    fn what_a_tick_wrote_is_named_once_and_nothing_else_is() {
        let mut store = five();
        store.at(Tick(1), &RULE).insert(form(1), 1);
        let before = store.clone();
        let mut write = store.at(Tick(2), &RULE);
        *write.get_mut(form(2)).unwrap() += 1;
        *write.get_mut(form(2)).unwrap() += 1;
        write.insert(form(7), 70);
        write.remove(form(7));
        write.remove(form(3));
        store.at(Tick(3), &RULE).insert(form(4), 4);
        let written = store.written_in(Tick(2));
        let said = written.iter().map(|it| {
            let value = it.row.as_ref().map(|row| row.value);
            (it.id, it.was_there, value)
        });
        let expected = [
            (form(2), true, Some(22)),
            (form(7), false, None),
            (form(3), true, None),
        ];
        assert_eq!(said.collect::<Vec<_>>(), expected);

        let mut copy = before;
        copy.write_again(Tick(2), &written);
        copy.write_again(Tick(3), &store.written_in(Tick(3)));
        assert_eq!(format!("{copy:?}"), format!("{store:?}"));
    }

    #[test]
    fn a_reader_that_looked_too_long_ago_gets_everything() {
        let mut store = five();
        store.at(Tick(1), &RULE).remove(form(1));
        store.at(Tick(2), &RULE).insert(form(6), 60);
        store.forget_through(Tick(1));
        assert_eq!(
            store.changed_since(Tick(0)),
            Changes {
                full: true,
                added: forms(&[2, 3, 4, 5, 6]),
                ..Changes::default()
            }
        );
        assert_eq!(store.changed_since(Tick(1)).added, forms(&[6]));
        // Forgetting never goes back.
        store.forget_through(Tick(0));
        assert!(store.changed_since(Tick(0)).full);
        // What was removed in a forgotten tick is no longer in the way of a new value.
        store.at(Tick(3), &RULE).insert(form(1), 1);
        assert_eq!(store.changed_since(Tick(2)).added, forms(&[1]));
    }

    #[test]
    #[should_panic(expected = "a change in tick 1 comes after one in tick 2")]
    fn marks_only_go_forward() {
        let mut store = five();
        store.at(Tick(2), &RULE).insert(form(1), 0);
        let _ = store.at(Tick(1), &RULE);
    }

    #[test]
    fn a_writer_tells_who_handed_it_out_that_it_wrote() {
        let mut store = five();
        let mut told = false;
        let mut write = store.at(Tick(1), &RULE).telling(&mut told);
        assert_eq!(write.get(form(1)), Some(&10));
        assert_eq!(write.get_mut(form(9)), None);
        assert_eq!(write.remove(form(9)), None);
        assert!(!told);
        for change in 0..3 {
            let mut told = false;
            let mut write = store.at(Tick(1), &RULE).telling(&mut told);
            match change {
                0 => drop(write.get_mut(form(1))),
                1 => drop(write.insert(form(9), 9)),
                _ => drop(write.remove(form(2))),
            }
            assert!(told, "change {change}");
        }
    }

    #[test]
    fn one_changed_bit_changes_the_hash() {
        let mut store = five();
        let before = store.digest(Precision::Exact);
        for bit in 0..32 {
            *store.at(Tick(1), &RULE).get_mut(form(3)).unwrap() ^= 1 << bit;
            assert_ne!(store.digest(Precision::Exact), before, "bit {bit}");
            *store.at(Tick(1), &RULE).get_mut(form(3)).unwrap() ^= 1 << bit;
            assert_eq!(store.digest(Precision::Exact), before);
        }
        // The id is part of it, and so is how many there are.
        let value = store.at(Tick(2), &RULE).remove(form(3)).unwrap();
        assert_ne!(store.digest(Precision::Exact), before);
        store.at(Tick(2), &RULE).insert(form(30), value);
        assert_ne!(store.digest(Precision::Exact), before);
    }

    /// A value with a field that states a rounding step.
    #[derive(Debug, Clone, Copy)]
    struct Height(f32);

    impl HashState for Height {
        fn hash_state(&self, hash: &mut StateHash) {
            hash.rounded(self.0, 1.0 / 64.0);
        }
    }

    #[test]
    fn a_rounded_hash_forgives_the_last_bit_and_an_exact_one_does_not() {
        let digests = |height: f32| {
            let mut store = Store::new();
            store.at(Tick(0), &LOADER).insert(form(1), Height(height));
            (
                store.digest(Precision::Rounded),
                store.digest(Precision::Exact),
            )
        };
        let (rounded, exact) = digests(128.0);
        let (near_rounded, near_exact) = digests(f32::from_bits(128.0_f32.to_bits() + 1));
        assert_eq!(rounded, near_rounded);
        assert_ne!(exact, near_exact);
        assert_ne!(rounded, digests(129.0).0);
    }

    proptest! {
        #[test]
        fn the_order_of_insertion_does_not_change_the_hash(
            values in prop::collection::btree_map(0_u32..500, any::<u32>(), 0..60),
            order in any::<prop::sample::Index>(),
            detour in prop::collection::vec((0_u32..500, any::<u32>()), 0..20),
        ) {
            let rows: Vec<(u32, u32)> = values.into_iter().collect();
            let mut straight = Store::new();
            for (local, value) in &rows {
                straight.at(Tick(0), &LOADER).insert(form(*local), *value);
            }
            // The same values from another end, in other ticks, by someone else, and past values that do not stay.
            let mut around = Store::new();
            let turn = if rows.is_empty() { 0 } else { order.index(rows.len()) };
            let mut tick = 0;
            for (local, value) in detour {
                tick += 1;
                around.at(Tick(tick), &RULE).insert(form(local), value);
            }
            let stray: Vec<FormId> = around.iter().map(|(id, _)| id).collect();
            for id in stray {
                tick += 1;
                around.at(Tick(tick), &RULE).remove(id);
            }
            for (local, value) in rows[turn..].iter().rev().chain(&rows[..turn]) {
                tick += 1;
                around.at(Tick(tick), &RULE).insert(form(*local), value.wrapping_add(1));
                *around.at(Tick(tick), &RULE).get_mut(form(*local)).unwrap() = *value;
            }
            prop_assert_eq!(straight.digest(Precision::Exact), around.digest(Precision::Exact));
            prop_assert_eq!(straight.digest(Precision::Rounded), around.digest(Precision::Rounded));
            let both: Vec<_> = straight.iter().zip(around.iter()).collect();
            prop_assert!(both.iter().all(|(one, other)| one == other));
        }

        /// A reader that looks now and then, and adds up what it is told, has what the store has.
        #[test]
        fn what_a_reader_is_told_adds_up_to_the_store(
            steps in prop::collection::vec(
                (0_u8..4, 0_u32..12, any::<u32>(), prop::bool::weighted(0.3), prop::bool::weighted(0.1)),
                0..120,
            ),
        ) {
            let mut store = Store::new();
            let mut copy = BTreeMap::new();
            let mut looked = Tick(0);
            for (tick, (kind, local, value, look, forget)) in (1_u64..).zip(steps) {
                let mut write = store.at(Tick(tick), &RULE);
                match kind {
                    0 => drop(write.insert(form(local), value)),
                    1 => drop(write.remove(form(local))),
                    2 => {
                        if let Some(old) = write.get_mut(form(local)) {
                            *old = value;
                        }
                    }
                    // Two changes of one form in one tick.
                    _ => {
                        write.remove(form(local));
                        write.insert(form(local + 1), value);
                        write.remove(form(local + 1));
                        write.insert(form(local), value);
                    }
                }
                if forget {
                    store.forget_through(Tick(tick.saturating_sub(3)));
                }
                if look {
                    let changes = store.changed_since(looked);
                    looked = Tick(tick);
                    if changes.full {
                        copy.clear();
                    }
                    for id in &changes.removed {
                        prop_assert!(copy.remove(id).is_some(), "{id:?} was not there to be removed");
                    }
                    for id in &changes.added {
                        let old = copy.insert(*id, *store.get(*id).unwrap());
                        prop_assert!(old.is_none(), "{id:?} was there before it was added");
                    }
                    for id in &changes.changed {
                        let old = copy.insert(*id, *store.get(*id).unwrap());
                        prop_assert!(old.is_some(), "{id:?} was not there to be changed");
                    }
                    let now: BTreeMap<FormId, u32> = store.iter().map(|(id, value)| (id, *value)).collect();
                    prop_assert_eq!(&copy, &now);
                }
            }
        }
    }
}
