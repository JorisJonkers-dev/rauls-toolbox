// SPDX-License-Identifier: GPL-3.0-only

//! Every store of a world, by name, and the forms that the stores say something about.

use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;

use crate::event::Origin;
use crate::form::made::{Numbers, RunTimeForms, WrittenForm};
use crate::form::overrides::Changed;
use crate::form::{ChangeableForm, Creator, Form, FormTable, Forms, Overrides};
use crate::hash::{HashState, Precision, StateHash};
use crate::ids::{StoreId, Tick};
use crate::store::{Changes, Store, StoreKey, Written};

/// What one tick wrote into one store, whose type is not known here: the [`Written`] of its values.
type AnyWritten = Box<dyn Any + Send + Sync>;

/// What every store can do without its type being known.
trait AnyStore: Any + Send + Sync {
    fn copied(&self) -> Box<dyn AnyStore>;
    fn written_in(&self, tick: Tick) -> Option<AnyWritten>;
    fn write_again(&mut self, tick: Tick, written: &AnyWritten);
    fn digest(&self, precision: Precision) -> Sha256;
    fn forget_through(&mut self, tick: Tick);
    fn changed_since(&self, tick: Tick) -> Changes;
    fn has_started(&mut self);
}

impl<T: Clone + HashState + Send + Sync + 'static> AnyStore for Store<T> {
    fn copied(&self) -> Box<dyn AnyStore> {
        Box::new(self.clone())
    }

    fn written_in(&self, tick: Tick) -> Option<AnyWritten> {
        let written = Store::written_in(self, tick);
        (!written.is_empty()).then(|| Box::new(written) as AnyWritten)
    }

    fn write_again(&mut self, tick: Tick, written: &AnyWritten) {
        let written: Option<&Vec<Written<T>>> = written.downcast_ref();
        Store::write_again(
            self,
            tick,
            written.expect("two copies have the same stores"),
        );
    }

    fn digest(&self, precision: Precision) -> Sha256 {
        Store::digest(self, precision)
    }

    fn forget_through(&mut self, tick: Tick) {
        Store::forget_through(self, tick);
    }

    fn changed_since(&self, tick: Tick) -> Changes {
        Store::changed_since(self, tick)
    }

    fn has_started(&mut self) {
        Store::has_started(self);
    }
}

/// What one tick wrote into the stores, for a copy of them.
pub(crate) struct StoresWritten {
    by_name: Vec<(StoreId, AnyWritten)>,
    made: Vec<WrittenForm>,
    overrides: Vec<Written<Arc<dyn Changed>>>,
}

/// A second store with a name that is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreTwice(pub StoreId);

impl fmt::Display for StoreTwice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "two stores are called `{}`", self.0)
    }
}

impl std::error::Error for StoreTwice {}

/// All state of a simulation: every [`Store`] under its name, beside the forms that it is about.
///
/// It exists so that the core can hash, save and watch all state without knowing a domain. A domain crate adds its
/// stores when the game starts and asks for them with the same [`StoreKey`].
#[derive(Default)]
pub struct Stores {
    /// Shared, because nothing changes it: a load fills new stores for the same forms.
    table: Arc<FormTable>,
    /// The forms that were made in play.
    made: RunTimeForms,
    /// What play changed of the forms in the table.
    overrides: Overrides,
    by_name: BTreeMap<StoreId, Box<dyn AnyStore>>,
}

impl Clone for Stores {
    /// A copy that says the same as this one, also of what changed in the ticks before. The forms of the plugins are shared.
    fn clone(&self) -> Self {
        let by_name = self.by_name.iter();
        Self {
            table: Arc::clone(&self.table),
            made: self.made.clone(),
            overrides: self.overrides.clone(),
            by_name: by_name.map(|(id, store)| (*id, store.copied())).collect(),
        }
    }
}

impl fmt::Debug for Stores {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.by_name.keys()).finish()
    }
}

impl Stores {
    /// No store yet, and no form.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// No store yet, for the forms of `table`.
    #[must_use]
    pub fn with_forms(table: Arc<FormTable>) -> Self {
        Self::with_changed_forms(table, Overrides::default())
    }

    /// The same, for forms that a game before this one has changed.
    pub(crate) fn with_changed_forms(table: Arc<FormTable>, overrides: Overrides) -> Self {
        Self {
            table,
            overrides,
            ..Self::default()
        }
    }

    /// The forms of the plugins, as the plugins have them. A game and one that was loaded in it share them, so whoever made
    /// something of them alone can keep it as long as it is the same table.
    #[must_use]
    pub const fn table(&self) -> &Arc<FormTable> {
        &self.table
    }

