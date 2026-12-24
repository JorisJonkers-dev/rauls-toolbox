// SPDX-License-Identifier: GPL-3.0-only

//! What this domain does when a game starts.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, HashState, Origin, StoreKey, StoreTwice, Stores, SystemId, Tick};

/// Who puts values into the stores before the first tick.
pub(crate) const AT_START: Origin = Origin::System(SystemId("world.start"));

/// Adds the stores of this domain, filled with what the plugins say. A game that goes on from a save does this first
/// and then [`WorldSection::restore`](crate::WorldSection::restore).
///
/// # Errors
///
/// Returns [`StoreTwice`] when `stores` has a store with the name of one of these. That one keeps its values, and the
/// others are added all the same.
pub fn start(stores: &mut Stores, forms: Forms<'_>) -> Result<(), StoreTwice> {
    let mut start = Start {
        forms,
        stores,
        twice: None,
    };
    crate::stores::register(&mut start);
    start.twice.map_or(Ok(()), Err)
}

/// A game that starts, as the function `register` of a store sees it.
#[derive(Debug)]
pub struct Start<'a> {
    forms: Forms<'a>,
    stores: &'a mut Stores,
    /// The first store whose name was taken. A `register` returns nothing, so it is kept here.
    twice: Option<StoreTwice>,
}

impl<'a> Start<'a> {
    /// What the plugins say.
    #[must_use]
    pub const fn forms(&self) -> Forms<'a> {
        self.forms
    }

    /// Adds a store with the values it starts with. When the name is taken, [`start`] says so.
    pub fn store<T: HashState + Send + Sync + 'static>(
        &mut self,
        key: StoreKey<T>,
        values: impl IntoIterator<Item = (FormId, T)>,
    ) {
        if let Err(twice) = self.stores.add(key) {
            self.twice.get_or_insert(twice);
            return;
        }
        let mut store = self.stores.get_mut(key).at(Tick(0), &AT_START);
        for (id, value) in values {
            store.insert(id, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stores::positions::POSITIONS;
    use crate::testing::{Game, id, move_to, placed};

    #[test]
    fn a_game_starts_with_every_reference_where_its_plugin_puts_it() {
        let game = Game::new(&[
            ("Base.esm", &[], &[placed(0x12, 1, [1.0, 2.0, 3.0])]),
            ("Mod.esp", &[], &[placed(0x11, 1, [4.0, 5.0, 6.0])]),
        ]);
        let stores = game.stores();
        let positions: Vec<_> = stores
            .get(POSITIONS)
            .iter()
            .map(|(id, position)| (id, position.xyz()))
            .collect();
        assert_eq!(
            positions,
            [
                (id(0, 0x12), [1.0, 2.0, 3.0]),
                (id(1, 0x11), [4.0, 5.0, 6.0])
            ]
        );
    }

    #[test]
    fn a_store_whose_name_is_taken_is_told_and_keeps_its_values() {
        let game = Game::new(&[("Base.esm", &[], &[placed(0x12, 1, [1.0, 2.0, 3.0])])]);
        let mut stores = game.stores();
        move_to(&mut stores, id(0, 0x12), [7.0; 3]);
        assert_eq!(
            start(&mut stores, game.forms()),
            Err(StoreTwice(POSITIONS.id()))
        );
        let position = stores.get(POSITIONS).get(id(0, 0x12)).unwrap();
        assert_eq!(position.xyz(), [7.0; 3]);
    }
}
