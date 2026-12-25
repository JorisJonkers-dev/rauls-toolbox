// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a placed reference.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreId, StoreKey, Stores};

use crate::forms::object;
use crate::forms::reference::find;
use crate::stores::positions::POSITIONS;
use crate::stores::turns::{TURNS, turn_of};
use crate::{Position, Space, Turn};

/// A placed reference, for whoever shows or follows it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceRow {
    /// The base object: what kind of thing it is.
    pub base: FormId,
    /// The file with the model of the base object, by its path in the game. A reference without one is seen as nothing.
    /// That the game does the same is a `[hypothesis]`. A person and a creature have none here: they are put together from
    /// parts, which this domain does not read.
    pub model: Option<Arc<str>>,
    /// Where it stands.
    pub position: Position,
    /// How it is turned.
    pub turn: Turn,
    /// What its position counts in. Nothing for one of which nobody says it: see
    /// [`ReferenceForm::space`](crate::forms::reference::ReferenceForm::space).
    pub space: Option<Space>,
}

impl Projection for ReferenceRow {
    type Value = Position;
    type Row = Self;
    const STORE: StoreKey<Position> = POSITIONS;
    const BESIDE: &'static [StoreId] = &[TURNS.id()];

    /// The row of a reference of which play changed nothing but the place.
    ///
    /// # Panics
    ///
    /// Panics when something has a position and is no reference. Every function that writes to [`POSITIONS`] keeps to
    /// that, so it is a fault in the code of this crate.
    fn row(id: FormId, position: &Position, forms: Forms<'_>) -> Self {
        let form = find(forms, id).expect("what has a position is a reference");
        let base = form.base;
        Self {
            space: form.space,
            base,
            model: object::model(forms, base),
            position: *position,
            turn: form.turn,
        }
    }

