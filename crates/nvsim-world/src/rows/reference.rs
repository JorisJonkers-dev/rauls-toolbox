// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a placed reference.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::forms::object;
use crate::forms::reference::ReferenceForm;
use crate::stores::positions::POSITIONS;
use crate::{Position, Space};

/// A placed reference, for whoever shows or follows it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceRow {
    /// The base object: what kind of thing it is.
    pub base: FormId,
    /// The file with the model of the base object, by its path in the game. A reference without one is seen as nothing.
    /// That the game does the same is a `[hypothesis]`.
    pub model: Option<Arc<str>>,
    /// Where it stands.
    pub position: Position,
    /// What its position counts in. Nothing for one of which nobody says it: see [`ReferenceForm::space`].
    pub space: Option<Space>,
}

impl Projection for ReferenceRow {
    type Value = Position;
    type Row = Self;
    const STORE: StoreKey<Position> = POSITIONS;

    /// # Panics
    ///
    /// Panics when something has a position and is no reference. Every function that writes to [`POSITIONS`] keeps to
    /// that, so it is a fault in the code of this crate.
    fn row(id: FormId, position: &Position, forms: Forms<'_>) -> Self {
        let form = forms.get::<ReferenceForm>(id);
        let form = form.expect("what has a position is a reference");
        let base = form.base;
        Self {
            space: form.space,
            base,
            model: object::model(forms, base),
            position: *position,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WorldEvent;
    use crate::commands::{move_, place};
    use crate::testing::{Game, Hands, cell, id, looped, made, object, placed, send};

    fn row(local: u32, base: u32, xyz: [f32; 3]) -> (FormId, ReferenceRow) {
        let (base, position) = (id(0, base), Position::new(xyz).unwrap());
        let model = (base == id(0, 7)).then(|| "meshes\\made\\up.nif".into());
        let row = ReferenceRow {
            base,
            model,
            position,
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
}
