// SPDX-License-Identifier: GPL-3.0-only

//! In which space every placed reference is, and what is behind a door.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Forms, Refusal, Start, Store, StoreKey};

use crate::events::crossed;
use crate::forms::reference::find;
use crate::stores::disabled::{DISABLED, is_enabled};
use crate::stores::positions::{POSITIONS, position_of, stand};
use crate::stores::turns::{TURNS, set_turn, turn_of};
use crate::{Space, Stand, WorldEvent};

/// The space of every reference that is in another one than its plugin has it in, or than it was made in. Any other is in
/// the space that its form says: ask [`space_of`].
///
/// It stays when the reference leaves the world, because it can come back.
pub const SPACES: StoreKey<Space> = StoreKey::new("world.spaces");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(SPACES, []);
}

/// In which space a reference is now. Nothing for one of which nobody says it: see
/// [`ReferenceForm::space`](crate::forms::reference::ReferenceForm::space).
#[must_use]
pub fn space_of(forms: Forms<'_>, spaces: &Store<Space>, reference: FormId) -> Option<Space> {
    let gone = spaces.get(reference).copied();
    gone.or_else(|| find(forms, reference)?.space)
}

/// Puts a reference into a space, at X, Y and Z there, and says so with one event. Going through a door is this, for the
/// one who goes: [`behind`] says where they come out. Who may go through is not asked here.
///
/// Three numbers alone keep the turn, as in a move. When the reference is in that space already, this is
/// [`move_reference`](crate::stores::positions::move_reference). A system that calls it states that it writes to
/// [`POSITIONS`], [`TURNS`] and [`SPACES`].
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when the reference is not there, when no plugin has the space or it is
/// a cell that lies in a worldspace, or when X, Y and Z are no position or the angles no turn. Nothing is changed then.
pub fn send_reference<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    reference: FormId,
    space: Space,
    to: impl Into<Stand>,
) -> Result<(), Refusal> {
    let impossible = |reason| Refusal::Impossible { reason };
    let stands = position_of(change, reference)?;
    space.is_there(change.forms()).map_err(impossible)?;
    let (at, turn) = to.into().checked().map_err(impossible)?;
    if space_of(change.forms(), change.read(SPACES), reference) == Some(space) {
        stand(change, reference, stands, (at, turn));
        return Ok(());
    }
    let first = find(change.forms(), reference).and_then(|form| form.space);
    if first == Some(space) {
        change.write(SPACES).remove(reference);
    } else {
        change.write(SPACES).insert(reference, space);
    }
    if stands != at {
        change.write(POSITIONS).insert(reference, at);
    }
    if let Some(turn) = turn {
        set_turn(change, reference, turn);
    }
    let crossed = crossed::Event {
        reference,
        space,
        at,
        turn: turn_of(change.forms(), change.read(TURNS), reference),
    };
    change.emit(WorldEvent::from(crossed).into());
    Ok(())
}

/// What is behind a door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Behind {
    /// The door on the other side.
    pub door: FormId,
    /// The space in which that one is.
    pub space: Space,
    /// Where one comes out there, and how one is turned then.
    pub at: Stand,
}

/// What is behind a door. Nothing for a reference that leads nowhere: its record names no other side, or no plugin has the
/// one that it names, or that one is in no space. Nothing either for a door that is switched off or not in the world,
/// because nobody can go through what is not there.
///
/// The other side does not count: a door leads through also when that one is switched off or has left the world. The place
/// where one arrives is in the record of this door, and a door that is switched off on one side is a way that goes one way
/// only. That is a choice of this engine: no page that was read says what the game does then.
///
/// A system that calls it states that it reads [`POSITIONS`], [`DISABLED`] and [`SPACES`].
///
/// That a door names the one on the other side, and where and how one arrives, is `[documented]`: claim C18 of
/// `specs/world/ground-for-paths.md`. That the place counts in the space of the other door is a `[hypothesis]`.
#[must_use]
pub fn behind<E>(change: &Change<'_, E>, door: FormId) -> Option<Behind> {
    let way = find(change.forms(), door)?.door.as_deref()?;
    let is_there = change.read(POSITIONS).get(door).is_some();
    if !is_there || !is_enabled(change.read(DISABLED), door) {
        return None;
    }
    Some(Behind {
        door: way.to,
        space: space_of(change.forms(), change.read(SPACES), way.to)?,
        at: Stand::turned(way.at.xyz(), way.turn.radians()),
    })
}

