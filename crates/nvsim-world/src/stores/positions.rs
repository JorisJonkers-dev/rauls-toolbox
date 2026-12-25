// SPDX-License-Identifier: GPL-3.0-only

//! Where every placed reference stands in play.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, StoreKey};

use crate::events::{moved, placed};
use crate::forms::reference::{ReferenceForm, all, is_object};
use crate::stores::turns::set_turn;
use crate::{Position, Space, Stand, Turn, WorldEvent};

/// The position of every placed reference, of things and of people, also of those that nobody has moved. A reference that
/// has none here is not in the world.
pub const POSITIONS: StoreKey<Position> = StoreKey::new("world.positions");

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    let placed = all(start.forms()).map(|(id, form)| (id, form.position));
    start.store(POSITIONS, placed);
}

/// Makes a reference to the object `base` in `space` at X, Y and Z, says so with one event, and returns its id. A command,
/// a script and a system all place a reference with this function. From then on it is a reference like any other. Its cell
/// follows from where it stands, and there need not be one at that place. It is not turned when `at` says nothing of a
/// turn.
///
/// Every record that is not a reference itself counts as an object here. Which types of record the game can place is
/// not checked, because the simulation does not know them yet.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when no plugin has the object or it is a reference itself, when no
/// plugin has the space or it is a cell that lies in a worldspace, when X, Y and Z are no position or the angles no turn,
/// or when there is no id left. Nothing is changed then.
pub fn place_reference<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    base: FormId,
    space: Space,
    at: impl Into<Stand>,
) -> Result<FormId, Refusal> {
    let impossible = |reason| Refusal::Impossible { reason };
    if !is_object(change.forms(), base) {
        let reason = format!("there is no object with the id {base}");
        return Err(impossible(reason));
    }
    space.is_there(change.forms()).map_err(impossible)?;
    let (at, turn) = at.into().checked().map_err(impossible)?;
    let turn = turn.unwrap_or(Turn::NONE);
    let reference = change.make(ReferenceForm::made(base, at, turn, Some(space)))?;
    change.write(POSITIONS).insert(reference, at);
    let placed = placed::Event {
        reference,
        base,
        space,
        at,
        turn,
    };
    change.emit(WorldEvent::from(placed).into());
    Ok(reference)
}

/// Moves a reference to X, Y and Z, and says so with one event. Nothing else moves one in play: a command, a script and
/// a system all use this function, so all pass the same checks. It stays in its space:
/// [`send_reference`](crate::stores::spaces::send_reference) puts it into another one.
///
/// Three numbers alone move it, and it keeps its turn. A [`Stand`] with a turn does both, and that is one event. A system
/// that does so states that it writes to [`TURNS`](crate::stores::turns::TURNS) too.
///
/// A move to where the reference already stands is done and changes nothing, and nothing is said.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when the reference is not there, or when X, Y and Z are no position or
/// the angles no turn. Nothing is changed then.
pub fn move_reference<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    reference: FormId,
    to: impl Into<Stand>,
) -> Result<(), Refusal> {
    let stands = position_of(change, reference)?;
    let checked = to.into().checked();
    let (to, turn) = checked.map_err(|reason| Refusal::Impossible { reason })?;
    stand(change, reference, stands, (to, turn));
    Ok(())
}

/// Turns a reference where it stands, and says so with one event, as [`move_reference`] does. The angles are those about X,
/// Y and Z in radians. A turn that it has already changes nothing, and nothing is said.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when the reference is not there, or when the angles are no turn.
/// Nothing is changed then.
pub fn turn_reference<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    reference: FormId,
    radians: [f32; 3],
) -> Result<(), Refusal> {
    let stands = position_of(change, reference)?;
    let turn = Turn::new(radians).map_err(|error| Refusal::Impossible {
        reason: error.to_string(),
    })?;
    stand(change, reference, stands, (stands, Some(turn)));
    Ok(())
}

