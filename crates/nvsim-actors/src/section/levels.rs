// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of the levels of the characters.

use std::collections::BTreeMap;

use nvsim_core::{Start, Stores, Tick};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys, StableKey, Upgrade};

use crate::levels::Progress;
use crate::stores::levels::LEVELS;
use crate::stores::players::PLAYERS;

/// The level and the experience of everybody that has them, by who it is. A character that is as new is not in it.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct KeptLevels(BTreeMap<StableKey, Progress>);

impl KeptLevels {
    /// Adds everybody in the world. What sleeps is there already.
    pub(super) fn add(&mut self, stores: &Stores, keys: SessionKeys<'_>) -> Result<(), SaveError> {
        for (body, progress) in stores.get(LEVELS).iter() {
            self.0.insert(keys.to_stable(body)?, *progress);
        }
        Ok(())
    }

    /// Puts everybody into the world again whose character is there. What is left sleeps until the character is back.
    /// The characters have to be there already.
    pub(super) fn restore(&mut self, stores: &mut Stores, keys: SessionKeys<'_>) {
        self.0.retain(|key, progress| {
            let Some(body) = keys.from_stable(key) else {
                return true;
            };
            if stores.get(PLAYERS).get(body).is_none() {
                return true;
            }
            let mut store = stores.get_mut(LEVELS).at(Tick(0), &Start::ORIGIN);
            store.insert(body, *progress);
            false
        });
    }

    /// A list. An item is a body and what [`write`] writes.
    pub(super) fn write(&self, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.list(&self.0, |out, (body, progress)| {
            out.form(body)?;
            write(*progress, out);
            Ok(())
        })
    }

    pub(super) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let mut kept = Self::default();
        input.list(|input| {
            let body = input.form()?;
            if matches!(body, StableKey::Plugin(_)) {
                return Err(input.wrong(format!("{body} was not made in play and is no body")));
            }
            let progress = read(input)?;
            if kept.0.contains_key(&body) {
                return Err(input.wrong(format!("the level of {body} is there twice")));
            }
            kept.0.insert(body, progress);
            Ok(())
        })?;
        Ok(kept)
    }
}

/// Writes the level as `u32` and the experience as `u64`.
fn write(progress: Progress, out: &mut SectionWriter) {
    out.u32(progress.level);
    out.u64(progress.experience);
}

/// Reads what [`write`] wrote. What `give_experience` and `take_level` never leave in a store is refused, so a save has
/// no state that a game cannot come to.
fn read(input: &mut SectionReader<'_>) -> Result<Progress, SaveError> {
    let progress = Progress {
        level: input.u32()?,
        experience: input.u64()?,
    };
    if progress.level == 0 {
        return Err(input.wrong("a character is at level 0"));
    }
    if progress == Progress::default() {
        return Err(input.wrong("a character that is as new has an entry"));
    }
    Ok(progress)
}

