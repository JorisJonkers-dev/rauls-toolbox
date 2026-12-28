// SPDX-License-Identifier: GPL-3.0-only

//! The list of one kind of thing in a place.

use std::collections::{BTreeMap, btree_map};
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};

/// Everything of one kind in a [`Place`](super::Place), by its id.
///
/// It is a map that notes when somebody writes in it, so a frame looks only at the lists that are others than in the last one. A place
/// outside has more than a thousand things that stay as they are for minutes.
#[derive(Debug, Clone)]
pub struct PlaceList<K, V> {
    all: BTreeMap<K, V>,
    /// Another number after each time that it was written. A copy has the same one, and what is empty from the start has 0.
    written: u64,
}

impl<K, V> PlaceList<K, V> {
    fn of(all: BTreeMap<K, V>) -> Self {
        Self {
            all,
            written: next(),
        }
    }

    /// Two lists with the same number have the same in them.
    pub(crate) const fn written(&self) -> u64 {
        self.written
    }
}

/// A number that no list has yet.
fn next() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed) + 1
}

impl<K, V> Deref for PlaceList<K, V> {
    type Target = BTreeMap<K, V>;

    fn deref(&self) -> &Self::Target {
        &self.all
    }
}

/// Whoever asks for this writes in it, so do not ask when there is nothing to write.
impl<K, V> DerefMut for PlaceList<K, V> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.written = next();
        &mut self.all
    }
}

impl<K, V> Default for PlaceList<K, V> {
    fn default() -> Self {
        Self {
            all: BTreeMap::new(),
            written: 0,
        }
    }
}

/// Two are the same when the same is in them, whenever that was written.
impl<K: PartialEq, V: PartialEq> PartialEq for PlaceList<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.all == other.all
    }
}

impl<K, V> From<BTreeMap<K, V>> for PlaceList<K, V> {
    fn from(all: BTreeMap<K, V>) -> Self {
        Self::of(all)
    }
}

impl<K: Ord, V, const N: usize> From<[(K, V); N]> for PlaceList<K, V> {
    fn from(all: [(K, V); N]) -> Self {
        Self::of(all.into())
    }
}

impl<K: Ord, V> FromIterator<(K, V)> for PlaceList<K, V> {
    fn from_iter<T: IntoIterator<Item = (K, V)>>(all: T) -> Self {
        Self::of(all.into_iter().collect())
    }
}

impl<'a, K, V> IntoIterator for &'a PlaceList<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = btree_map::Iter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.all.iter()
    }
}
