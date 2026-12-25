// SPDX-License-Identifier: GPL-3.0-only

//! A cell: a piece of a worldspace, or a place of its own.

use nvdata_land::cell::CellFields;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use super::land::refused;
use crate::Space;

/// What a plugin says about a cell. The claims are C1 to C4 of `specs/records/cell-world-land.md`.
///
/// A record can also hide the land of some quarters. Which bit hides which is open (request `land-hidden-quadrants`), so
/// it is not kept and nothing is hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellForm {
    /// What the positions in it count in.
    pub space: Space,
    /// Its place on the grid of its worldspace, to the east and to the north. An inner cell has none, and neither has one
    /// that states no place.
    pub grid: Option<[i32; 2]>,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<CellForm>();
}

impl CellForm {
    /// The place on the grid at which this X and Y are: claim C2. Nothing for a number that no grid has.
    #[must_use]
    pub fn grid_at([x, y, _]: [f32; 3]) -> Option<[i32; 2]> {
        // What an `i32` holds exactly in an `f32`, and far more than any world has.
        const MOST: f32 = 16_777_216.0;
        let number = |along: f32| {
            let cells = (along / nvdata_land::cell::CELL_UNITS).floor();
            #[allow(
                clippy::cast_possible_truncation,
                reason = "it is a whole number that fits"
            )]
            (cells.abs() <= MOST).then_some(cells as i32)
        };
        Some([number(x)?, number(y)?])
    }
}

impl Form for CellForm {
    const KIND: FormKind = FormKind::new(*b"CELL");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let mut fields = CellFields::default();
        for part in record.subrecords() {
            fields
                .subrecord(part.sig, &part.data)
                .map_err(|error| refused(part.sig, error))?;
        }
        let space = Space::of_cell(record.id(), record.world());
        let grid = fields.grid.map(|grid| [grid.x, grid.y]);
        let grid = grid.filter(|_| matches!(space, Space::World(_)));
        Ok(Self { space, grid })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{cell, id, small_world};

    #[test]
    fn a_cell_is_in_a_worldspace_at_a_place_or_on_its_own() {
        let game = small_world(vec![(cell(0x20, Some([-3, 7])), Vec::new())]);
        assert_eq!(game.problems, []);
        let form = |local| *game.table.get::<CellForm>(id(0, local)).unwrap();
        let world = Space::World(id(0, 1));
        let grid = Some([-3, 7]);
        assert_eq!(form(0x20), CellForm { space: world, grid });
        // The one that stands for the whole worldspace states no place here.
        let grid = None;
        assert_eq!(form(2), CellForm { space: world, grid });
        let space = Space::Inside(id(0, 3));
        assert_eq!(form(3), CellForm { space, grid });
    }

    #[test]
    fn a_position_is_in_the_cell_that_begins_at_or_before_it() {
        let at = |x, y| CellForm::grid_at([x, y, 9.0]);
        assert_eq!(at(0.0, 4095.5), Some([0, 0]));
        assert_eq!(at(4096.0, -0.5), Some([1, -1]));
        assert_eq!(at(-4096.0, -4096.5), Some([-1, -2]));
        assert_eq!(at(f32::MAX, 0.0), None);
    }
}