    /// What play changed of the forms of plugins.
    #[must_use]
    pub const fn overrides(&self) -> &Overrides {
        &self.overrides
    }

    /// Every form there is.
    #[must_use]
    pub fn forms(&self) -> Forms<'_> {
        Forms::of(&self.table, &self.made, &self.overrides)
    }

    /// Adds a form of a save again, under the id that it had. A domain does that before it fills its stores.
    ///
    /// # Panics
    ///
    /// Panics when the id is not one of a form that was made in play.
    pub fn put_back<F: Form + HashState>(&mut self, id: FormId, form: F) {
        self.made.put_back(id, form);
    }

    /// Makes a form, or gives nothing when there is no id left for it.
    pub(crate) fn make<F: Form + HashState>(&mut self, form: F, by: Creator) -> Option<FormId> {
        self.made.make(form, by)
    }

    /// Changes a form: one that was made in play itself, and one of a plugin in the [`Overrides`]. Returns whether there
    /// is a form of this kind with this id.
    ///
    /// # Panics
    ///
    /// Panics when the kind was not added as one that can change, because no save could hold a changed form of a plugin.
    pub(crate) fn change<F: ChangeableForm>(
        &mut self,
        id: FormId,
        form: F,
        tick: Tick,
        by: &Origin,
    ) -> bool {
        assert!(
            self.table.can_change::<F>(),
            "a form of the kind {} is changed, and `FormKinds` has it as one that never changes",
            F::KIND
        );
        if id.is_run_time() {
            self.made.replace(id, form)
        } else {
            self.overrides.change(&self.table, id, form, (tick, by))
        }
    }

    /// The numbers that the forms made in play have used up.
    pub(crate) const fn numbers(&self) -> &Numbers {
        &self.made.numbers
    }

    /// Goes on with the numbers of a save.
    pub(crate) fn go_on_with(&mut self, numbers: Numbers) {
        self.made.go_on_with(numbers);
    }

    /// Adds an empty store.
    ///
    /// # Errors
    ///
    /// Returns [`StoreTwice`] when a store has this name already. Nothing is added then.
    pub fn add<T: Clone + HashState + Send + Sync + 'static>(
        &mut self,
        key: StoreKey<T>,
    ) -> Result<(), StoreTwice> {
        if self.by_name.contains_key(&key.id()) {
            return Err(StoreTwice(key.id()));
        }
        self.by_name.insert(key.id(), Box::new(Store::<T>::new()));
        Ok(())
    }

    /// All stores have the values of the plugins now. What is written from here on is [`Store::touched`].
    pub(crate) fn have_started(&mut self) {
        for store in self.by_name.values_mut() {
            store.has_started();
        }
    }

    /// Whether a store has this name.
    #[must_use]
    pub fn has(&self, id: StoreId) -> bool {
        self.by_name.contains_key(&id)
    }

    /// The names of the stores, in their order.
    pub fn ids(&self) -> impl ExactSizeIterator<Item = StoreId> {
        self.by_name.keys().copied()
    }

    /// The store of this key.
    ///
    /// # Panics
    ///
    /// Panics when no store was added under this key, or one with another type of value. Both are faults in the code
    /// that puts the world together.
    #[must_use]
    pub fn get<T: 'static>(&self, key: StoreKey<T>) -> &Store<T> {
        let store: &dyn Any = &**self
            .by_name
            .get(&key.id())
            .unwrap_or_else(|| missing(key.id()));
        store.downcast_ref().unwrap_or_else(|| other_type(key))
    }

    /// The store of this key, to write to it.
    ///
    /// # Panics
    ///
    /// Panics like [`Stores::get`].
    pub fn get_mut<T: 'static>(&mut self, key: StoreKey<T>) -> &mut Store<T> {
        let store: &mut dyn Any = &mut **self
            .by_name
            .get_mut(&key.id())
            .unwrap_or_else(|| missing(key.id()));
        store.downcast_mut().unwrap_or_else(|| other_type(key))
    }

    /// One digest of all state: the name and the digest of every store, in the order of the names, and the forms that
    /// were made in play with the numbers that are left for more. The forms that play changed count when there are some.
    #[must_use]
    pub fn digest(&self, precision: Precision) -> Sha256 {
        let mut hash = StateHash::new(precision);
        hash.len(self.by_name.len());
        for (id, store) in &self.by_name {
            hash.put(id.0);
            hash.put(store.digest(precision).as_bytes().as_slice());
        }
        hash.put(&self.made);
        // Without a change the digest is the one from before there were changes. With one there is more to hash, so the
        // two can never be the same.
        if !self.overrides.is_empty() {
            hash.put(&self.overrides);
        }
        hash.finish()
    }

    /// The digest of one store, when there is one with this name.
    #[must_use]
    pub fn digest_of(&self, id: StoreId, precision: Precision) -> Option<Sha256> {
        Some(self.by_name.get(&id)?.digest(precision))
    }

    /// What changed in the store with this name after the end of `tick`. Nothing without a tick, but the store has to be
    /// there all the same.
    ///
    /// # Panics
    ///
    /// Panics when no store has this name, like [`Stores::get`].
    pub(crate) fn changed_since(&self, id: StoreId, tick: Option<Tick>) -> Option<Changes> {
        let store = self.by_name.get(&id).unwrap_or_else(|| missing(id));
        tick.map(|tick| store.changed_since(tick))
    }

    /// One digest of what is in no store: the forms that were made in play with the numbers that are left for more, and
    /// the forms that play changed.
    pub(crate) fn digest_of_forms(&self, precision: Precision) -> Sha256 {
        let mut hash = StateHash::new(precision);
        hash.put(&self.made);
        hash.put(&self.overrides);
        hash.finish()
    }

    /// Begins a tick: what [`Stores::written_in`] says is of this one from now on.
    pub(crate) fn begin(&mut self) {
        self.made.begin();
    }

    /// Ends a tick.
    pub(crate) const fn end(&mut self) {
        self.made.end();
    }

    /// What the last tick wrote, which is this one.
    pub(crate) fn written_in(&self, tick: Tick) -> StoresWritten {
        let by_name = self.by_name.iter();
        let by_name = by_name.filter_map(|(id, store)| Some((*id, store.written_in(tick)?)));
        StoresWritten {
            by_name: by_name.collect(),
            made: self.made.written(),
            overrides: self.overrides.written_in(tick),
        }
    }

    /// Writes the same as the stores of which these are a copy wrote in this tick.
    pub(crate) fn write_again(&mut self, tick: Tick, written: &StoresWritten) {
        for (id, written) in &written.by_name {
            let store = self.by_name.get_mut(id);
            let store = store.unwrap_or_else(|| missing(*id));
            store.write_again(tick, written);
        }
        self.made.write_again(&written.made);
        self.overrides.write_again(tick, &written.overrides);
    }

    /// Forgets in every store which forms changed up to the end of `tick`.
    pub fn forget_through(&mut self, tick: Tick) {
        for store in self.by_name.values_mut() {
            store.forget_through(tick);
        }
        self.overrides.forget_through(tick);
    }
}

