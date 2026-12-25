// SPDX-License-Identifier: GPL-3.0-only

//! [`Space`]: what shares one set of positions.

use nvdata_resolve::FormId;
use nvsim_core::{FormRecord, Forms, HashState, StateHash, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys, StableKey};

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

    /// The space of what this record puts into the world. Nothing when the plugin has the record in no cell.
    #[must_use]
    pub fn of_record(record: &FormRecord<'_>) -> Option<Self> {
        // In a damaged plugin the cell can be lost and the worldspace is still known.
        let world = record.world().map(Self::World);
        world.or(record.cell().map(Self::Inside))
    }

    /// What a waiting command begins its space with, for a worldspace and for a cell. They are not 0 or 1, with which a form
    /// by its name begins, so a command that got a space later can tell its older bytes.
    const NAMED: [u8; 2] = [2, 3];

    /// Writes the space of a command that waits: 2 and a worldspace, or 3 and a cell, by its name like
    /// [`nvsim_core::write_named`]. So it can also be one that no plugin has.
    ///
    /// # Errors
    ///
    /// Like [`nvsim_core::write_named`].
    pub fn write_named(
        self,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        let [in_world, in_cell] = Self::NAMED;
        let (kind, form) = match self {
            Self::World(world) => (in_world, world),
            Self::Inside(cell) => (in_cell, cell),
        };
        out.u8(kind);
        write_named(form, keys, out)
    }

    /// Reads what [`Space::write_named`] wrote.
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] when the bytes are no space.
    pub fn read_named(
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let kind = input.u8()?;
        Self::read_kind(kind, input, *keys)
    }

    /// Reads what [`Space::write_named`] wrote after its first byte, which was read already.
    pub(crate) fn read_kind(
        kind: u8,
        input: &mut SectionReader<'_>,
        keys: SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let [in_world, in_cell] = Self::NAMED;
        if kind == in_world {
            read_named(input, &keys).map(Self::World)
        } else if kind == in_cell {
            read_named(input, &keys).map(Self::Inside)
        } else {
            Err(input.wrong(format!("there is no space of the kind {kind}")))
        }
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

/// A [`Space`] by the name that its form has in a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SpaceKey {
    World(StableKey),
    Inside(StableKey),
}

impl SpaceKey {
    pub(crate) fn of(space: Space, keys: SessionKeys<'_>) -> Result<Self, SaveError> {
        Ok(match space {
            Space::World(world) => Self::World(keys.to_stable(world)?),
            Space::Inside(cell) => Self::Inside(keys.to_stable(cell)?),
        })
    }

    /// The space in this session, when its plugin is there.
    pub(crate) fn in_session(&self, keys: SessionKeys<'_>) -> Option<Space> {
        match self {
            Self::World(world) => keys.from_stable(world).map(Space::World),
            Self::Inside(cell) => keys.from_stable(cell).map(Space::Inside),
        }
    }

    pub(crate) fn write(&self, out: &mut SectionWriter) -> Result<(), SaveError> {
        let (kind, form) = match self {
            Self::World(world) => (Space::WORLD, world),
            Self::Inside(cell) => (Space::INSIDE, cell),
        };
        out.u8(kind);
        out.form(form)
    }

    /// Reads what [`SpaceKey::write`] wrote after the byte `kind`, which was read already.
    pub(crate) fn read(kind: u8, input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        match kind {
            Space::WORLD => input.form().map(Self::World),
            Space::INSIDE => input.form().map(Self::Inside),
            _ => Err(input.wrong(format!("there is no space of the kind {kind}"))),
        }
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
