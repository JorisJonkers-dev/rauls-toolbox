// SPDX-License-Identifier: GPL-3.0-only

//! [`CellPlace`]: which cell is meant, also where no plugin has one.

use nvdata_resolve::FormId;
use nvsim_core::{HashState, StateHash};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::position::STEP;
use crate::space::SpaceKey;
use crate::{Position, Space};

/// How many steps of a [`Position`] a cell of the grid is wide. Claim C2 of `specs/records/cell-world-land.md`.
const CELL: i64 = 65_536;
const _: () = assert!(CELL == 65_536 && 65_536.0 * STEP == nvdata_land::cell::CELL_UNITS);

/// How far a body may go beyond the border of a cell before another one counts as its own: 512 units, an eighth of a
/// cell. It is a choice of this engine.
const MARGIN: i64 = CELL / 8;

/// The furthest cell from the middle of a grid. It is far more than any world has.
const MOST: i64 = 1 << 24;

/// The place of one cell: a square of a grid, or a cell that lies in no worldspace. There need not be a cell at a place of
/// the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CellPlace {
    /// This square of the grid of this worldspace, by its number to the east and to the north.
    Grid(FormId, [i32; 2]),
    /// This cell, which is a space of its own.
    Room(FormId),
}

impl CellPlace {
    /// The place in which this position is. Nothing for a number that no grid has.
    ///
    /// The position counts in the steps in which two machines compare it. When it is the same for them, so is the cell.
    #[must_use]
    pub fn at(space: Space, position: Position) -> Option<Self> {
        let world = match space {
            Space::Inside(cell) => return Some(Self::Room(cell)),
            Space::World(world) => world,
        };
        grid_of(position).map(|grid| Self::Grid(world, grid))
    }

    /// Whether a body whose own cell this is still has it as its own: it is in it, or not far beyond its border.
    pub(crate) fn still_holds(self, space: Space, position: Position) -> bool {
        match (self, space) {
            (Self::Grid(world, grid), Space::World(now)) => {
                let [x, y, _] = position.steps();
                let holds = |(number, along): (i32, i64)| {
                    let start = i64::from(number) * CELL;
                    (start - MARGIN..start + CELL + MARGIN).contains(&along)
                };
                world == now && grid.into_iter().zip([x, y]).all(holds)
            }
            (Self::Room(cell), Space::Inside(now)) => cell == now,
            _ => false,
        }
    }

    /// Whether this is one of the cells around `centre`, up to `reach` of them in each direction. Around a room there is
    /// nothing but the room.
    pub(crate) fn is_around(self, centre: Self, reach: u8) -> bool {
        match (self, centre) {
            (Self::Grid(here, grid), Self::Grid(world, middle)) => {
                let mut ways = grid.into_iter().zip(middle);
                here == world && ways.all(|(one, other)| one.abs_diff(other) <= reach.into())
            }
            _ => self == centre,
        }
    }

    /// The places for which [`CellPlace::is_around`] says yes with this one in the middle.
    pub(crate) fn around(self, reach: u8) -> Vec<Self> {
        let Self::Grid(world, [x, y]) = self else {
            return vec![self];
        };
        let reach = i32::from(reach);
        let ways = |number: i32| number.saturating_sub(reach)..=number.saturating_add(reach);
        let column = |x| ways(y).map(move |y| Self::Grid(world, [x, y]));
        ways(x).flat_map(column).collect()
    }

    /// Writes it: 1, the worldspace and the two numbers, or 2 and the cell.
    pub(crate) fn write(
        self,
        keys: SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        match self {
            Self::Grid(world, [x, y]) => {
                SpaceKey::of(Space::World(world), keys)?.write(out)?;
                out.i32(x);
                out.i32(y);
                Ok(())
            }
            Self::Room(cell) => SpaceKey::of(Space::Inside(cell), keys)?.write(out),
        }
    }

    /// Reads what [`CellPlace::write`] wrote. Nothing when its plugin is not there.
    pub(crate) fn read(
        input: &mut SectionReader<'_>,
        keys: SessionKeys<'_>,
    ) -> Result<Option<Self>, SaveError> {
        let kind = input.u8()?;
        let space = SpaceKey::read(kind, input)?;
        let grid = match space {
            SpaceKey::World(_) => [input.i32()?, input.i32()?],
            SpaceKey::Inside(_) => [0; 2],
        };
        Ok(space.in_session(keys).map(|space| match space {
            Space::World(world) => Self::Grid(world, grid),
            Space::Inside(cell) => Self::Room(cell),
        }))
    }
}

