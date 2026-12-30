// SPDX-License-Identifier: GPL-3.0-only

//! The stores of a game before its first tick.

use std::sync::Arc;

use nvdata_resolve::FormId;

use crate::event::Origin;
use crate::form::{FormTable, Forms, Overrides};
use crate::hash::HashState;
use crate::ids::{SystemId, Tick};
use crate::store::StoreKey;
use crate::stores::{StoreTwice, Stores};

/// A game that starts. Every store of a domain adds itself here, with the values that follow from the plugins.
///
/// A store is one file in the crate of its domain. The file has a function `register`, which hands the store to
/// [`Start::store`]. The build finds the files and calls each of them, so nobody keeps a list.
#[derive(Debug)]
pub struct Start<'a> {
    forms: Forms<'a>,
    stores: Stores,
    /// The first store whose name was taken. A `register` returns nothing, so it is kept here.
    twice: Option<StoreTwice>,
}

impl<'a> Start<'a> {
    /// Who puts values into the stores before the first tick.
    pub const ORIGIN: Origin = Origin::System(SystemId("start"));

    /// A game with these forms and without a store.
    #[must_use]
    pub fn new(table: &'a Arc<FormTable>) -> Self {
        Self {
            forms: Forms::new(table),
            stores: Stores::with_forms(Arc::clone(table)),
            twice: None,
        }
    }

    /// The same for a load: a game with forms that play changed before it was saved. What follows from the forms then
    /// follows from the changed ones.
    #[must_use]
    pub fn with_overrides(table: &'a Arc<FormTable>, overrides: &'a Overrides) -> Self {
        Self {
            forms: Forms::of_plugins(table, overrides),
            stores: Stores::with_changed_forms(Arc::clone(table), overrides.clone()),
            twice: None,
        }
    }

    /// What the plugins say, and what play changed of it before a load.
    #[must_use]
    pub const fn forms(&self) -> Forms<'a> {
        self.forms
    }

    /// Adds a store with the values it starts with. When the name is taken, [`Start::finish`] says so.
    pub fn store<T: Clone + HashState + Send + Sync + 'static>(
        &mut self,
        key: StoreKey<T>,
        values: impl IntoIterator<Item = (FormId, T)>,
    ) {
        if let Err(twice) = self.stores.add(key) {
            self.twice.get_or_insert(twice);
            return;
        }
        let mut store = self.stores.get_mut(key).at(Tick(0), &Self::ORIGIN);
        for (id, value) in values {
            store.insert(id, value);
        }
    }

    /// The stores, when every one of them was added.
    ///
    /// # Errors
    ///
    /// Returns the first [`StoreTwice`]. Two stores with one name are a fault in the code.
    pub fn finish(mut self) -> Result<Stores, StoreTwice> {
        self.stores.have_started();
        self.twice.map_or(Ok(self.stores), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEIGHT: StoreKey<u32> = StoreKey::new("test.weight");
    const NAME: StoreKey<String> = StoreKey::new("test.name");

    fn form(local: u32) -> FormId {
        FormId::from_parts(1, local).unwrap()
    }

    #[test]
    fn a_store_starts_with_its_values_and_nobody_in_play_has_changed_them() {
        let table = Arc::default();
        let mut start = Start::new(&table);
        start.store(WEIGHT, [(form(2), 20), (form(1), 10)]);
        start.store(NAME, []);
        let stores = start.finish().unwrap();
        assert_eq!(stores.ids().collect::<Vec<_>>(), [NAME.id(), WEIGHT.id()]);
        let weights: Vec<_> = stores.get(WEIGHT).iter().collect();
        assert_eq!(weights, [(form(1), &10), (form(2), &20)]);
        assert_eq!(stores.get(WEIGHT).touched().len(), 0);
        let mark = stores.get(WEIGHT).mark(form(1)).unwrap();
        assert_eq!((mark.tick, &mark.origin), (Tick(0), &Start::ORIGIN));
        assert_eq!(stores.get(WEIGHT).changed_since(Tick(0)).added, []);
    }

    #[test]
    fn the_first_store_whose_name_is_taken_is_told() {
        let table = Arc::default();
        let mut start = Start::new(&table);
        start.store(WEIGHT, []);
        start.store(NAME, []);
        start.store(WEIGHT, [(form(1), 10)]);
        start.store(NAME, []);
        assert_eq!(start.finish().unwrap_err(), StoreTwice(WEIGHT.id()));
    }
}
