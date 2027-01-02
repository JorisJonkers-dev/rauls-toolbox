// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

pub(crate) mod levels;
pub(crate) mod values;

use std::collections::{BTreeMap, BTreeSet};

use nvsim_core::{DomainSection, PeerId, Start, Stores, Tick};
use nvsim_save::{
    Damage, Part, SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys,
    StableKey, Upgrade,
};
use nvsim_world::Position;
use nvsim_world::forms::reference::ReferenceForm;
use nvsim_world::stores::positions::POSITIONS;

use self::levels::KeptLevels;
use self::values::KeptValues;
use crate::character::{read_position, write_position};
use crate::rows::person::PersonRow;
use crate::stores::persons::PERSONS;
use crate::stores::players::{PLAYERS, place_of};
use crate::stores::wishes::{Asked, WISHES};
use crate::{Character, CharacterId, CharacterState};

/// The section `actors`: every character of a player, by its body, what those want who play, what was changed in the
/// values of everybody, and the level and the experience of every character. That the body is a reference is in the
/// section `world`.
///
/// It is a copy, so it can be written while the game goes on. The bodies are in the order of their numbers, so the same
/// state gives the same bytes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActorsSection {
    characters: BTreeMap<StableKey, Kept>,
    values: KeptValues,
    levels: KeptLevels,
}

impl ActorsSection {
    /// Checks that everybody said what they want before the game was saved. `last` is the last tick that was made then.
    /// The section does not have it, so whoever loads a save asks this before anything is restored.
    ///
    /// # Errors
    ///
    /// Returns [`SaveError::Damaged`] when somebody did it later.
    pub fn check(&self, last: Tick) -> Result<(), SaveError> {
        let there = self
            .characters
            .values()
            .filter_map(|kept| kept.there.as_ref());
        let latest = there.map(|there| there.asked.at).max();
        let Some(Tick(late)) = latest.filter(|at| *at > last) else {
            return Ok(());
        };
        let problem = format!(
            "somebody wants something in the tick {late}, and the save is of the tick {}",
            last.0
        );
        Err(SaveError::Damaged {
            part: Part::Section(Self::ID),
            damage: Damage::Value { at: 0, problem },
        })
    }
}

/// A character, and what is known of its body when it is played.
#[derive(Debug, Clone, PartialEq)]
struct Kept {
    character: Character,
    there: Option<There>,
}

/// A body in the world.
#[derive(Debug, Clone, PartialEq)]
struct There {
    at: Position,
    /// What the row said, so that the first tick after a load is no landing and no jump.
    on_ground: bool,
    asked: Asked,
}

impl DomainSection for ActorsSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let mut section = asleep;
        for (body, character) in stores.get(PLAYERS).iter() {
            let there = match character.state {
                CharacterState::Away { .. } => None,
                CharacterState::Played(_) => {
                    let at = place_of(stores.forms(), stores.get(POSITIONS), body);
                    let row = stores.get(PERSONS).get(body);
                    let asked = stores.get(WISHES).get(body).copied();
                    Some(There {
                        at,
                        on_ground: row.is_none_or(|row| row.on_ground),
                        asked: asked.unwrap_or_default(),
                    })
                }
            };
            let character = *character;
            let kept = Kept { character, there };
            section.characters.insert(keys.to_stable(body)?, kept);
        }
        section.values.add(stores, *keys)?;
        section.levels.add(stores, *keys)?;
        Ok(section)
    }

    /// Everybody plays on who played. A character whose object no plugin has now is not in the world and stays with
    /// nobody, and it can come back when the plugin is there again.
    ///
    /// The references have to be there already, so the section `world` comes before this one.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        let (tick, by) = (Tick(0), &Start::ORIGIN);
        self.characters.retain(|key, kept| {
            let Some(body) = keys.from_stable(key) else {
                return true;
            };
            let mut character = kept.character;
            let is_there = stores.forms().get::<ReferenceForm>(body).is_some();
            let position = stores.get(POSITIONS).get(body).copied();
            if let Some(There {
                at,
                on_ground,
                asked,
            }) = kept.there
            {
                if is_there {
                    stores.get_mut(WISHES).at(tick, by).insert(body, asked);
                    if let Some(position) = position {
                        let mut row = PersonRow::standing(position, asked.wish.look);
                        row.player = character.player();
                        row.on_ground = on_ground;
                        stores.get_mut(PERSONS).at(tick, by).insert(body, row);
                    }
                } else {
                    let look = asked.wish.look;
                    character.state = CharacterState::Away { at, look };
                }
            }
            if character.player().is_none() {
                // A reference that was made in play stands somewhere after a load, and nobody is there.
                stores.get_mut(POSITIONS).at(tick, by).remove(body);
            }
            stores.get_mut(PLAYERS).at(tick, by).insert(body, character);
            false
        });
        self.values.restore(stores, *keys);
        self.levels.restore(stores, *keys);
        self
    }
}