/// Where a reference stands, or why nothing can be done with it.
pub(crate) fn position_of<E>(
    change: &Change<'_, E>,
    reference: FormId,
) -> Result<Position, Refusal> {
    let position = change.read(POSITIONS).get(reference).copied();
    position.ok_or_else(|| not_there(reference))
}

/// Why nothing can be done with an id that is no placed reference, or one that is not in the world.
pub(crate) fn not_there(reference: FormId) -> Refusal {
    Refusal::Impossible {
        reason: format!("there is no placed reference with the id {reference}"),
    }
}

/// Lets a reference stand and be turned like this in the space where it is. Writes what differs and says it.
pub(crate) fn stand<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    reference: FormId,
    stands: Position,
    (to, turn): (Position, Option<Turn>),
) {
    let turn = turn.filter(|turn| set_turn(change, reference, *turn));
    if stands != to {
        change.write(POSITIONS).insert(reference, to);
    }
    if stands != to || turn.is_some() {
        let moved = moved::Event {
            reference,
            to,
            turn,
        };
        change.emit(WorldEvent::from(moved).into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, id, log, placed};
    use nvsim_core::{EventSeq, Origin, SystemId, Tick};

    const RULE: Origin = Origin::System(SystemId("a rule"));

    #[test]
    fn a_game_starts_with_every_reference_where_its_plugin_puts_it() {
        let game = Game::new(&[
            ("Base.esm", &[], &[placed(0x12, 1, [1.0, 2.0, 3.0])]),
            ("Mod.esp", &[], &[placed(0x11, 1, [4.0, 5.0, 6.0])]),
        ]);
        let stores = game.stores();
        let positions: Vec<_> = stores
            .get(POSITIONS)
            .iter()
            .map(|(id, position)| (id, position.xyz()))
            .collect();
        assert_eq!(
            positions,
            [
                (id(0, 0x12), [1.0, 2.0, 3.0]),
                (id(1, 0x11), [4.0, 5.0, 6.0])
            ]
        );
    }

    #[test]
    fn a_position_that_is_no_place_is_refused_and_nothing_moves() {
        let game = Game::new(&[("Base.esm", &[], &[placed(0x10, 7, [1.0, 2.0, 3.0])])]);
        let (mut stores, mut events) = (game.stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let refusal = move_reference(&mut change, id(0, 0x10), [0.0, 0.0, bad]).unwrap_err();
            let reason = refusal.to_string();
            assert!(reason.contains("is not a position"), "{reason}");
        }
        assert_eq!(stores.get(POSITIONS).changed_since(Tick(0)).changed, []);
        assert_eq!(events.end(), EventSeq(0));
    }

    #[test]
    fn a_move_to_where_it_stands_says_nothing() {
        let game = Game::new(&[("Base.esm", &[], &[placed(0x10, 7, [1.0, 0.0, 3.0])])]);
        let (mut stores, mut events) = (game.stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        // -0 is the same number as 0.
        assert_eq!(
            move_reference(&mut change, id(0, 0x10), [1.0, -0.0, 3.0]),
            Ok(())
        );
        assert_eq!(stores.get(POSITIONS).changed_since(Tick(0)).changed, []);
        assert_eq!(events.end(), EventSeq(0));
    }

    #[test]
    fn a_script_moves_with_the_same_function_and_its_own_origin() {
        let game = Game::new(&[("Base.esm", &[], &[placed(0x10, 7, [0.0; 3])])]);
        let (mut stores, mut events) = (game.stores(), log());
        let (door, lever) = (id(0, 0x10), id(0, 0x99));
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        move_reference(&mut change.for_script(lever), door, [0.0, 0.0, 5.0]).unwrap();
        let mark = stores.get(POSITIONS).mark(door).unwrap();
        assert_eq!(mark.origin, Origin::Script(lever));
        let said = events.get(EventSeq(0)).unwrap();
        assert_eq!(said.origin, Origin::Script(lever));
    }
}
