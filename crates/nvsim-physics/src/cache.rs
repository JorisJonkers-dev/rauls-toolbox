// SPDX-License-Identifier: GPL-3.0-only

//! [`SolidsCache`]: the solids that were made already.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::cell::CellKey;
use crate::solids::{Contents, Solids};

/// After how many ticks without a question the solids of a cell go: ten seconds. Nothing but the time that a tick takes
/// depends on it.
const KEPT: u64 = 600;

/// The solids that were made already, by cell.
///
/// It can be late and is never different. Solids say what they were made from, and those of anything but the contents of
/// this tick are not used: the tick then makes them itself and is slower. So whoever runs the simulation can hand in
/// solids from another thread, before a body comes near, and no answer depends on whether he did.
#[derive(Debug, Default)]
pub struct SolidsCache(Mutex<Held>);

#[derive(Debug, Default)]
struct Held {
    cells: BTreeMap<CellKey, (Arc<Solids>, u64)>,
    tick: u64,
    late: u64,
}

impl Held {
    /// The solids of these contents, which somebody asks for in this tick.
    fn find(&mut self, cell: CellKey, contents: &Contents) -> Option<Arc<Solids>> {
        let (solids, used) = self.cells.get_mut(&cell)?;
        solids.are_of(contents).then(|| {
            *used = self.tick;
            Arc::clone(solids)
        })
    }
}

impl SolidsCache {
    /// An empty one.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Hands in solids that were made beforehand, in the place of what is there for their cell.
    pub fn warm(&self, solids: Arc<Solids>) {
        let mut held = self.held();
        let tick = held.tick;
        held.cells.insert(solids.cell(), (solids, tick));
    }

    /// Whether the solids of these contents are there. They are kept for as long as if a tick had asked for them now, so
    /// whoever hands in what a body will need does it once.
    #[must_use]
    pub fn keeps(&self, cell: CellKey, contents: &Contents) -> bool {
        self.held().find(cell, contents).is_some()
    }

    /// How often solids were asked for that nobody had handed in or made before. It is no part of the game: it says
    /// whether whoever calls [`SolidsCache::warm`] is early enough.
    #[must_use]
    pub fn late(&self) -> u64 {
        self.held().late
    }

    /// The solids of a cell and of the cells around it, in the order that [`step_body`](crate::step_body) wants.
    /// `contents` says what is in a cell now.
    pub fn around(
        &self,
        cell: CellKey,
        mut contents: impl FnMut(CellKey) -> Contents,
    ) -> Vec<Arc<Solids>> {
        let cells = cell.with_neighbours();
        cells.map(|cell| self.get(cell, contents(cell))).collect()
    }

    /// The solids of these contents, made now when nobody was earlier.
    fn get(&self, cell: CellKey, contents: Contents) -> Arc<Solids> {
        let mut held = self.held();
        if let Some(solids) = held.find(cell, &contents) {
            return solids;
        }
        let tick = held.tick;
        let solids = Arc::new(Solids::of(cell, contents));
        held.late += 1;
        held.cells.insert(cell, (Arc::clone(&solids), tick));
        solids
    }

    /// Ends a tick, and lets go what nobody has asked for in a while.
    pub(crate) fn end_tick(&self) {
        let mut held = self.held();
        held.tick += 1;
        let tick = held.tick;
        held.cells.retain(|_, (_, used)| tick - *used < KEPT);
    }

    /// Whoever panicked with it in his hands left whole entries behind, so it goes on.
    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{at, block, land};

    fn contents(height: f32) -> Contents {
        let things = [block(1, [0.0; 3], [height; 3])].into();
        let land = Some(land(|_, _| height));
        Contents { land, things }
    }

    #[test]
    fn solids_are_made_once_and_again_when_something_is_different() {
        let cache = SolidsCache::new();
        let cell = at([0, 0]);
        let first = cache.get(cell, contents(8.0));
        // Not the same lists, and the same bits in them.
        assert!(Arc::ptr_eq(&first, &cache.get(cell, contents(8.0))));
        assert_eq!(cache.late(), 1);
        let other = cache.get(cell, contents(16.0));
        assert!(other.are_of(&contents(16.0)) && !Arc::ptr_eq(&first, &other));
        assert_eq!(cache.late(), 2);
    }

    #[test]
    fn solids_that_are_out_of_date_are_not_used() {
        let cache = SolidsCache::new();
        let cell = at([0, 0]);
        let early = Arc::new(Solids::of(cell, contents(8.0)));
        cache.warm(Arc::clone(&early));
        assert!(Arc::ptr_eq(&early, &cache.get(cell, contents(8.0))));
        assert_eq!(cache.late(), 0);
        assert!(cache.get(cell, contents(24.0)).are_of(&contents(24.0)));
        // Somebody was slow and hands in the old ones now.
        cache.warm(early);
        assert!(cache.get(cell, contents(24.0)).are_of(&contents(24.0)));
        assert_eq!(cache.late(), 2);
    }

    #[test]
    fn whoever_makes_solids_beforehand_learns_which_are_there_and_keeps_them() {
        let cache = SolidsCache::new();
        let cells = [at([0, 0]), at([1, 0])];
        for cell in cells {
            assert!(!cache.keeps(cell, &contents(8.0)));
            cache.warm(Arc::new(Solids::of(cell, contents(8.0))));
            assert!(cache.keeps(cell, &contents(8.0)));
            assert!(!cache.keeps(cell, &contents(16.0)));
        }
        for _ in 0..KEPT {
            assert!(cache.keeps(cells[0], &contents(8.0)));
            cache.end_tick();
        }
        assert!(cache.keeps(cells[0], &contents(8.0)));
        assert!(!cache.keeps(cells[1], &contents(8.0)));
        assert_eq!(cache.late(), 0);
    }

    #[test]
    fn solids_go_when_nobody_asks_for_them() {
        let cache = SolidsCache::new();
        let cells = [at([0, 0]), at([5, 5])];
        for cell in cells {
            cache.get(cell, Contents::default());
        }
        for _ in 0..KEPT {
            cache.get(cells[0], Contents::default());
            cache.end_tick();
        }
        let left: Vec<_> = cache.held().cells.keys().copied().collect();
        assert_eq!(left, cells[..1]);
    }
}
