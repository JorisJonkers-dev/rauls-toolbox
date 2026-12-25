// SPDX-License-Identifier: GPL-3.0-only

//! [`CellKey`]: which piece of the world.

use nvdata_resolve::FormId;

/// The side of a cell of a worldspace, in units of a plugin file: `[documented]`, claim C2 of
/// `specs/records/cell-world-land.md`.
pub const SIDE: f32 = nvdata_land::cell::CELL_UNITS;

/// A cell: a square of a worldspace, or a room of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellKey {
    /// What the positions in it count in: its worldspace, or the cell itself when it is a room.
    pub space: FormId,
    /// Its place on the grid of its worldspace, to the east and to the north. A room has none.
    pub grid: Option<[i32; 2]>,
}

impl CellKey {
    /// The cell in which a place is. `room` says that the space is one cell and has no grid.
    ///
    /// Nothing for a place so far out that its cell has no whole number any more, which is far beyond every world.
    #[must_use]
    pub fn at(space: FormId, room: bool, [x, y, _]: [f32; 3]) -> Option<Self> {
        // Up to here an `f32` holds every whole number.
        const MOST: f32 = 16_777_216.0;
        let along = |place: f32| {
            let cells = (place / SIDE).floor();
            #[allow(
                clippy::cast_possible_truncation,
                reason = "it is a whole number that fits"
            )]
            (cells.abs() < MOST).then_some(cells as i32)
        };
        let grid = [along(x)?, along(y)?];
        let grid = (!room).then_some(grid);
        Some(Self { space, grid })
    }

    /// Where its south-west corner is. A room has its own zero there.
    pub(crate) fn corner(self) -> [f32; 2] {
        self.grid.map_or([0.0; 2], |grid| {
            #[allow(
                clippy::cast_precision_loss,
                reason = "a cell further out than an `f32` counts has no key"
            )]
            grid.map(|cells| cells as f32 * SIDE)
        })
    }

    /// The cell and those around it, in the order of their places. A room is alone.
    pub(crate) fn with_neighbours(self) -> impl Iterator<Item = Self> {
        let steps = if self.grid.is_some() { 3 } else { 1 };
        let squares = (0..steps).flat_map(move |south| (0..steps).map(move |west| [west, south]));
        squares.filter_map(move |[west, south]| {
            let Some([x, y]) = self.grid else {
                return Some(self);
            };
            let grid = Some([x.checked_add(west - 1)?, y.checked_add(south - 1)?]);
            Some(Self { grid, ..self })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORLD: FormId = FormId::MAX;

    fn grid(at: [f32; 3]) -> Option<[i32; 2]> {
        CellKey::at(WORLD, false, at)?.grid
    }

    #[test]
    fn a_place_is_in_the_square_to_the_north_east_of_its_corner() {
        assert_eq!(grid([0.0, 4095.9, 9e9]), Some([0, 0]));
        assert_eq!(grid([4096.0, -0.1, 0.0]), Some([1, -1]));
        assert_eq!(grid([-4096.0, -4096.1, 0.0]), Some([-1, -2]));
        assert_eq!(grid([1e30, 0.0, 0.0]), None);
        assert_eq!(grid([0.0, f32::NEG_INFINITY, 0.0]), None);
        assert_eq!(grid([f32::NAN, 0.0, 0.0]), None);
        let cell = CellKey::at(WORLD, false, [4100.0, -1.0, 0.0]).unwrap();
        assert_eq!(cell.corner(), [4096.0, -4096.0]);
    }

    #[test]
    fn a_square_has_eight_neighbours_and_a_room_has_none() {
        let around = |cell: CellKey| cell.with_neighbours().collect::<Vec<_>>();
        let square = CellKey::at(WORLD, false, [0.0; 3]).unwrap();
        let cells = around(square);
        assert_eq!(cells.len(), 9);
        assert_eq!(cells[0].grid, Some([-1, -1]));
        assert_eq!(cells[1].grid, Some([0, -1]));
        assert_eq!(cells[4], square);
        let room = CellKey::at(WORLD, true, [9999.0, 0.0, 0.0]).unwrap();
        assert_eq!((room.grid, room.corner()), (None, [0.0; 2]));
        assert_eq!(around(room), [room]);
        let grid = Some([i32::MAX, 0]);
        assert_eq!(around(CellKey { grid, ..square }).len(), 6);
    }
}
