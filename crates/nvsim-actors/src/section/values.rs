// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of the values of people.

use std::collections::BTreeMap;

use nvsim_core::{Start, Stores, Tick};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys, StableKey, Upgrade};

use crate::forms::person::{has_field, record_of};
use crate::stores::players::PLAYERS;
use crate::stores::values::{Alteration, Altered, SHOWN, VALUES};
use crate::{ActorValue, Character, People, ValuesRow};

/// What was changed in the values of everybody, by who it is. Whoever is as their record says is not in it.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct KeptValues(BTreeMap<StableKey, BTreeMap<ActorValue, Alteration>>);

impl KeptValues {
    /// Adds everybody in the world. What sleeps is there already.
    pub(super) fn add(&mut self, stores: &Stores, keys: SessionKeys<'_>) -> Result<(), SaveError> {
        for (person, altered) in stores.get(VALUES).iter() {
            self.0
                .insert(keys.to_stable(person)?, altered.values.clone());
        }
        Ok(())
    }

    /// Puts everybody into the world again whom the plugins have, and shows the values of the players. What is left sleeps
    /// until they are back. The players have to be there already.
    pub(super) fn restore(&mut self, stores: &mut Stores, keys: SessionKeys<'_>) {
        self.0.retain(|key, values| {
            let person = keys.from_stable(key);
            let person = person.filter(|person| record_of(stores.forms(), *person).is_some());
            let Some(person) = person else { return true };
            let player = stores.get(PLAYERS).get(person);
            let altered = Altered {
                player: player.and_then(Character::player),
                values: std::mem::take(values),
            };
            let mut store = stores.get_mut(VALUES).at(Tick(0), &Start::ORIGIN);
            store.insert(person, altered);
            false
        });
        let people = People::of(stores);
        let players = stores.get(PLAYERS).iter();
        let there = players.filter_map(|(body, character)| Some((body, character.player()?)));
        let rows: Vec<_> = there
            .filter_map(|(body, player)| Some((body, ValuesRow::made(people, body, player)?)))
            .collect();
        let mut shown = stores.get_mut(SHOWN).at(Tick(0), &Start::ORIGIN);
        for (body, row) in rows {
            shown.insert(body, row);
        }
    }

    /// A list. An item is a person and what [`write`] writes.
    pub(super) fn write(&self, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.list(&self.0, |out, (person, values)| {
            out.form(person)?;
            write(values, out)
        })
    }

    pub(super) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let mut kept = Self::default();
        input.list(|input| {
            let person = input.form()?;
            let values = read(input)?;
            if kept.0.contains_key(&person) {
                return Err(input.wrong(format!("the values of {person} are there twice")));
            }
            kept.0.insert(person, values);
            Ok(())
        })?;
        Ok(kept)
    }
}

/// Writes what was changed in the values of one person as a list. An item is the value as `u8`, whether a base was set as
/// `bool` with the base as `f32`, and what was added and the damage as `f64`.
pub(crate) fn write(
    values: &BTreeMap<ActorValue, Alteration>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    out.list(values, |out, (value, alteration)| {
        out.u8(value.code());
        out.bool(alteration.base.is_some());
        if let Some(base) = alteration.base {
            out.f32(base);
        }
        out.f64(alteration.added);
        out.f64(alteration.damage);
        Ok(())
    })
}

/// Reads what [`write`] wrote. What `change_value` never leaves in a store is refused, so a save has no state that a game
/// cannot come to.
pub(crate) fn read(
    input: &mut SectionReader<'_>,
) -> Result<BTreeMap<ActorValue, Alteration>, SaveError> {
    let mut values = BTreeMap::new();
    input.list(|input| {
        let value = ActorValue::new(input.u8()?).map_err(|error| input.wrong(error.to_string()))?;
        let base = input.bool()?.then(|| input.f32()).transpose()?;
        if base.is_some() && !has_field(value) {
            return Err(input.wrong(format!("nobody can set the base of {value}")));
        }
        // Adding 0 makes 0 of -0.
        let alteration = Alteration {
            base: base.map(|base| base + 0.0),
            added: input.f64()? + 0.0,
            damage: input.f64()? + 0.0,
        };
        let Alteration { added, damage, .. } = alteration;
        let base = base.unwrap_or_default();
        if !(base.is_finite() && added.is_finite() && damage.is_finite() && damage >= 0.0) {
            let sum = format!("{base} and {added} without {damage}");
            return Err(input.wrong(format!("{sum} is no number for {value}")));
        }
        if alteration == Alteration::default() {
            return Err(input.wrong(format!("nothing was changed in {value}")));
        }
        if values.insert(value, alteration).is_some() {
            return Err(input.wrong(format!("{value} is there twice")));
        }
        Ok(())
    })?;
    if values.is_empty() {
        return Err(input.wrong("nothing was changed in the values of somebody"));
    }
    Ok(values)
}

