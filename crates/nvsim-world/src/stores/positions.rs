// SPDX-License-Identifier: GPL-3.0-only

//! Where every placed reference stands in play.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, StoreKey};

use crate::events::{moved, placed};
use crate::forms::reference::{ReferenceForm, is_object};
use crate::{Position, Space, WorldEvent};

/// The position of every placed reference, also of those that nobody has moved. A reference that has none here is not
/// in the world.
pub const POSITIONS: StoreKey<Position> = StoreKey::new("world.positions");

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    let forms = start.forms();
    let placed = forms.ids_of::<ReferenceForm>().filter_map(|id| {
        let form = forms.get::<ReferenceForm>(id)?;
        Some((id, form.position))
    });
    start.store(POSITIONS, placed);
}

/// Makes a reference to the object `base` in `space` at X, Y and Z, says so with one event, and returns its id. A command,
/// a script and a system all place a reference with this function. From then on it is a reference like any other, and it
/// stays in that space. Its cell follows from where it stands. There need not be a cell at that place.
///
/// Every record that is not a reference itself counts as an object here. Which types of record the game can place is
/// not checked, because the simulation does not know them yet.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when no plugin has the object or it is a reference itself, when no
/// plugin has the space or it is a cell that lies in a worldspace, when X, Y and Z are no position, or when there is no id
/// left. Nothing is changed then.
pub fn place_reference<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    base: FormId,
    space: Space,
    xyz: [f32; 3],
) -> Result<FormId, Refusal> {
    let impossible = |reason| Refusal::Impossible { reason };
    if !is_object(change.forms(), base) {
        let reason = format!("there is no object with the id {base}");
        return Err(impossible(reason));
    }
    space.is_there(change.forms()).map_err(impossible)?;
    let at = Position::new(xyz).map_err(|error| impossible(error.to_string()))?;
    let form = ReferenceForm {
        base,
        position: at,
        space: Some(space),
    };
    let reference = change.make(form)?;
    change.write(POSITIONS).insert(reference, at);
    let placed = placed::Event {
        reference,
        base,
        space,
        at,
    };
    change.emit(WorldEvent::from(placed).into());
    Ok(reference)
}

/// Moves a reference to X, Y and Z, and says so with one event. Nothing else moves one in play: a command, a script and
/// a system all use this function, so all pass the same checks.
///
/// A move to where the reference already stands is done and changes nothing, and nothing is said.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when the reference is not there, or when X, Y and Z are no position.
/// Nothing is changed then.
pub fn move_reference<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    reference: FormId,
    xyz: [f32; 3],
) -> Result<(), Refusal> {
    let impossible = |reason| Refusal::Impossible { reason };
    let Some(stands) = change.read(POSITIONS).get(reference).copied() else {
        let reason = format!("there is no placed reference with the id {reference}");
        return Err(impossible(reason));
    };
    let to = Position::new(xyz).map_err(|error| impossible(error.to_string()))?;
    if stands != to {
        change.write(POSITIONS).insert(reference, to);
        change.emit(WorldEvent::from(moved::Event { reference, to }).into());
    }
    Ok(())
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