/// Version 3 has the levels of the characters behind what version 2 has, and a game of version 2 had none.
pub(super) const ADD_LEVELS: Upgrade = |input, _, out| {
    // The characters, byte for byte as version 2 has them.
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
    // The values, byte for byte as version 2 has them.
    input.list_into(out, |input, out| {
        let person = input.form()?;
        out.form(&person)?;
        input.list_into(out, |input, out| {
            out.u8(input.u8()?);
            let base = input.bool()?;
            out.bool(base);
            if base {
                out.f32(input.f32()?);
            }
            out.f64(input.f64()?);
            out.f64(input.f64()?);
            Ok(())
        })?;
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
    use crate::commands::give_experience;
    use crate::testing::{BOB, Game, joins, leaves, made};
    use crate::values::testing::{enters, game as new_game};
    use crate::{ActorCommand, ActorsSection};

    /// The section of a game, as bytes.
    fn bytes(game: &Game) -> Vec<u8> {
        let save = game.save();
        let section = save.file.section(&ActorsSection::ID).unwrap();
        section.body().to_vec()
    }

    /// Gives this body this much experience, as the host.
    fn gives(body: FormId, amount: i64) -> ActorCommand {
        ActorCommand::from(give_experience::Command {
            person: body,
            amount,
        })
    }

    /// BOB has come and gone, and has experience.
    fn one() -> Game {
        let mut game = new_game();
        game.host(joins(BOB, 0x71, [2.0, 0.0, 0.0])).unwrap();
        game.host(leaves(BOB)).unwrap();
        game.host(gives(made(0), 250)).unwrap();
        game
    }

    #[test]
    fn the_levels_have_these_bytes_behind_the_values() {
        let game = new_game();
        assert_eq!(bytes(&game), [0; 12]);
        let number = |number: f32| number.to_le_bytes();
        let expected = [
            &[1, 0, 0, 0][..],               // One character.
            &[0, 0, 0, 0, 0, 0, 0, 0],       // The body is the first that was made in play.
            &[0x71, 0, 0, 0, 0, 0, 0, 0, 0], // Its character, which nobody plays,
            &number(2.0),                    // and where it left,
            &number(0.0),                    //
            &number(0.0),                    //
            &[100, 0, 0, 0],                 // and looked.
            &[0; 4],                         // Nobody has another value than their record says.
            &[1, 0, 0, 0],                   // One character has a level,
            &[0, 0, 0, 0, 0, 0, 0, 0],       // this body,
            &[1, 0, 0, 0],                   // at level 1,
            &[250, 0, 0, 0, 0, 0, 0, 0],     // with 250 experience.
        ];
        assert_eq!(bytes(&one()), expected.concat());
    }

    /// A game that is saved and loaded in the middle has the levels it had.
    #[test]
    fn everybody_has_the_level_from_before_the_save() {
        let mut game = one();
        let mut again = new_game();
        again.load(&game.save());
        assert_eq!(again.hash(), game.hash());
        assert_eq!(bytes(&again), bytes(&game));
        assert_eq!(
            again.stores().get(LEVELS).get(made(0)),
            Some(&Progress {
                level: 1,
                experience: 250
            })
        );
        // The character comes back with its experience, in both games.
        for game in [&mut game, &mut again] {
            game.host(ActorCommand::from(enters(BOB, 0x71))).unwrap();
        }
        assert_eq!(again.hash(), game.hash());
        assert_eq!(
            again.stores().get(LEVELS).get(made(0)),
            Some(&Progress {
                level: 1,
                experience: 250
            })
        );
    }

    /// Version 2 has no levels, and version 1 no values either. Both load, and the bytes come out as they are now.
    /// BOB is still in the world, so that the upgrade copies a character with a player and all its fields.
    #[test]
    fn a_save_from_before_the_levels_loads() {
        let mut game = new_game();
        game.host(joins(BOB, 0x71, [2.0, 0.0, 0.0])).unwrap();
        let now = bytes(&game);
        for (version, cut) in [(2, 4), (1, 8)] {
            let (before, tail) = now.split_at(now.len() - cut);
            assert_eq!(tail, &[0; 8][..cut]);
            let mut save = game.save();
            let section = Section::new(ActorsSection::ID, version, before.to_vec());
            save.file.insert(section);
            let mut again = new_game();
            again.load(&save);
            assert_eq!(again.hash(), game.hash(), "version {version}");
            assert_eq!(bytes(&again), now, "version {version}");
        }
    }

    #[test]
    fn levels_that_no_game_leaves_are_refused() {
        let game = new_game();
        let body = |number: u8| vec![0, 0, 0, 0, number, 0, 0, 0];
        let kept = |level: u32, experience: u64| {
            [&level.to_le_bytes()[..], &experience.to_le_bytes()].concat()
        };
        let item = |number: u8, level: u32, experience: u64| {
            [&body(number)[..], &kept(level, experience)].concat()
        };
        let read = |items: &[Vec<u8>]| {
            let count = u32::try_from(items.len()).unwrap().to_le_bytes();
            // No characters, no values, then the levels.
            game.read([&[0; 8][..], &count, &items.concat()].concat())
        };
        assert!(read(&[item(1, 2, 250)]).is_ok());
        for (bad, told) in [
            (item(1, 0, 250), "a character is at level 0"),
            (item(1, 1, 0), "a character that is as new has an entry"),
            (
                item(1, 2, 250),
                "the level of made in play:000001 is there twice",
            ),
        ] {
            let error = read(&[item(1, 2, 250), bad]).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
        // A body that a plugin has is no character.
        let plugin = b"\x01\0\0\0\x08\0\0\0Base.esm\x10\0\0\0";
        let error = read(&[[&plugin[..], &kept(2, 250)].concat()]).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Base.esm:000010 was not made in play and is no body"),
            "{error}"
        );
    }
}