/// Version 1 is a list. An item is a body, its character, and for a character that is played X, Y and Z of the body as
/// `f32`, whether it stands on something as `bool`, and the last wish with its tick. Version 2 has a second list behind
/// it: what was changed in the values of people. Version 3 has a third list behind it: the level and the experience of
/// the characters.
impl SaveSection for ActorsSection {
    type State = Self;
    const ID: SectionId = SectionId::new("actors");
    const VERSION: u32 = 3;
    const UPGRADES: &'static [Upgrade] = &[values::ADD_VALUES, levels::ADD_LEVELS];
    // Yes would mean: when this section is damaged, the player may go on, and every body stands in the world for ever as
    // a thing that nobody plays, while everybody who joins gets a new one.
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.characters, |out, (body, kept)| {
            out.form(body)?;
            kept.character.write(out);
            if let Some(there) = &kept.there {
                write_position(there.at, out);
                out.bool(there.on_ground);
                there.asked.write(out);
            }
            Ok(())
        })?;
        state.values.write(out)?;
        state.levels.write(out)
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut section = Self::default();
        let (mut characters, mut players) = (BTreeSet::new(), BTreeSet::new());
        input.list(|input| {
            let body = input.form()?;
            if matches!(body, StableKey::Plugin(_)) {
                return Err(input.wrong(format!("{body} was not made in play and is no body")));
            }
            let character = Character::read(input)?;
            let CharacterId(id) = character.id;
            if !characters.insert(id) {
                return Err(input.wrong(format!("the character {id} is there twice")));
            }
            let mut there = None;
            if let Some(PeerId(player)) = character.player() {
                if !players.insert(player) {
                    return Err(input.wrong(format!("the player {player} plays twice")));
                }
                there = Some(There {
                    at: read_position(input)?,
                    on_ground: input.bool()?,
                    asked: Asked::read(input)?,
                });
            }
            if section.characters.contains_key(&body) {
                return Err(input.wrong(format!("{body} is the body of two characters")));
            }
            section.characters.insert(body, Kept { character, there });
            Ok(())
        })?;
        section.values = KeptValues::read(input)?;
        section.levels = KeptLevels::read(input)?;
        Ok(section)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::join;
    use crate::testing::{
        ANN, BOB, CID, FIGURE, Game, ROOM, WORLD, id, joins, leaves, made, object, wants,
    };
    use crate::{ActorCommand, Look, Walk};
    use nvsim_core::CommandSource;
    use nvsim_world::Space;

    /// The section of a game, as bytes.
    fn bytes(game: &Game) -> Vec<u8> {
        let save = game.save();
        let section = save.file.section(&ActorsSection::ID).unwrap();
        section.body().to_vec()
    }

    /// ANN jumps to the right, and BOB has left.
    fn two() -> Game {
        let mut game = Game::new();
        game.host(joins(BOB, 0x71, [2.0, 0.0, 0.0])).unwrap();
        game.host(leaves(BOB)).unwrap();
        game.host(joins(ANN, 0x70, [0.0; 3])).unwrap();
        let right = Walk {
            direction: 64,
            share: 255,
        };
        let mut jumps = wants(right, 0, true);
        jumps.up = -2;
        game.host(ActorCommand::from(jumps)).unwrap();
        game
    }

    #[test]
    fn the_section_has_these_bytes() {
        let number = |number: f32| number.to_le_bytes();
        let expected = [
            &[2, 0, 0, 0][..],                     // Two characters.
            &[0, 0, 0, 0, 0, 0, 0, 0],             // The body is the first that was made in play.
            &[0x71, 0, 0, 0, 0, 0, 0, 0, 0],       // Its character, which nobody plays,
            &number(2.0),                          // and where it left,
            &number(0.0),                          //
            &number(0.0),                          //
            &[100, 0, 0, 0],                       // and looked.
            &[0, 0, 0, 0, 1, 0, 0, 0],             // The second body
            &[0x70, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], // is played by the first player,
            &number(2.0),                          // is there,
            &number(0.0),                          //
            &number(4.0),                          //
            &[0],                                  // in the air,
            &[64, 255, 0, 0, 0xfe, 0xff, 1],       // and wants to go right and to jump,
            &[4, 0, 0, 0, 0, 0, 0, 0],             // since this tick.
            &[0; 4], // Nobody has another value than their record says.
            &[0; 4], // Nobody has a level or experience.
        ];
        assert_eq!(bytes(&two()), expected.concat());
    }

    #[test]
    fn who_plays_goes_on_and_who_is_away_is_not_in_the_world() {
        let mut game = two();
        let mut again = Game::new();
        again.load(&game.save());
        assert_eq!(again.hash(), game.hash());
        assert_eq!(bytes(&again), bytes(&game));
        assert_eq!((again.at(made(0)), again.body(BOB)), (None, None));
        let shown = again.stores().get(PERSONS);
        let row = shown.get(made(1)).unwrap();
        assert_eq!((shown.len(), row.player), (1, Some(ANN)));
        assert_eq!(
            (row.position.xyz(), row.on_ground),
            ([2.0, 0.0, 4.0], false)
        );

        // The wish holds for as long as it would have without the save, and the jump goes on.
        for _ in 0..40 {
            for game in [&mut game, &mut again] {
                game.tick();
            }
            assert_eq!(again.hash(), game.hash());
        }
        assert_eq!(again.at(made(1)), Some([60.0, 0.0, 0.0]));
        let happened = again.stores().get(PERSONS).get(made(1)).unwrap().happened;
        assert_eq!((happened.jumps, happened.landings), (0, 1));
        assert_eq!(again.host(joins(BOB, 0x71, [0.0; 3])), Ok(None));
        assert_eq!(again.at(made(0)), Some([2.0, 0.0, 0.0]));
    }

    #[test]
    fn whose_plugin_is_gone_is_away_until_it_is_back() {
        let base = WORLD();
        let whole = || {
            Game::of(&[
                ("Base.esm", &[], &base),
                ("Bodies.esp", &[], &[object(FIGURE)]),
            ])
        };
        let mut game = whole();
        game.host(joins(ANN, 70, [0.0; 3])).unwrap();
        let bob = join::Command {
            player: BOB,
            character: CharacterId(71),
            base: id(1, FIGURE),
            space: Space::Inside(id(0, ROOM)),
            at: [3.0, 0.0, 0.0],
            around: 100,
        };
        game.host(ActorCommand::from(bob.clone())).unwrap();
        let ahead = Walk {
            direction: 0,
            share: 255,
        };
        let walks = ActorCommand::from(wants(ahead, 0, false));
        game.does(CommandSource::Peer(BOB), walks.clone()).unwrap();
        assert_eq!(game.at(made(1)), Some([3.0, 2.0, 0.0]));

        let mut without = Game::of(&[("Base.esm", &[], &base)]);
        without.load(&game.save());
        assert_eq!(
            (without.body(ANN), without.body(BOB)),
            (Some(made(0)), None)
        );
        let one = joins(CID, 71, [9.0, 0.0, 0.0]);
        let refused = without.host(one.clone()).unwrap_err();
        assert!(refused.contains("no plugin has now"), "{refused}");
        let refused = without.does(CommandSource::Peer(BOB), walks).unwrap_err();
        assert!(refused.contains("no body"), "{refused}");
        // Another character can play, and does not get the number of the one that is away.
        assert_eq!(without.host(joins(BOB, 72, [0.0; 3])), Ok(Some(made(2))));

        let mut back = whole();
        back.load(&without.save());
        assert_eq!(back.at(made(1)), None);
        assert_eq!(back.host(one), Ok(None));
        assert_eq!(back.at(made(1)), Some([3.0, 2.0, 0.0]));
    }

    #[test]
    fn a_section_that_cannot_be_true_is_refused() {
        const PLUGIN: &[u8] = b"\x01\0\0\0\x08\0\0\0Base.esm\x10\0\0\0";
        let game = Game::new();
        let body = |number: u8| vec![0, 0, 0, 0, number, 0, 0, 0];
        let away = |body: Vec<u8>, character: u8, x: f32, up: i16| {
            let id = [character, 0, 0, 0, 0, 0, 0, 0, 0];
            let (x, up) = (x.to_le_bytes(), up.to_le_bytes());
            [&body[..], &id, &x, &[0; 8], &[0; 2], &up].concat()
        };
        let plays = |number: u8, player: u8| {
            let id = [number, 0, 0, 0, 0, 0, 0, 0, 1, player, 0];
            [&body(number)[..], &id, &[0; 13], &[0; 7], &[9; 8]].concat()
        };
        let good = [away(body(1), 1, 0.0, 0), plays(2, 0), plays(3, 1)];
        let read = |items: &[Vec<u8>]| {
            let count = u32::try_from(items.len()).unwrap().to_le_bytes();
            game.read([&count[..], &items.concat(), &[0; 8]].concat())
        };
        assert_eq!(read(&good).unwrap().characters.len(), 3);
        for (bad, told) in [
            (
                away(PLUGIN.to_vec(), 9, 0.0, 0),
                "Base.esm:000010 was not made in play and is no body",
            ),
            (
                away(body(2), 9, 0.0, 0),
                "made in play:000002 is the body of two characters",
            ),
            (away(body(9), 1, 0.0, 0), "the character 1 is there twice"),
            (plays(9, 1), "the player 1 plays twice"),
            (away(body(9), 9, f32::INFINITY, 0), "is not a position"),
            (away(body(9), 9, 0.0, Look::STRAIGHT_UP + 1), "nobody looks"),
        ] {
            let error = read(&[&good[..], &[bad]].concat()).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
    }

    /// The tick of a wish is a number in a file. One that is still to come is in no state that a game was in.
    #[test]
    fn a_wish_of_a_tick_that_is_still_to_come_refuses_the_save() {
        let mut game = Game::new();
        game.host(joins(ANN, 1, [0.0; 3])).unwrap();
        let save = game.save();
        let mut section = save
            .file
            .get::<ActorsSection>(&game.keys())
            .unwrap()
            .unwrap();
        let last = Tick(save.file.header.tick);
        assert_eq!(section.check(last), Ok(()));
        assert_eq!(ActorsSection::default().check(Tick(0)), Ok(()));
        for kept in section.characters.values_mut() {
            kept.there.as_mut().unwrap().asked.at = Tick(last.0 + 1);
        }
        let refused = section.check(last).unwrap_err().to_string();
        let expected = "somebody wants something in the tick 2, and the save is of the tick 1";
        assert!(refused.contains(expected), "{refused}");
    }
}
