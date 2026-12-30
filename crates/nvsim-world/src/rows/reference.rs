// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a placed reference.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{FormKind, Forms, Projection, StoreId, StoreKey, Stores};

use crate::forms::reference::find;
use crate::forms::size::size_of;
use crate::forms::{object, person};
use crate::stores::disabled::{DISABLED, is_enabled};
use crate::stores::positions::POSITIONS;
use crate::stores::spaces::{SPACES, space_of};
use crate::stores::turns::{TURNS, turn_of};
use crate::{Position, Size, Space, Turn};

/// A placed reference, for whoever shows or follows it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceRow {
    /// The base object: what kind of thing it is.
    pub base: FormId,
    /// The file with the model of the base object, by its path in the game. A reference without one is seen as nothing, so
    /// one that is switched off has none, and whoever shows models needs no other rule for it.
    /// That the game does the same is a `[hypothesis]`. A person and a creature have none here: they are put together from
    /// parts, which this domain does not read.
    pub model: Option<Arc<str>>,
    /// Where it stands.
    pub position: Position,
    /// How it is turned.
    pub turn: Turn,
    /// How large it is. For whoever draws a person that is not all: how tall somebody is stands in the record of who they are
    /// too, which this domain does not read.
    pub size: Size,
    /// What its position counts in. Nothing for one of which nobody says it: see
    /// [`ReferenceForm::space`](crate::forms::reference::ReferenceForm::space).
    pub space: Option<Space>,
    /// Whether it is switched off: see [`DISABLED`].
    pub is_disabled: bool,
}

/// Why nothing is seen of a placed reference that is switched on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unseen {
    /// No plugin has its base object.
    NoObject,
    /// Its base object is of a type of which nobody here reads what it looks like. Some of these have nothing to look at, such as
    /// a sound.
    NotRead(FormKind),
    /// Its base object is of a type whose model is read, and has none or a symbol for the editor.
    NoModel(FormKind),
    /// It is a person or a creature, which another domain puts together from parts.
    Somebody,
    /// It is a tree, which another domain reads: its file is no model like the others.
    Tree,
}

/// The type of the record of a tree.
const TREE: FormKind = FormKind::new(*b"TREE");

impl ReferenceRow {
    /// Why it has no [`model`](Self::model). Nothing for one that has a model, and for one that is switched off.
    #[must_use]
    pub fn unseen(&self, forms: Forms<'_>) -> Option<Unseen> {
        if self.model.is_some() || self.is_disabled {
            return None;
        }
        Some(match forms.record_kind(self.base) {
            None => Unseen::NoObject,
            Some(kind) if person::is_somebody(kind) => Unseen::Somebody,
            Some(TREE) => Unseen::Tree,
            Some(kind) if object::is_read(kind) => Unseen::NoModel(kind),
            Some(kind) => Unseen::NotRead(kind),
        })
    }
}

impl Projection for ReferenceRow {
    type Value = Position;
    type Row = Self;
    const STORE: StoreKey<Position> = POSITIONS;
    const BESIDE: &'static [StoreId] = &[TURNS.id(), DISABLED.id(), SPACES.id()];