/// The square of a grid in which this position is: claim C2. Nothing for a number that no grid has.
pub(crate) fn grid_of(position: Position) -> Option<[i32; 2]> {
    let number = |along: i64| {
        let cell = along.div_euclid(CELL);
        i32::try_from(cell).ok().filter(|_| cell.abs() <= MOST)
    };
    let [x, y, _] = position.steps();
    Some([number(x)?, number(y)?])
}

impl HashState for CellPlace {
    fn hash_state(&self, hash: &mut StateHash) {
        match self {
            Self::Grid(world, [x, y]) => {
                hash.put(&Space::World(*world));
                hash.put(x);
                hash.put(y);
            }
            Self::Room(cell) => hash.put(&Space::Inside(*cell)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::id;

    fn in_world(x: f32, y: f32) -> Option<CellPlace> {
        let position = Position::new([x, y, 0.0]).unwrap();
        CellPlace::at(Space::World(id(0, 1)), position)
    }

    fn square(x: i32, y: i32) -> CellPlace {
        CellPlace::Grid(id(0, 1), [x, y])
    }

    #[test]
    fn the_places_around_one_are_those_that_say_so() {
        let world = id(0, 1);
        let middle = CellPlace::Grid(world, [3, -4]);
        let around: std::collections::BTreeSet<_> = middle.around(2).into_iter().collect();
        assert_eq!(around.len(), 25);
        assert!(around.iter().all(|place| place.is_around(middle, 2)));
        assert_eq!(middle.around(0), [middle]);
        let room = CellPlace::Room(world);
        assert_eq!(room.around(2), [room]);
    }

    #[test]
    fn a_position_is_in_the_square_that_begins_at_or_before_it() {
        for (x, y, cell) in [
            (0.0, 4095.5, square(0, 0)),
            (4096.0, -0.5, square(1, -1)),
            (-4096.0, -4096.5, square(-1, -2)),
        ] {
            assert_eq!(in_world(x, y), Some(cell), "{x}, {y}");
        }
        let room = Space::Inside(id(0, 3));
        let far = Position::new([f32::MAX; 3]).unwrap();
        assert_eq!(CellPlace::at(room, far), Some(CellPlace::Room(id(0, 3))));
    }

    #[test]
    fn a_number_that_no_grid_has_is_in_no_square() {
        #[allow(clippy::cast_precision_loss, reason = "both are powers of 2")]
        let edge = (MOST * 4096) as f32;
        assert_eq!(in_world(edge, -edge), Some(square(1 << 24, -(1 << 24))));
        for far in [edge * 2.0, f32::MAX] {
            assert_eq!(in_world(far, 0.0), None);
            assert_eq!(in_world(0.0, -far), None);
        }
    }

    #[test]
    fn a_body_keeps_its_cell_until_it_is_an_eighth_of_a_cell_beyond_it() {
        let holds = |x, y| {
            let position = Position::new([x, y, 0.0]).unwrap();
            square(1, -1).still_holds(Space::World(id(0, 1)), position)
        };
        // From 4096 to 8192, and from -4096 to 0.
        for (inside, outside) in [
            ((3584.0, -9.0), (3583.0, -9.0)),
            ((8703.0, -9.0), (8704.0, -9.0)),
            ((5000.0, -4608.0), (5000.0, -4609.0)),
            ((5000.0, 511.0), (5000.0, 512.0)),
        ] {
            assert!(holds(inside.0, inside.1), "{inside:?}");
            assert!(!holds(outside.0, outside.1), "{outside:?}");
        }
        let there = Position::new([5000.0, -9.0, 0.0]).unwrap();
        for other in [Space::World(id(0, 2)), Space::Inside(id(0, 1))] {
            assert!(!square(1, -1).still_holds(other, there));
        }
        let room = CellPlace::Room(id(0, 3));
        assert!(room.still_holds(Space::Inside(id(0, 3)), there));
        assert!(!room.still_holds(Space::Inside(id(0, 4)), there));
    }

    #[test]
    fn what_is_around_a_square_is_in_its_grid_and_around_a_room_is_the_room() {
        let middle = square(4, -4);
        assert!(square(6, -6).is_around(middle, 2));
        assert!(square(2, -2).is_around(middle, 2));
        for far in [square(7, -4), square(4, -1), square(i32::MIN, i32::MAX)] {
            assert!(!far.is_around(middle, 2), "{far:?}");
        }
        assert!(!CellPlace::Grid(id(0, 2), [4, -4]).is_around(middle, 2));
        let room = |local| CellPlace::Room(id(0, local));
        assert!(room(1).is_around(room(1), 2));
        assert!(!room(2).is_around(room(1), 2));
        assert!(!room(1).is_around(middle, 2));
    }
}