#[cfg(test)]
mod tests {
    use nvsim_core::{EventSeq, Origin, Precision, Stores, SystemId, Tick};

    use super::*;
    use crate::events::moved;
    use crate::stores::disabled::enable_reference;
    use crate::testing::{Game, by_a_rule, id, leading, log, placed, small_world, standing};
    use crate::{Position, Turn};

    const RULE: Origin = Origin::System(SystemId("a rule"));
    const WORLD: u32 = 1;
    const ROOM: u32 = 3;
    /// Somebody in the worldspace.
    const BODY: u32 = 0x30;
    /// A door out of doors, which leads into the room.
    const OUT: u32 = 0x31;

    /// A worldspace with a body and a door that leads into a room.
    fn game() -> Game {
        let body = standing(*b"ACHR", BODY, 7, Stand::turned([5.0; 3], [0.0, 0.0, 1.0]));
        let way = Stand::turned([100.0, 200.0, 0.0], [0.0, 0.0, 3.0]);
        let out = leading(placed(OUT, 7, [9.0; 3]), 0x13, way);
        let near = crate::testing::cell(0x20, Some([0, 0]));
        let game = small_world(vec![(near, vec![body, out])]);
        assert_eq!(game.problems, []);
        game
    }

    fn outside() -> Space {
        Space::World(id(0, WORLD))
    }

    fn inside() -> Space {
        Space::Inside(id(0, ROOM))
    }

    /// Where somebody is, and how they are turned.
    fn is_at(stores: &Stores, reference: FormId) -> (Option<Space>, [f32; 3], [f32; 3]) {
        let forms = stores.forms();
        (
            space_of(forms, stores.get(SPACES), reference),
            stores.get(POSITIONS).get(reference).unwrap().xyz(),
            turn_of(forms, stores.get(TURNS), reference).radians(),
        )
    }

    #[test]
    fn a_door_says_where_one_comes_out_and_whoever_goes_is_there_with_one_event() {
        let (mut stores, mut events) = (game().stores(), log());
        let before = stores.digest(Precision::Exact);
        let (body, door) = (id(0, BODY), id(0, OUT));
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        let behind = behind(&change, door).unwrap();
        // The other one is the reference in the room of `small_world`.
        assert_eq!((behind.door, behind.space), (id(0, 0x13), inside()));
        send_reference(&mut change, body, behind.space, behind.at).unwrap();
        let (at, turn) = ([100.0, 200.0, 0.0], [0.0, 0.0, 3.0]);
        assert_eq!(is_at(&stores, body), (Some(inside()), at, turn));
        assert_eq!(is_at(&stores, door).0, Some(outside()));
        assert_ne!(stores.digest(Precision::Exact), before);

        // Back where they were, without a word of the turn, which they keep. Then as they were.
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        send_reference(&mut change, body, outside(), [5.0; 3]).unwrap();
        let first = Stand::turned([5.0; 3], [0.0, 0.0, 1.0]);
        send_reference(&mut change, body, outside(), first).unwrap();
        send_reference(&mut change, body, outside(), first).unwrap();
        assert_eq!(stores.digest(Precision::Exact), before);

        let crossed = |space, xyz, radians| {
            let (at, turn) = (Position::new(xyz).unwrap(), Turn::new(radians).unwrap());
            let reference = body;
            WorldEvent::Crossed(crossed::Event {
                reference,
                space,
                at,
                turn,
            })
        };
        let turned = moved::Event {
            reference: body,
            to: Position::new([5.0; 3]).unwrap(),
            turn: Some(Turn::new([0.0, 0.0, 1.0]).unwrap()),
        };
        let said = events.since(EventSeq(0)).unwrap();
        let said: Vec<_> = said.map(|record| record.event.clone()).collect();
        let expected = [
            crossed(inside(), at, turn),
            crossed(outside(), [5.0; 3], turn),
            turned.into(),
        ];
        assert_eq!(said, expected);
    }

