// SPDX-License-Identifier: GPL-3.0-only

//! Which cells are near a player.

use std::collections::BTreeSet;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Start, Store, StoreKey};

use crate::{CellPlace, Position, Side, Space};

/// Every cell that is near a player, with its place. [`Attend`](crate::Attend) alone writes it, once in every tick.
///
/// Whether something acts does not follow from this store, because there are places without a cell: ask [`Near`].
pub const ATTENDED: StoreKey<CellPlace> = StoreKey::new("world.attended");

/// The cell in the middle of what each player attends, by the reference that is their body.
///
/// It is not always the cell in which the body is, because a body keeps its cell for a short way beyond the border. So
/// it does not follow from the place of the body, and it is state.
pub const CENTRES: StoreKey<CellPlace> = StoreKey::new("world.centres");

/// How large the square of cells around every player is. The store has one value, under [`HOME`].
pub const SIDE: StoreKey<Side> = StoreKey::new("world.side");

/// The id under which the one value of [`SIDE`] stands. No form has it.
pub const HOME: FormId = FormId::MAX;

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(ATTENDED, []);
    start.store(CENTRES, []);
    start.store(SIDE, [(HOME, Side::DEFAULT)]);
}

/// How large the square of cells around every player is.
#[must_use]
pub fn side(side: &Store<Side>) -> Side {
    side.get(HOME).copied().unwrap_or_default()
}

/// Makes the square around every player this large from now on. Which cells are reached or left by that is told in the
/// same tick when a command asks.
pub fn set_side<E>(change: &mut Change<'_, E>, to: Side) {
    if side(change.read(SIDE)) != to {
        change.write(SIDE).insert(HOME, to);
    }
}

/// What is near a player in this tick, for everything that acts only there: a mover, a person, a script.
///
/// It is a copy, so whoever has it can write to every store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Near {
    centres: Vec<CellPlace>,
    reach: u8,
}

impl Near {
    /// From the stores [`CENTRES`] and [`SIDE`]. A system states that it reads both, and runs after
    /// [`Attend::ID`](crate::Attend::ID).
    #[must_use]
    pub fn of(centres: &Store<CellPlace>, side: &Store<Side>) -> Self {
        let mut centres: Vec<_> = centres.iter().map(|(_, centre)| *centre).collect();
        centres.sort_unstable();
        centres.dedup();
        let reach = self::side(side).reach();
        Self { centres, reach }
    }

    /// Whether what stands here acts. That is so in every attended cell, and also between them at a place of the grid for
    /// which no plugin has a cell.
    #[must_use]
    pub fn holds(&self, space: Space, position: Position) -> bool {
        CellPlace::at(space, position).is_some_and(|place| self.has(place))
    }

    /// Every place near a player, each once. There need not be a cell at each: a thing that stands there acts all the same.
    pub fn places(&self) -> impl Iterator<Item = CellPlace> {
        let around = |centre: &CellPlace| centre.around(self.reach);
        let places: BTreeSet<_> = self.centres.iter().flat_map(around).collect();
        places.into_iter()
    }

    /// Whether this cell is near a player.
    #[must_use]
    pub fn has(&self, place: CellPlace) -> bool {
        let mut centres = self.centres.iter();
        centres.any(|centre| place.is_around(*centre, self.reach))
    }
}