    fn row_beside(id: FormId, position: &Position, stores: &Stores) -> Self {
        let forms = stores.forms();
        Self {
            turn: turn_of(forms, stores.get(TURNS), id),
            ..Self::row(id, position, forms)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WorldEvent;
    use crate::commands::{move_, place, turn};
    use crate::testing::{Game, Hands, cell, id, looped, made, object, placed, send, standing};
    use nvdata_testkit::plugin_file::RecordSpec;

    fn row(local: u32, base: u32, xyz: [f32; 3]) -> (FormId, ReferenceRow) {
        let (base, position) = (id(0, base), Position::new(xyz).unwrap());
        let model = (base == id(0, 7)).then(|| "meshes\\made\\up.nif".into());
        let row = ReferenceRow {
            base,
            model,
            position,
            // The angles that `placed` gives every reference.
            turn: Turn::new([0.5, 0.25, 0.125]).unwrap(),
            space: None,
        };
        (id(0, local), row)
    }

    /// The whole way, through the loop that makes the ticks.
    #[test]
    fn a_reader_gets_every_reference_and_then_those_that_moved_and_the_new_one() {
        let records = [
            object(7).sub(b"MODL", b"made\\up.nif\0"),
            placed(0x12, 9, [3.0; 3]),
            placed(0x10, 7, [1.0; 3]),
            placed(0x11, 8, [2.0; 3]),
            cell(3, None),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut sim = looped(&game, Hands::default());
        let (mut reader, first) = sim.world().subscribe::<ReferenceRow>();
        assert!(first.full);
        assert_eq!(
            first.added,
            [
                row(0x10, 7, [1.0; 3]),
                row(0x11, 8, [2.0; 3]),
                row(0x12, 9, [3.0; 3])
            ]
        );

        for (seq, local) in [(1, 0x12), (2, 0x10), (3, 0x12)] {
            #[allow(clippy::cast_precision_loss)]
            let to = [seq as f32, 0.0, 0.0];
            let reference = id(0, local);
            send(&mut sim, seq, move_::Command { reference, to }.into());
        }
        let (base, space, at) = (id(0, 7), Space::Inside(id(0, 3)), [4.0; 3]);
        send(&mut sim, 4, place::Command { base, space, at }.into());
        sim.run(1, |_| ());
        let next = sim.world().project(&mut reader);
        assert_eq!((next.full, next.removed.len()), (false, 0));
        let new = made(0);
        let row_of_new = ReferenceRow {
            space: Some(space),
            turn: Turn::NONE,
            ..row(0, 7, at).1
        };
        assert_eq!(next.added, [(new, row_of_new)]);
        // One row for each, in the order of the ids, with where it stands in the end.
        assert_eq!(
            next.changed,
            [row(0x10, 7, [2.0, 0.0, 0.0]), row(0x12, 9, [3.0, 0.0, 0.0])]
        );
        // One event for each command, in their order.
        let events = sim.world().events().since(first.events).unwrap();
        let moved: Vec<_> = events
            .map(|record| match &record.event {
                WorldEvent::Moved(moved) => (moved.reference, moved.to.xyz()[0]),
                WorldEvent::Placed(placed) => (placed.reference, placed.at.xyz()[0]),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            moved,
            [
                (id(0, 0x12), 1.0),
                (id(0, 0x10), 2.0),
                (id(0, 0x12), 3.0),
                (new, 4.0)
            ]
        );
    }

    #[test]
    fn a_person_has_a_row_without_a_model_and_moves_like_a_thing() {
        let somebody = |kind, id| standing(kind, id, 8, [1.0; 3]);
        // Who they are has a model in its record, but it is no object that lies about.
        let who = RecordSpec::new(b"NPC_", 8).sub(b"MODL", b"made\\up.nif\0");
        let records = [who, somebody(b"ACHR", 0x10), somebody(b"ACRE", 0x11)];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut sim = looped(&game, Hands::default());
        let (mut reader, first) = sim.world().subscribe::<ReferenceRow>();
        let expected = |local, xyz| {
            let (id, row) = row(local, 8, xyz);
            let turn = Turn::NONE;
            (id, ReferenceRow { turn, ..row })
        };
        assert_eq!(first.added, [0x10, 0x11].map(|id| expected(id, [1.0; 3])));
        let (reference, to) = (id(0, 0x10), [2.0; 3]);
        send(&mut sim, 1, move_::Command { reference, to }.into());
        sim.run(1, |_| ());
        let next = sim.world().project(&mut reader);
        assert_eq!(next.changed, [expected(0x10, to)]);
    }

    #[test]
    fn a_reader_is_told_of_a_turn_like_of_a_move_and_once_of_both() {
        let records = [placed(0x10, 7, [1.0; 3]), placed(0x11, 7, [2.0; 3])];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut sim = looped(&game, Hands::default());
        let (mut reader, first) = sim.world().subscribe::<ReferenceRow>();
        let turned = |local, xyz, radians| ReferenceRow {
            turn: Turn::new(radians).unwrap(),
            model: None,
            ..row(local, 7, xyz).1
        };
        let given = [0.5, 0.25, 0.125];
        assert_eq!(first.added[0].1, turned(0x10, [1.0; 3], given));
        let (reference, other, to) = (id(0, 0x10), id(0, 0x11), [0.0, 0.0, 3.0]);
        send(&mut sim, 1, turn::Command { reference, to }.into());
        let moves = move_::Command {
            reference,
            to: [4.0; 3],
        };
        send(&mut sim, 2, moves.into());
        sim.run(1, |_| ());
        let next = sim.world().project(&mut reader);
        assert_eq!(next.changed, [(reference, turned(0x10, [4.0; 3], to))]);

        // Back as the plugin has it, and one that only turns.
        for (seq, reference, to) in [(3, reference, given), (4, other, to)] {
            send(&mut sim, seq, turn::Command { reference, to }.into());
        }
        sim.run(1, |_| ());
        let next = sim.world().project(&mut reader);
        let both = [
            (reference, turned(0x10, [4.0; 3], given)),
            (other, turned(0x11, [2.0; 3], to)),
        ];
        assert_eq!(next.changed, both);
    }
}