/// Version 2 has the values of people behind what version 1 has, and a game of version 1 changed none.
pub(super) const ADD_VALUES: Upgrade = |input, _, out| {
    input.list_into(out, |input, out| {
        let body = input.form()?;
        out.form(&body)?;
        out.u64(input.u64()?);
        let plays = input.bool()?;
        out.bool(plays);
        if plays {
            // The player. Behind the place comes whether the body stands, the walk, the look, the jump and the tick.
            out.u16(input.u16()?);
        }
        for _ in 0..3 {
            out.f32(input.f32()?);
        }
        if plays {
            out.bool(input.bool()?);
            out.u16(input.u16()?);
        }
        out.u32(input.u32()?);
        if plays {
            out.bool(input.bool()?);
            out.u64(input.u64()?);
        }
        Ok(())
    })?;
    out.u32(0);
    Ok(())
};

#[cfg(test)]
mod tests {
    use nvdata_resolve::FormId;
    use nvsim_save::{SaveSection as _, Section};

    use super::*;
    use crate::stores::values::{ValueChange, change_value};
    use crate::testing::{ANN, BOB, CID, Game, id, leaves, made};
    use crate::values::testing::{
        Figure, HUMAN, World, changes, enters, game as new_game, people, placed,
    };
    use crate::{ActorCommand, ActorsSection};

    /// The section of a game, as bytes.
    fn bytes(game: &Game) -> Vec<u8> {
        let save = game.save();
        let section = save.file.section(&ActorsSection::ID).unwrap();
        section.body().to_vec()
    }

    /// ANN plays, and BOB has left.
    fn two() -> Game {
        let mut game = new_game();
        for (player, character) in [(ANN, 70), (BOB, 71)] {
            let enters = ActorCommand::from(enters(player, character));
            game.host(enters).unwrap();
        }
        game.host(leaves(BOB)).unwrap();
        game
    }

    fn health(game: &Game, person: FormId) -> Option<f32> {
        let people = People::of(game.stores());
        people.now(person, ActorValue::HEALTH).ok()
    }

    #[test]
    fn the_values_have_these_bytes_behind_the_characters() {
        let mut game = new_game();
        assert_eq!(bytes(&game), [0; 12]);
        for (value, what) in [
            (ActorValue::GUNS, ValueChange::SetBase(40.0)),
            (ActorValue::GUNS, ValueChange::Add(-0.5)),
            (ActorValue::HEALTH, ValueChange::Damage(3.0)),
        ] {
            game.host(changes(id(0, 0x41), value, what)).unwrap();
        }
        let expected = [
            &[0; 4][..],                     // No character.
            &[1, 0, 0, 0],                   // One person,
            b"\x01\0\0\0\x08\0\0\0Base.esm", // of this plugin,
            &[0x41, 0, 0, 0],                // with this number,
            &[2, 0, 0, 0],                   // and two values:
            &[16, 0],                        // health, with the base of the record,
            &0.0_f64.to_le_bytes(),          // nothing added,
            &3.0_f64.to_le_bytes(),          // and this damage,
            &[41, 1],                        // and Guns, with a base of its own,
            &40.0_f32.to_le_bytes(),         //
            &(-0.5_f64).to_le_bytes(),       // something taken off,
            &0.0_f64.to_le_bytes(),          // and no damage.
            &[0; 4],                         // Nobody has a level or experience.
        ];
        assert_eq!(bytes(&game), expected.concat());
    }

    #[test]
    fn everybody_has_the_values_from_before_the_save() {
        let mut game = two();
        for (person, damage) in [(made(0), 1.0), (made(1), 2.0), (id(0, 0x41), 3.0)] {
            let hurts = ValueChange::Damage(damage);
            game.host(changes(person, ActorValue::HEALTH, hurts))
                .unwrap();
        }
        let mut again = new_game();
        again.load(&game.save());
        assert_eq!(again.hash(), game.hash());
        assert_eq!(bytes(&again), bytes(&game));
        let all = [made(0), made(1), id(0, 0x41), id(0, 0x42)];
        let expected = [49.0, 48.0, 47.0, 50.0].map(Some);
        assert_eq!(all.map(|person| health(&again, person)), expected);
        for game in [&mut game, &mut again] {
            game.host(ActorCommand::from(enters(BOB, 71))).unwrap();
        }
        assert_eq!(again.hash(), game.hash());
    }

    /// Version 1 has the characters alone; the values and the levels are empty lists behind them.
    #[test]
    fn a_save_from_before_the_values_loads() {
        let mut game = two();
        game.host(ActorCommand::from(enters(CID, 72))).unwrap();
        let mut save = game.save();
        let now = bytes(&game);
        let (before, tail) = now.split_at(now.len() - 8);
        assert_eq!(tail, [0; 8]);
        let section = Section::new(ActorsSection::ID, 1, before.to_vec());
        save.file.insert(section);
        let mut again = new_game();
        again.load(&save);
        assert_eq!(again.hash(), game.hash());
        assert_eq!(bytes(&again), now);
    }

