// SPDX-License-Identifier: GPL-3.0-only

//! How the state of the game is cut for a comparison.

use nvdata_resolve::FormId;
use nvsim_actors::{Players, Values, Wishes};
use nvsim_core::{Place, ShardMap, Sharding, StoreKey};
use nvsim_physics::Motions;
use nvsim_physics::limp::FallenBodies;
use nvsim_save::{SaveError, SectionId, SectionReader, SectionWriter, SessionKeys};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{Attended, Centres, Position};

/// How long the side of a cell is, in the unit of a [`Position`]. It is a choice for comparing and repairing, and no
/// fact about any game: the simulation has no cells of its own yet. When it streams the world, its own cells take the
/// place of these.
const SIDE: f32 = 2048.0;

/// The stores that are cut, one line each. A store that is not here is compared as one shard, and a difference in it
/// needs a copy of the whole state.
pub fn shards() -> ShardMap {
    ShardMap::new()
        .with::<Positions>()
        .with::<Attended>()
        .with::<Centres>()
        .with::<Players>()
        .with::<Wishes>()
        .with::<Values>()
        .with::<Motions>()
        .with::<FallenBodies>()
}

/// Where every placed reference stands.
struct Positions;

impl Sharding for Positions {
    type Value = Position;
    const STORE: StoreKey<Position> = POSITIONS;
    const SECTION: SectionId = SectionId::new("positions");

    fn place(_: FormId, position: &Position) -> Place {
        let [x, y, _] = position.xyz();
        let [x, y] = [x, y].map(cell);
        Place::Cell { x, y }
    }

    fn write(
        position: &Position,
        _: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        position
            .xyz()
            .into_iter()
            .for_each(|number| out.f32(number));
        Ok(())
    }

    fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Position, SaveError> {
        let xyz = [input.f32()?, input.f32()?, input.f32()?];
        Position::new(xyz).map_err(|error| input.wrong(error.to_string()))
    }
}

/// The cell of a number on one axis. It uses only what gives the same on every machine.
fn cell(number: f32) -> i32 {
    // The cast cuts off towards zero and stops at the ends of the range.
    #[allow(clippy::cast_possible_truncation)]
    let whole = (number / SIDE) as i32;
    #[allow(clippy::cast_precision_loss)]
    let below = whole as f32 * SIDE > number;
    if below {
        whole.saturating_sub(1)
    } else {
        whole
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{id, order};

    #[test]
    fn a_cell_reaches_from_its_lower_edge_up_to_the_next_one() {
        let cells = [
            (0.0, 0),
            (2047.9, 0),
            (2048.0, 1),
            (-0.1, -1),
            (-2048.0, -1),
            (-2048.5, -2),
            (f32::MAX, i32::MAX),
            (f32::MIN, i32::MIN),
        ];
        for (number, expected) in cells {
            assert_eq!(cell(number), expected, "{number}");
        }
        let position = Position::new([-1.0, 5000.0, 9.0]).unwrap();
        let place = Positions::place(id(0, 1), &position);
        assert_eq!(place, Place::Cell { x: -1, y: 2 });
    }

    #[test]
    fn a_position_is_written_bit_for_bit_and_no_other_is_read() {
        let order = order(&["A.esm"]);
        let keys = SessionKeys::new(&order);
        let packed = |xyz: [f32; 3]| {
            nvsim_save::Packed::new(1, |out| {
                for number in xyz {
                    out.f32(number);
                }
                Ok(())
            })
        };
        let read = |xyz| {
            let section = Positions::SECTION;
            let packed = packed(xyz).unwrap();
            packed.open(section, &[], keys, |input| Positions::read(input, &keys))
        };
        let position = Position::new([0.1, -7.0, f32::MIN_POSITIVE]).unwrap();
        let written = nvsim_save::Packed::new(1, |out| Positions::write(&position, &keys, out));
        assert_eq!(written, packed(position.xyz()));
        assert_eq!(read(position.xyz()).unwrap().value, position);
        assert!(read([0.0, f32::NAN, 0.0]).is_err());
    }
}