fn missing<S>(id: StoreId) -> S {
    panic!("no store was added under `{id}`")
}

fn other_type<T, S>(key: StoreKey<T>) -> S {
    panic!(
        "the store `{}` does not hold `{}`",
        key.id(),
        std::any::type_name::<T>()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::CommandSource;
    use crate::event::Origin;
    use crate::form::testing::{Chest, Lid};
    use crate::ids::SystemId;
    use nvdata_resolve::LocalId;

    const WEIGHT: StoreKey<u32> = StoreKey::new("test.weight");
    const NAME: StoreKey<String> = StoreKey::new("test.name");
    const LOADER: Origin = Origin::System(SystemId("loader"));

    fn form(local: u32) -> FormId {
        FormId::from_parts(1, local).unwrap()
    }

    fn filled(first: bool) -> Stores {
        let mut stores = Stores::new();
        if first {
            stores.add(WEIGHT).unwrap();
            stores.add(NAME).unwrap();
        } else {
            stores.add(NAME).unwrap();
            stores.add(WEIGHT).unwrap();
        }
        stores
            .get_mut(WEIGHT)
            .at(Tick(0), &LOADER)
            .insert(form(1), 7);
        stores
            .get_mut(NAME)
            .at(Tick(0), &LOADER)
            .insert(form(1), "crate".to_owned());
        stores
    }

    #[test]
    fn a_key_gives_the_store_with_its_type() {
        let stores = filled(true);
        assert_eq!(stores.get(WEIGHT).get(form(1)), Some(&7));
        assert_eq!(
            stores.get(NAME).get(form(1)).map(String::as_str),
            Some("crate")
        );
        assert_eq!(stores.ids().collect::<Vec<_>>(), [NAME.id(), WEIGHT.id()]);
        assert!(stores.has(WEIGHT.id()) && !stores.has(StoreId("test.other")));
        assert_eq!(
            format!("{stores:?}"),
            r#"{StoreId("test.name"), StoreId("test.weight")}"#
        );
    }

    #[test]
    fn a_name_is_given_once() {
        let mut stores = filled(true);
        let again: StoreKey<u64> = StoreKey::new("test.weight");
        let refused = stores.add(again).unwrap_err();
        assert_eq!(refused, StoreTwice(WEIGHT.id()));
        assert_eq!(refused.to_string(), "two stores are called `test.weight`");
        // The first one is still there, with what it held.
        assert_eq!(stores.get(WEIGHT).len(), 1);
    }

    #[test]
    #[should_panic(expected = "no store was added under `test.other`")]
    fn asking_for_a_store_that_was_never_added_is_a_fault() {
        let other: StoreKey<u32> = StoreKey::new("test.other");
        let _ = filled(true).get(other);
    }

    #[test]
    #[should_panic(expected = "the store `test.weight` does not hold `u64`")]
    fn asking_for_a_store_with_another_type_is_a_fault() {
        let wrong: StoreKey<u64> = StoreKey::new("test.weight");
        let _ = filled(true).get_mut(wrong);
    }

    #[test]
    fn the_order_in_which_stores_were_added_does_not_change_the_hash() {
        let (one, other) = (filled(true), filled(false));
        for precision in [Precision::Exact, Precision::Rounded] {
            assert_eq!(one.digest(precision), other.digest(precision));
        }
        assert_eq!(
            one.digest_of(WEIGHT.id(), Precision::Exact),
            Some(one.get(WEIGHT).digest(Precision::Exact))
        );
        assert_eq!(one.digest_of(StoreId("test.other"), Precision::Exact), None);
    }

    #[test]
    fn a_change_in_any_store_changes_the_hash_of_all() {
        let mut stores = filled(true);
        let before = stores.digest(Precision::Exact);
        let name = stores.digest_of(NAME.id(), Precision::Exact);
        *stores
            .get_mut(WEIGHT)
            .at(Tick(1), &LOADER)
            .get_mut(form(1))
            .unwrap() += 1;
        assert_ne!(stores.digest(Precision::Exact), before);
        assert_eq!(stores.digest_of(NAME.id(), Precision::Exact), name);
        // The same values under another name are another state.
        let mut renamed = Stores::new();
        let weight: StoreKey<u32> = StoreKey::new("test.mass");
        renamed.add(weight).unwrap();
        let mut plain = Stores::new();
        plain.add(WEIGHT).unwrap();
        assert_ne!(
            renamed.digest(Precision::Exact),
            plain.digest(Precision::Exact)
        );
    }

    #[test]
    fn the_hash_covers_the_forms_made_in_play_and_what_is_left_for_more() {
        let digest = |make: &dyn Fn(&mut Stores)| {
            let mut stores = Stores::new();
            make(&mut stores);
            stores.digest(Precision::Exact)
        };
        let chest = |count| Chest { count, lid: None };
        let make = |stores: &mut Stores, count, by| {
            stores.make(chest(count), by).unwrap();
        };
        let lab = || Creator::Source(CommandSource::Lab);
        let first = FormId::run_time(LocalId::new(0).unwrap());
        let numbers = |runs: &[(u32, u32)]| Numbers {
            runs: runs.iter().copied().collect(),
            creators: BTreeMap::new(),
        };
        let digests = [
            digest(&|_| ()),
            digest(&|stores| make(stores, 1, lab())),
            digest(&|stores| make(stores, 2, lab())),
            digest(&|stores| make(stores, 1, Creator::Game)),
            digest(&|stores| stores.put_back(first, chest(1))),
            digest(&|stores| stores.put_back(first, Lid(String::new()))),
            digest(&|stores| stores.go_on_with(numbers(&[(0, 0)]))),
            digest(&|stores| stores.go_on_with(numbers(&[(1, 1)]))),
        ];
        for (at, one) in digests.iter().enumerate() {
            assert!(!digests[..at].contains(one), "the state {at}");
        }
    }

    #[test]
    #[should_panic(expected = "0000000A was not made in play")]
    fn the_form_of_a_plugin_cannot_be_put_back() {
        let id = FormId::from_parts(0, 10).unwrap();
        Stores::new().put_back(id, Lid(String::new()));
    }

    #[test]
    fn every_store_forgets_together() {
        let mut stores = filled(true);
        stores.forget_through(Tick(3));
        assert!(stores.get(WEIGHT).changed_since(Tick(2)).full);
        assert!(stores.get(NAME).changed_since(Tick(2)).full);
        assert!(!stores.get(NAME).changed_since(Tick(3)).full);
    }
}
