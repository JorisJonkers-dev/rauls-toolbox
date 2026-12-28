// SPDX-License-Identifier: GPL-3.0-only

//! [`Cells`]: the land of every cell of the game that runs, by its place.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, RunningGame, drop_beside};
use nvsim_core::{FormTable, Forms};
use nvsim_world::Space;
use nvsim_world::rows::cell::{CellRow, LandRow, cells};
use nvsim_world::rows::reference::ReferenceRow;

use crate::near::Spot;

/// The land of every cell that has one, by the place of the cell. The land itself is shared with the simulation and not
/// copied.
#[derive(Resource, Default)]
// state: presentation
pub struct Cells {
    lands: HashMap<Spot, (FormId, LandRow)>,
    /// The forms of the plugins from which they were made.
    of: Option<Arc<FormTable>>,
}

impl fmt::Debug for Cells {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cells({} with a land)", self.lands.len())
    }
}

impl Cells {
    /// The cells of these rows. Of two at one place that both have a land, the one with the higher id counts, which
    /// is a choice of this engine. The ground of
    /// an inner cell is a model like everything else in it, so a land in one is not shown.
    #[must_use]
    pub fn new(rows: impl IntoIterator<Item = (FormId, CellRow)>) -> Self {
        let mut rows: Vec<_> = rows.into_iter().collect();
        rows.sort_unstable_by_key(|(id, _)| *id);
        let rows = rows.into_iter().filter_map(|(id, row)| {
            let (Space::World(_), Some(grid), Some(land)) = (row.space, row.grid, row.land) else {
                return None;
            };
            let space = row.space;
            Some((Spot { space, grid }, (id, land)))
        });
        Self {
            lands: rows.collect(),
            of: None,
        }
    }

    /// The cell at this place and its land, when it has one.
    #[must_use]
    pub fn land(&self, spot: Spot) -> Option<(FormId, &LandRow)> {
        self.lands.get(&spot).map(|(id, land)| (*id, land))
    }

    /// The cells of this game. In a large one that takes as long as ten frames, so whoever makes a game on another thread makes
    /// them there too.
    #[must_use]
    pub fn of(game: &RunningGame) -> Self {
        let table = game.world().stores().table();
        Self {
            of: Some(Arc::clone(table)),
            ..Self::new(cells(Forms::new(table)))
        }
    }

    /// Whether they are those of this game, or of another one with the same plugins.
    fn is_of(&self, game: &RunningGame) -> bool {
        let table = game.world().stores().table();
        self.of.as_ref().is_some_and(|of| Arc::ptr_eq(of, table))
    }
}

/// Asks the game for its cells when it starts. Nothing in play changes them, so after a load they are the same, and whoever
/// started the game can have made them already.
#[allow(
    clippy::needless_pass_by_value,
    reason = "a system takes its parameters by value"
)]
pub(crate) fn ask(
    references: Res<'_, Deltas<ReferenceRow>>,
    game: Option<Res<'_, RunningGame>>,
    mut shown: ResMut<'_, Cells>,
) {
    // Whoever follows a game starts anew in the same frame.
    if references.start.is_none() {
        return;
    }
    match game {
        Some(game) if shown.is_of(&game) => {}
        Some(game) => *shown = Cells::of(&game),
        None => drop_beside(std::mem::take(&mut *shown)),
    }
}
