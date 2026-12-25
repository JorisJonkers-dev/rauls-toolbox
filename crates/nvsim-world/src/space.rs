// SPDX-License-Identifier: GPL-3.0-only

//! [`Space`]: what shares one set of positions.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, HashState, StateHash};

use crate::forms::cell::CellForm;
use crate::forms::worldspace::WorldspaceForm;

/// What a position counts in: a worldspace, or one inner cell. Two things whose spaces differ are never beside each
/// other, even when their positions are equal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Space {
    /// This worldspace, with all cells of its grid.
    World(FormId),
    /// This cell, which lies in no worldspace.
    Inside(FormId),
}

impl Space {
    /// The byte before a worldspace, in a save and in the hash.
    pub(crate) const WORLD: u8 = 1;
    /// The byte before a cell that is a space of its own.
    pub(crate) const INSIDE: u8 = 2;

    /// The space of a cell and of what is in it.
    #[must_use]
    pub const fn of_cell(cell: FormId, world: Option<FormId>) -> Self {
        match world {
            Some(world) => Self::World(world),
            None => Self::Inside(cell),
        }
    }

    /// Whether a plugin has it.
    ///
    /// # Errors
    ///
    /// Says what is missing, by its id. A cell that lies in a worldspace is not a space.
    pub(crate) fn is_there(self, forms: Forms<'_>) -> Result<(), String> {
        let (what, id, there) = match self {
            Self::World(id) => {
                let world = forms.get::<WorldspaceForm>(id);
                ("worldspace", id, world.is_some())
            }
            Self::Inside(id) => {
                let cell = forms.get::<CellForm>(id);
                let there = cell.is_some_and(|cell| cell.space == self);
                ("cell outside every worldspace", id, there)
            }
        };
        there
            .then_some(())
            .ok_or_else(|| format!("there is no {what} with the id {id}"))
    }
}

impl HashState for Space {
    fn hash_state(&self, hash: &mut StateHash) {
        let (kind, id) = match self {
            Self::World(world) => (Self::WORLD, world),
            Self::Inside(cell) => (Self::INSIDE, cell),
        };
        hash.put(&kind);
        hash.put(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{cell, id, small_world};

    #[test]
    fn a_worldspace_and_a_room_are_spaces_and_a_square_of_a_grid_is_not() {
        let game = small_world(vec![(cell(0x20, Some([0, 0])), Vec::new())]);
        let stores = game.stores();
        let is_there = |space: Space| space.is_there(stores.forms());
        assert_eq!(is_there(Space::World(id(0, 1))), Ok(()));
        assert_eq!(is_there(Space::Inside(id(0, 3))), Ok(()));
        for (space, told) in [
            (Space::Inside(id(0, 0x20)), "outside every worldspace"),
            (Space::World(id(0, 3)), "no worldspace"),
        ] {
            let refused = is_there(space).unwrap_err();
            assert!(refused.contains(told), "{refused}");
        }
    }
}
