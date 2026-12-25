// SPDX-License-Identifier: GPL-3.0-only

//! The system that puts the rows of the values together.

use nvsim_core::{Access, Change, SimSystem, SystemId};

use crate::show::put;
use crate::stores::players::PLAYERS;
use crate::stores::values::SHOWN;
use crate::{People, ValuesRow};

/// Writes the row of the values of every player in the world. A row in which nothing changed is not written, and no
/// reader is told.
#[derive(Debug, Clone, Copy)]
pub struct ShowValues;

impl ShowValues {
    /// Its name.
    pub const ID: SystemId = SystemId("actors.show-values");
}

impl<E> SimSystem<E> for ShowValues {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        People::reads(Access::new()).reads(PLAYERS).writes(SHOWN)
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let people = People::during(change);
        let players = change.read(PLAYERS).iter();
        let there = players.filter_map(|(body, character)| Some((body, character.player()?)));
        let rows = there.filter_map(|(body, player)| {
            let row = ValuesRow::made(people, body, player)?;
            Some((body, row))
        });
        let rows = rows.collect();
        put(change, SHOWN, rows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stores::values::ValueChange;
    use crate::testing::{ANN, BOB, CID, joins, leaves, made};
    use crate::values::testing::{changes, enters, game, id};
    use crate::{ActorCommand, ActorValue, Stands};

    #[test]
    fn a_screen_gets_the_values_of_its_player_and_is_told_when_one_changes() {
        let mut game = game();
        let (mut reader, _) = game.sim.world().subscribe::<ValuesRow>();
        game.host(ActorCommand::from(enters(ANN, 70))).unwrap();
        game.host(ActorCommand::from(enters(BOB, 71))).unwrap();
        // The body of a third one is no person, so there is nothing to show.
        game.host(joins(CID, 72, [0.0; 3])).unwrap();
        let first = game.sim.world().project(&mut reader);
        let players = first.added.iter().map(|(id, row)| (*id, row.player));
        let players: Vec<_> = players.collect();
        assert_eq!(players, [(made(0), ANN), (made(1), BOB)]);
        let (_, row) = &first.added[0];
        let stands = |now, whole| Some(Stands { now, whole });
        assert_eq!(row.of(ActorValue::HEALTH), stands(50.0, 50.0));
        assert_eq!(row.of(ActorValue::GUNS), stands(20.0, 20.0));
        assert_eq!(row.of(ActorValue::DAMAGE_THRESHOLD), stands(0.0, 0.0));
        assert_eq!(row.of(ActorValue::HEAL_RATE), None);

        // Somebody is hurt whom no player plays.
        let hurts = |person| changes(person, ActorValue::HEALTH, ValueChange::Damage(12.5));
        game.host(hurts(id(0x41))).unwrap();
        assert_eq!(game.sim.world().project(&mut reader).changed, []);

        let more = changes(made(1), ActorValue::HEALTH, ValueChange::Add(10.0));
        game.host(more).unwrap();
        game.host(hurts(made(1))).unwrap();
        let told = game.sim.world().project(&mut reader);
        assert_eq!((told.added.len(), told.changed.len()), (0, 1));
        let (body, row) = &told.changed[0];
        assert_eq!(*body, made(1));
        assert_eq!(row.of(ActorValue::HEALTH), stands(47.5, 60.0));

        game.host(leaves(BOB)).unwrap();
        assert_eq!(game.sim.world().project(&mut reader).removed, [made(1)]);
        // The values stay with the character, for whoever plays it next.
        game.host(ActorCommand::from(enters(CID, 71))).unwrap();
        let back = game.sim.world().project(&mut reader);
        let (_, row) = &back.added[0];
        assert_eq!(row.player, CID);
        assert_eq!(row.of(ActorValue::HEALTH), stands(47.5, 60.0));
    }
}
