// SPDX-License-Identifier: GPL-3.0-only

//! Every store of a world, by name, and the forms that the stores say something about.

use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvbase_digest::Sha256;

use crate::form::{FormTable, Forms};
use crate::hash::{HashState, Precision, StateHash};
use crate::ids::{StoreId, Tick};
use crate::store::{Store, StoreKey};

/// What every store can do without its type being known.
trait AnyStore: Any + Send + Sync {
    fn digest(&self, precision: Precision) -> Sha256;
    fn forget_through(&mut self, tick: Tick);
}

impl<T: HashState + Send + Sync + 'static> AnyStore for Store<T> {
    fn digest(&self, precision: Precision) -> Sha256 {
        Store::digest(self, precision)
    }

    fn forget_through(&mut self, tick: Tick) {
        Store::forget_through(self, tick);
    }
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
    by_name: BTreeMap<StoreId, Box<dyn AnyStore>>,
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
        Self {
            table,
            by_name: BTreeMap::new(),
        }
    }

    /// Every form there is.
    #[must_use]
    pub fn forms(&self) -> Forms<'_> {
        Forms::new(&self.table)
    }

    /// Adds an empty store.
    ///
    /// # Errors
    ///
    /// Returns [`StoreTwice`] when a store has this name already. Nothing is added then.
    pub fn add<T: HashState + Send + Sync + 'static>(
        &mut self,
        key: StoreKey<T>,
    ) -> Result<(), StoreTwice> {
        if self.by_name.contains_key(&key.id()) {
            return Err(StoreTwice(key.id()));
        }
        self.by_name.insert(key.id(), Box::new(Store::<T>::new()));
        Ok(())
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
        let store: &dyn Any = &**self.by_name.get(&key.id()).unwrap_or_else(|| missing(key));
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
            .unwrap_or_else(|| missing(key));
        store.downcast_mut().unwrap_or_else(|| other_type(key))
    }

    /// One digest of all state: the name and the digest of every store, in the order of the names.
    #[must_use]
    pub fn digest(&self, precision: Precision) -> Sha256 {
        let mut hash = StateHash::new(precision);
        hash.len(self.by_name.len());
        for (id, store) in &self.by_name {
            hash.put(id.0);
            hash.put(store.digest(precision).as_bytes().as_slice());
        }
        hash.finish()
    }

    /// The digest of one store, when there is one with this name.
    #[must_use]
    pub fn digest_of(&self, id: StoreId, precision: Precision) -> Option<Sha256> {
        Some(self.by_name.get(&id)?.digest(precision))
    }

    /// Forgets in every store which forms changed up to the end of `tick`.
    pub fn forget_through(&mut self, tick: Tick) {
        for store in self.by_name.values_mut() {
            store.forget_through(tick);
        }
    }
}

fn missing<T, S>(key: StoreKey<T>) -> S {
    panic!("no store was added under `{}`", key.id())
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
    use crate::event::Origin;
    use crate::ids::SystemId;
    use nvdata_resolve::FormId;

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
    fn every_store_forgets_together() {
        let mut stores = filled(true);
        stores.forget_through(Tick(3));
        assert!(stores.get(WEIGHT).changed_since(Tick(2)).full);
        assert!(stores.get(NAME).changed_since(Tick(2)).full);
        assert!(!stores.get(NAME).changed_since(Tick(3)).full);
    }
}