    #[test]
    fn the_same_place_in_another_space_is_another_place() {
        let mut stores = game().stores();
        let body = id(0, BODY);
        by_a_rule(&mut stores, |change| {
            send_reference(change, body, inside(), [5.0; 3])
        });
        assert_eq!(
            is_at(&stores, body),
            (Some(inside()), [5.0; 3], [0.0, 0.0, 1.0])
        );
        assert_eq!(stores.get(POSITIONS).changed_since(Tick(0)).changed, []);
    }

    #[test]
    fn what_cannot_be_is_refused_and_nobody_goes() {
        let game = game();
        let (mut stores, mut events) = (game.stores(), log());
        let before = stores.digest(Precision::Exact);
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        let (body, room) = (id(0, BODY), inside());
        let there = Stand::from([1.0; 3]);
        let nowhere = Stand::from([f32::NAN; 3]);
        let twisted = Stand::turned([1.0; 3], [f32::INFINITY; 3]);
        for (reference, space, to, told) in [
            (id(0, 0x99), room, there, "there is no placed reference"),
            (
                body,
                Space::Inside(id(0, 0x20)),
                there,
                "there is no cell outside",
            ),
            (
                body,
                Space::World(id(0, 9)),
                there,
                "there is no worldspace",
            ),
            (body, room, nowhere, "(NaN, NaN, NaN) is not a position"),
            (body, room, twisted, "(inf, inf, inf) is not a turn"),
        ] {
            let refusal = send_reference(&mut change, reference, space, to).unwrap_err();
            assert!(refusal.to_string().starts_with(told), "{refusal}");
        }
        assert_eq!(stores.digest(Precision::Exact), before);
        assert_eq!(events.end(), EventSeq(0));
    }

    #[test]
    fn a_door_without_another_side_leads_nowhere() {
        let there = |local| placed(local, 7, [0.0; 3]);
        let records = [
            crate::testing::object(7),
            // To the id 0, to one that no plugin has, to an object, and to a door that is in no space.
            leading(there(0x10), 0, [1.0; 3]),
            leading(there(0x11), 0x99, [1.0; 3]),
            leading(there(0x12), 7, [1.0; 3]),
            leading(there(0x13), 0x10, [1.0; 3]),
            there(0x14),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        assert_eq!(game.problems, []);
        let (mut stores, mut events) = (game.stores(), log());
        let change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        for local in [0x10, 0x11, 0x12, 0x13, 0x14, 0x99, 7] {
            assert_eq!(behind(&change, id(0, local)), None, "{local:x}");
        }
    }

    #[test]
    fn a_door_that_is_off_or_gone_leads_nowhere_and_the_other_side_does_not_count() {
        let (door, other) = (id(0, OUT), id(0, 0x13));
        for (reference, leads) in [(door, false), (other, true)] {
            let (mut stores, mut events) = (game().stores(), log());
            let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            let way = behind(&change, door);
            assert!(way.is_some());
            let expected = way.filter(|_| leads);
            enable_reference(&mut change, reference, false).unwrap();
            assert_eq!(behind(&change, door), expected, "{reference} is off");
            enable_reference(&mut change, reference, true).unwrap();
            assert_eq!(behind(&change, door), way, "{reference} is on");
            change.write(POSITIONS).remove(reference);
            assert_eq!(behind(&change, door), expected, "{reference} left");
        }
    }
}
