// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a cell that is near a player.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::CellPlace;
use crate::stores::attended::ATTENDED;

/// A cell that is near a player, under its id. It is `added` when somebody comes near it and `removed` when nobody is near
/// it any more, and never `changed` in between.
///
/// What the cell looks like is in the [`CellRow`](crate::rows::cell::CellRow) of the same id. The cells that a picture
/// shows follow from its camera and not from this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttendedRow {
    /// Where it is.
    pub place: CellPlace,
}

impl Projection for AttendedRow {
    type Value = CellPlace;
    type Row = Self;
    const STORE: StoreKey<CellPlace> = ATTENDED;

    fn row(_: FormId, place: &CellPlace, _: Forms<'_>) -> Self {
        Self { place: *place }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, Hands, cell, id, looped, made};
    use crate::{Body, Position, Space};

    #[test]
    fn a_reader_is_told_of_a_cell_when_somebody_is_near_and_when_everybody_left() {
        let game = Game::new(&[("Base.esm", &[], &[cell(3, None)])]);
        let (players, room) = (Hands::default(), id(0, 3));
        let mut sim = looped(&game, players.clone());
        let (mut reader, first) = sim.world().subscribe::<AttendedRow>();
        assert!(first.full && first.added.is_empty());
        let body = Body {
            id: made(0),
            space: Space::Inside(room),
            at: Position::new([0.0; 3]).unwrap(),
        };
        players.0.lock().unwrap().push(body);
        sim.run(1, |_| ());
        let place = CellPlace::Room(room);
        let next = sim.world().project(&mut reader);
        assert_eq!(next.added, [(room, AttendedRow { place })]);
        sim.run(1, |_| ());
        let next = sim.world().project(&mut reader);
        assert!(next.added.is_empty() && next.changed.is_empty() && next.removed.is_empty());
        players.0.lock().unwrap().clear();
        sim.run(1, |_| ());
        assert_eq!(sim.world().project(&mut reader).removed, [room]);
    }
}
