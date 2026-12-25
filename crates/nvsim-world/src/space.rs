// SPDX-License-Identifier: GPL-3.0-only

//! [`Space`]: what shares one set of positions.

use nvdata_resolve::FormId;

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
    /// The space of a cell and of what is in it.
    #[must_use]
    pub const fn of_cell(cell: FormId, world: Option<FormId>) -> Self {
        match world {
            Some(world) => Self::World(world),
            None => Self::Inside(cell),
        }
    }
}