    /// The plugin that places somebody is gone, and so is the one that has the record of the body of a player.
    #[test]
    fn who_is_in_no_plugin_any_more_loses_nothing() {
        let base = people();
        let human = [Figure::new(0x60).record()];
        let mut other = Figure::new(0x0100_0050);
        other.health = 80;
        let other = [other.record(), placed(0x0100_0051, 0x0100_0050)];
        let whole = [
            ("Base.esm", &[][..], &base[..]),
            ("Human.esp", &[][..], &human[..]),
            ("Other.esp", &["Base.esm"][..], &other[..]),
        ];
        let mut enters = enters(BOB, 71);
        enters.base = id(1, 0x60);
        let enters = ActorCommand::from(enters);
        let mut game = Game::of(&whole);
        game.host(enters.clone()).unwrap();
        let hurts = ValueChange::Damage(3.0);
        for person in [made(0), id(2, 0x51)] {
            let hurts = changes(person, ActorValue::HEALTH, hurts);
            game.host(hurts).unwrap();
        }

        let mut without = Game::of(&whole[..1]);
        without.load(&game.save());
        assert!(without.stores().get(VALUES).is_empty());
        without.tick();

        let mut back = Game::of(&whole);
        back.load(&without.save());
        assert_eq!(health(&back, id(2, 0x51)), Some(77.0));
        assert_eq!(health(&back, made(0)), Some(47.0));
        assert_eq!(back.host(enters), Ok(None));
        let altered = back.stores().get(VALUES).get(made(0)).unwrap();
        assert_eq!(altered.player, Some(BOB));
    }

    #[test]
    fn values_that_no_game_leaves_are_refused() {
        let game = new_game();
        let value = |code: u8, base: Option<f32>, added: f64, damage: f64| {
            let base = base.map_or(vec![0], |base| [&[1][..], &base.to_le_bytes()].concat());
            let sums = [added, damage].map(f64::to_le_bytes);
            [&[code][..], &base, &sums.concat()].concat()
        };
        let person = |number: u8, values: &[Vec<u8>]| {
            let count = u8::try_from(values.len()).unwrap();
            let head = [0, 0, 0, 0, number, 0, 0, 0, count, 0, 0, 0];
            [&head[..], &values.concat()].concat()
        };
        let hurt = || value(16, None, 0.0, 3.0);
        let read = |people: &[Vec<u8>]| {
            let count = u32::try_from(people.len()).unwrap().to_le_bytes();
            game.read([&[0; 4][..], &count, &people.concat(), &[0; 4]].concat())
        };
        let good = [person(1, &[hurt(), value(41, Some(-1.0), -2.0, 0.0)])];
        assert!(read(&good).is_ok());
        let no_number = "is no number for Health";
        for (values, told) in [
            (vec![], "nothing was changed in the values of somebody"),
            (vec![hurt(), hurt()], "Health is there twice"),
            (vec![value(77, None, 0.0, 1.0)], "no actor value 77"),
            (
                vec![value(14, Some(5.0), 0.0, 0.0)],
                "nobody can set the base of Critical Chance",
            ),
            (
                vec![value(16, None, -0.0, 0.0)],
                "nothing was changed in Health",
            ),
            (vec![value(16, None, 0.0, -1.0)], no_number),
            (vec![value(16, None, f64::NAN, 0.0)], no_number),
            (vec![value(16, None, 0.0, f64::INFINITY)], no_number),
            (vec![value(16, Some(f32::NAN), 0.0, 1.0)], no_number),
        ] {
            let bad = person(2, &values);
            let error = read(&[&good[..], &[bad]].concat()).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
        let twice = read(&[&good[..], &good].concat()).unwrap_err().to_string();
        let expected = "the values of made in play:000001 are there twice";
        assert!(twice.contains(expected), "{twice}");
    }

    /// What the README says of 3,000 people.
    #[test]
    fn people_whom_nobody_touched_cost_nothing_and_the_others_30_bytes() {
        const FIRST: u32 = 0x1000;
        let crowd = || FIRST..FIRST + 3000;
        let mut records = people();
        records.extend(crowd().map(|local| placed(local, HUMAN)));
        let mut world = World::of(&records);
        let size = |world: &World| {
            let game = new_game();
            let mut section = ActorsSection::default();
            section.values.add(&world.stores, game.keys()).unwrap();
            let mut file = game.save().file;
            file.put::<ActorsSection>(&section, &game.keys()).unwrap();
            file.section(&ActorsSection::ID).unwrap().body().len()
        };
        assert!(record_of(world.stores.forms(), id(0, FIRST + 2999)).is_some());
        assert_eq!((world.stores.get(VALUES).len(), size(&world)), (0, 12));
        world.tick(|change| {
            for person in crowd().map(|local| id(0, local)) {
                let hurts = ValueChange::Damage(1.0);
                change_value(change, person, ActorValue::HEALTH, hurts, None).unwrap();
            }
        });
        // The name of the plugin is there once.
        assert_eq!(size(&world), 12 + 12 + 3000 * 30);
    }
}