    /// The row of a reference that is switched on and of which play changed nothing but the place.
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
            size: size_of(forms, id),
            is_disabled: false,
        }
    }

    fn row_beside(id: FormId, position: &Position, stores: &Stores) -> Self {
        let forms = stores.forms();
        let row = Self::row(id, position, forms);
        let is_disabled = !is_enabled(stores.get(DISABLED), id);
        Self {
            model: row.model.filter(|_| !is_disabled),
            turn: turn_of(forms, stores.get(TURNS), id),
            space: space_of(forms, stores.get(SPACES), id),
            is_disabled,
            ..row
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WorldEvent;
    use crate::commands::{enable, move_, place, turn};
    use crate::testing::{
        Game, Hands, cell, id, looped, made, object, placed, send, send_to, sized, small_world,
        standing, switched_off, with_parent,
    };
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
            size: Size::ONE,
            space: None,
            is_disabled: false,
        };
        (id(0, local), row)
    }

    /// The whole way, through the loop that makes the ticks.
    #[test]
    fn a_reader_gets_every_reference_and_then_those_that_moved_and_the_new_one() {
        let records = [
            object(7).sub(b"MODL", b"made\\up.nif\0"),
            sized(placed(0x12, 9, [3.0; 3]), 2.5),
            placed(0x10, 7, [1.0; 3]),
            placed(0x11, 8, [2.0; 3]),
            cell(3, None),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let large = |local, base, xyz| {
            let (id, row) = row(local, base, xyz);
            let size = Size::new(2.5).unwrap();
            (id, ReferenceRow { size, ..row })
        };
        let mut sim = looped(&game, Hands::default());
        let (mut reader, first) = sim.world().subscribe::<ReferenceRow>();
        assert!(first.full);
        assert_eq!(
            first.added,
            [
                row(0x10, 7, [1.0; 3]),
                row(0x11, 8, [2.0; 3]),
                large(0x12, 9, [3.0; 3])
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
            [
                row(0x10, 7, [2.0, 0.0, 0.0]),
                large(0x12, 9, [3.0, 0.0, 0.0])
            ]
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
        let somebody = |kind: &[u8; 4], id| sized(standing(*kind, id, 8, [1.0; 3]), 1.5);
        // Who they are has a model in its record, but it is no object that lies about.
        let who = RecordSpec::new(b"NPC_", 8).sub(b"MODL", b"made\\up.nif\0");
        let records = [who, somebody(b"ACHR", 0x10), somebody(b"ACRE", 0x11)];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut sim = looped(&game, Hands::default());
        let (mut reader, first) = sim.world().subscribe::<ReferenceRow>();
        let expected = |local, xyz| {
            let (id, row) = row(local, 8, xyz);
            let (turn, size) = (Turn::NONE, Size::new(1.5).unwrap());
            (id, ReferenceRow { turn, size, ..row })
        };
        assert_eq!(first.added, [0x10, 0x11].map(|id| expected(id, [1.0; 3])));
        let (reference, to) = (id(0, 0x10), [2.0; 3]);
        send(&mut sim, 1, move_::Command { reference, to }.into());
        sim.run(1, |_| ());
        let next = sim.world().project(&mut reader);
        assert_eq!(next.changed, [expected(0x10, to)]);
    }

    #[test]
    fn a_thing_of_which_nothing_is_seen_says_why() {
        let with = |kind, local| RecordSpec::new(kind, local).sub(b"MODL", b"made\\up.nif\0");
        let there = |local, base| placed(local, base, [1.0; 3]);
        let records = [
            with(b"STAT", 1),
            object(2),
            object(3).sub(b"MODL", b"marker_made.nif\0"),
            with(b"TREE", 4),
            RecordSpec::new(b"SOUN", 5),
            // Its path has no end, so it is no form, and the start tells it.
            RecordSpec::new(b"WEAP", 6).sub(b"MODL", b"made\\up.nif"),
            with(b"NPC_", 7),
            with(b"CREA", 8),
            there(0x11, 1),
            there(0x12, 2),
            there(0x13, 3),
            there(0x14, 4),
            there(0x15, 5),
            there(0x16, 6),
            standing(*b"ACHR", 0x17, 7, [1.0; 3]),
            standing(*b"ACRE", 0x18, 8, [1.0; 3]),
            there(0x19, 0x99),
            switched_off(there(0x1a, 4)),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let sim = looped(&game, Hands::default());
        let (_, all) = sim.world().subscribe::<ReferenceRow>();
        let forms = sim.world().stores().forms();
        let why: std::collections::BTreeMap<_, _> = all
            .added
            .iter()
            .map(|(thing, row)| (*thing, row.unseen(forms)))
            .collect();
        let kind = |name: &[u8; 4]| FormKind::new(*name);
        let expected = [
            (0x11, None),
            (0x12, Some(Unseen::NoModel(kind(b"STAT")))),
            (0x13, Some(Unseen::NoModel(kind(b"STAT")))),
            (0x14, Some(Unseen::Tree)),
            (0x15, Some(Unseen::NotRead(kind(b"SOUN")))),
            (0x16, Some(Unseen::NoModel(kind(b"WEAP")))),
            (0x17, Some(Unseen::Somebody)),
            (0x18, Some(Unseen::Somebody)),
            (0x19, Some(Unseen::NoObject)),
            (0x1a, None),
        ];
        let expected = expected.map(|(local, why)| (id(0, local), why));
        assert_eq!(why, expected.into());
    }

    #[test]
    fn a_reader_is_told_of_what_is_switched_off_and_gets_no_model_of_it() {
        let there = |local| placed(local, 7, [1.0; 3]);
        let lamp = object(7).sub(b"MODL", b"made\\up.nif\0");
        let follows = with_parent(there(0x11), 0x10, false);
        let records = [lamp, there(0x10), follows, switched_off(there(0x12))];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut sim = looped(&game, Hands::default());
        let (mut reader, first) = sim.world().subscribe::<ReferenceRow>();
        let on = |local| row(local, 7, [1.0; 3]);
        let off = |local| {
            let (id, row) = on(local);
            let (model, is_disabled) = (None, true);
            let row = ReferenceRow {
                model,
                is_disabled,
                ..row
            };
            (id, row)
        };
        assert_eq!(first.added, [on(0x10), on(0x11), off(0x12)]);
        for (seq, local, on) in [(1, 0x10, false), (2, 0x12, true)] {
            let reference = id(0, local);
            send(&mut sim, seq, enable::Command { reference, on }.into());
        }
        sim.run(1, |_| ());
        let next = sim.world().project(&mut reader);
        assert_eq!(next.changed, [off(0x10), off(0x11), on(0x12)]);
        assert!(next.added.is_empty() && next.removed.is_empty());
    }

    #[test]
    fn a_row_says_the_space_in_which_a_reference_is_now() {
        let mut stores = small_world(Vec::new()).stores();
        let [outside, inside] = [Space::World(id(0, 1)), Space::Inside(id(0, 3))];
        let reference = id(0, 0x12);
        let row = |stores: &Stores| {
            let position = stores.get(POSITIONS).get(reference).unwrap();
            ReferenceRow::row_beside(reference, position, stores)
        };
        let before = row(&stores);
        assert_eq!(before.space, Some(outside));
        // It stands where it stood, in another space.
        send_to(&mut stores, reference, inside, before.position.xyz());
        let space = Some(inside);
        assert_eq!(row(&stores), ReferenceRow { space, ..before });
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
