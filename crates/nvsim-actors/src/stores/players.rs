// SPDX-License-Identifier: GPL-3.0-only

//! The characters of the players, those who play now and those who do not.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Forms, PeerId, Refusal, Start, Store, StoreKey};
use nvsim_world::forms::reference::ReferenceForm;
use nvsim_world::stores::positions::{POSITIONS, place_reference};
use nvsim_world::{Position, Space, WorldEvent};

use crate::events::{joined, left};
use crate::stores::values::belongs;
use crate::stores::wishes::{begin, end};
use crate::{ActorEvent, Character, CharacterId, CharacterState, Look};

/// Every character of a player, by the reference that is its body. A character has one body, and a player plays one
/// character at a time.
pub const PLAYERS: StoreKey<Character> = StoreKey::new("actors.players");

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(PLAYERS, []);
}

/// The body of a player who is in the world.
#[must_use]
pub fn body_of(players: &Store<Character>, player: PeerId) -> Option<FormId> {
    let mut all = players.iter();
    all.find_map(|(body, character)| (character.player() == Some(player)).then_some(body))
}

/// Where a body is, or where it was put first when another domain has taken it out of the world. When no reference is this
/// body either, as on a machine of a session whose forms differ from those of the host, it is at 0, 0, 0. So a character is
/// never lost because nobody knows where it was.
pub(crate) fn place_of(forms: Forms<'_>, positions: &Store<Position>, body: FormId) -> Position {
    let first = || Some(forms.get::<ReferenceForm>(body)?.position);
    let known = positions.get(body).copied().or_else(first);
    known.unwrap_or_else(|| Position::new([0.0; 3]).expect("0 is a number"))
}

/// The body of a character that this game knows, and who plays it now.
fn known(players: &Store<Character>, id: CharacterId) -> Option<(FormId, Option<PeerId>)> {
    let mut all = players.iter();
    all.find_map(|(body, character)| (character.id == id).then_some((body, character.player())))
}

/// What a character gets that is new in this game.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NewBody {
    /// The object that the body is.
    pub base: FormId,
    /// The worldspace or the room in which it is.
    pub space: Space,
    /// Where it stands.
    pub at: Position,
    /// How it is turned.
    pub look: Look,
}

/// Lets a player play a character from now on, and gives the body when it is a new one.
///
/// A character of this game comes back where it left, with the body that it had, and `new` is not looked at. Any other
/// gets a new body. A character that the player played until now leaves the world, and when somebody else plays this one,
/// they have none any more. Whoever plays this character already goes on, and nothing is said.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when no plugin has the object or the space of the body, neither for a new
/// character nor for one that comes back, and when there is no id left. Nothing is changed then.
pub fn join<E: From<ActorEvent> + From<WorldEvent>>(
    change: &mut Change<'_, E>,
    player: PeerId,
    character: CharacterId,
    new: NewBody,
) -> Result<Option<FormId>, Refusal> {
    let (body, made) = match known(change.read(PLAYERS), character) {
        Some((_, there)) if there == Some(player) => return Ok(None),
        Some((body, _)) if change.forms().get::<ReferenceForm>(body).is_none() => {
            let reason =
                "the body of this character is an object, or in a space, that no plugin has now";
            return Err(Refusal::Impossible {
                reason: reason.to_owned(),
            });
        }
        Some((body, _)) => (body, None),
        None => {
            let made = place_reference(change, new.base, new.space, new.at.xyz())?;
            (made, Some(made))
        }
    };
    // From here on nothing is refused.
    if let Some(before) = body_of(change.read(PLAYERS), player) {
        take_out(change, before);
    }
    take_out(change, body);
    let left = change.read(PLAYERS).get(body).map(|left| left.state);
    let (at, look) = match left {
        Some(CharacterState::Away { at, look }) => (at, look),
        _ => (new.at, new.look),
    };
    if made.is_none() {
        // It was a reference all the time. What has no position is not in the world.
        change.write(POSITIONS).insert(body, at);
    }
    let plays = Character {
        id: character,
        state: CharacterState::Played(player),
    };
    change.write(PLAYERS).insert(body, plays);
    belongs(change, body, Some(player));
    begin(change, body, look);
    let event = joined::Event {
        player,
        character,
        body,
        at,
        is_new: made.is_some(),
    };
    change.emit(ActorEvent::from(event).into());
    Ok(made)
}

/// Takes the body of a player out of the world. The character stays in the save, with the place where it was.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when this player has no body in the world. Nothing is changed then.
pub fn leave<E: From<ActorEvent>>(
    change: &mut Change<'_, E>,
    player: PeerId,
) -> Result<(), Refusal> {
    let body = body_of(change.read(PLAYERS), player).ok_or_else(no_body)?;
    take_out(change, body);
    Ok(())
}

/// Gives a character another number. Its body, its place and who plays it stay as they are.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when no character has the first number, or another one has the second. Nothing is changed then.
pub fn renumber<E>(
    change: &mut Change<'_, E>,
    from: CharacterId,
    to: CharacterId,
) -> Result<(), Refusal> {
    let players = change.read(PLAYERS);
    let impossible = |reason: &str| Refusal::Impossible {
        reason: reason.to_owned(),
    };
    let body = known(players, from).map(|(body, _)| body);
    let body = body.ok_or_else(|| impossible("nobody is this character"))?;
    if from != to && known(players, to).is_some() {
        return Err(impossible("another character has this number"));
    }
    let character = players.get(body).copied();
    if let Some(character) = character.filter(|_| from != to) {
        let named = Character {
            id: to,
            ..character
        };
        change.write(PLAYERS).insert(body, named);
    }
    Ok(())
}

/// Why a player who has no body is refused.
pub(crate) fn no_body() -> Refusal {
    Refusal::Impossible {
        reason: "this player has no body in the world".to_owned(),
    }
}

/// The body leaves the world when somebody plays it.
fn take_out<E: From<ActorEvent>>(change: &mut Change<'_, E>, body: FormId) {
    let character = change.read(PLAYERS).get(body).copied();
    let Some(character) = character else { return };
    let Some(player) = character.player() else {
        return;
    };
    let look = end(change, body).unwrap_or_default();
    let at = place_of(change.forms(), change.read(POSITIONS), body);
    change.write(POSITIONS).remove(body);
    let state = CharacterState::Away { at, look };
    let left = Character { state, ..character };
    change.write(PLAYERS).insert(body, left);
    belongs(change, body, None);
    let event = left::Event {
        player,
        character: character.id,
        body,
        at,
    };
    change.emit(ActorEvent::from(event).into());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ActorCommand;
    use crate::testing::{ANN, BOB, CID, FIGURE, Game, STONE, id, joins, leaves, made, puts};
    use nvsim_core::CommandSource;

    fn names(game: &Game) -> Vec<String> {
        let named = |event: ActorEvent| match event {
            ActorEvent::Joined(joined) => format!("{} in {}", joined.player.0, joined.body),
            ActorEvent::Left(left) => format!("{} out {}", left.player.0, left.body),
            ActorEvent::OutOfHealth(gone) => format!("{} has no health", gone.person),
            ActorEvent::LevelReached(reached) => {
                format!("{} reached {} levels", reached.person, reached.levels)
            }
        };
        game.said().into_iter().map(named).collect()
    }

    #[test]
    fn every_player_gets_a_body_in_the_same_way() {
        let mut game = Game::new();
        for (number, player) in [ANN, BOB, CID].into_iter().enumerate() {
            let number = u32::try_from(number).unwrap();
            let body = game.host(joins(player, 70 + u64::from(number), [2.0, 3.0, 0.0]));
            assert_eq!(body, Ok(Some(made(number))));
            assert_eq!(game.at(made(number)), Some([2.0, 3.0, 0.0]));
            assert_eq!(game.body(player), Some(made(number)));
            let form = game.stores().forms().get::<ReferenceForm>(made(number));
            assert_eq!(form.unwrap().base, id(0, FIGURE));
        }
        let joined = joined::Event {
            player: CID,
            character: CharacterId(72),
            body: made(2),
            at: Position::new([2.0, 3.0, 0.0]).unwrap(),
            is_new: true,
        };
        assert_eq!(game.said().last(), Some(&joined.into()));
    }

    #[test]
    fn a_player_who_leaves_comes_back_where_they_were_and_nobody_else_moves() {
        let mut game = Game::new();
        game.host(joins(ANN, 70, [1.0, 0.0, 0.0])).unwrap();
        game.host(joins(BOB, 71, [2.0, 0.0, 0.0])).unwrap();
        let (ann, bob) = (made(0), made(1));
        game.host(puts(bob, [5.0, 6.0, 0.0])).unwrap();
        game.host(leaves(BOB)).unwrap();
        assert_eq!((game.at(bob), game.body(BOB)), (None, None));
        assert_eq!(game.at(ann), Some([1.0, 0.0, 0.0]));
        // The reference is there all the time, and nothing can move it.
        let forms = game.stores().forms();
        assert!(forms.get::<ReferenceForm>(bob).is_some());
        assert!(game.host(puts(bob, [0.0; 3])).is_err());

        // In the next session the same person has another number.
        assert_eq!(game.host(joins(CID, 71, [9.0, 0.0, 0.0])), Ok(None));
        assert_eq!(game.at(bob), Some([5.0, 6.0, 0.0]));
        assert_eq!(game.body(CID), Some(bob));
        let last = ["1 out FF000001", "2 in FF000001"];
        assert_eq!(names(&game)[1..], last);
    }

    /// Such as when the section with the references was damaged, or on a machine of a session that lacks one.
    #[test]
    fn a_character_whose_body_is_nowhere_stays_when_its_player_leaves() {
        let mut world = crate::values::testing::World::of(&[]);
        let plays = Character {
            id: CharacterId(71),
            state: CharacterState::Played(BOB),
        };
        world.tick(|change| {
            change.write(PLAYERS).insert(made(0), plays);
            leave(change, BOB).unwrap();
        });
        let left = Character {
            state: CharacterState::Away {
                at: Position::new([0.0; 3]).unwrap(),
                look: Look::default(),
            },
            ..plays
        };
        assert_eq!(world.stores.get(PLAYERS).get(made(0)), Some(&left));
    }

    #[test]
    fn a_player_who_joins_twice_is_in_the_world_once() {
        let mut game = Game::new();
        game.host(joins(BOB, 71, [2.0, 0.0, 0.0])).unwrap();
        assert_eq!(game.host(joins(BOB, 71, [9.0, 0.0, 0.0])), Ok(None));
        assert_eq!(game.at(made(0)), Some([2.0, 0.0, 0.0]));
        assert_eq!(names(&game), ["1 in FF000000"]);

        // As somebody else: the first character leaves.
        assert_eq!(
            game.host(joins(BOB, 72, [9.0, 0.0, 0.0])),
            Ok(Some(made(1)))
        );
        assert_eq!((game.at(made(0)), game.body(BOB)), (None, Some(made(1))));
        assert_eq!(game.stores().get(PLAYERS).len(), 2);
    }

    #[test]
    fn two_players_cannot_play_one_character() {
        let mut game = Game::new();
        game.host(joins(BOB, 71, [2.0, 0.0, 0.0])).unwrap();
        // From another window on the same machine, or after the link was lost and is back.
        assert_eq!(game.host(joins(CID, 71, [9.0, 0.0, 0.0])), Ok(None));
        assert_eq!((game.body(BOB), game.body(CID)), (None, Some(made(0))));
        assert_eq!(game.at(made(0)), Some([2.0, 0.0, 0.0]));
        assert_eq!(names(&game).len(), 3);
        assert_eq!(
            game.host(leaves(BOB)).unwrap_err(),
            "this player has no body in the world"
        );
        assert_eq!(game.at(made(0)), Some([2.0, 0.0, 0.0]));
    }

    #[test]
    fn another_player_goes_on_as_host_with_the_characters_of_the_last_session() {
        let mut game = Game::new();
        for (player, character) in [(ANN, 70), (BOB, 71), (CID, 72)] {
            game.host(joins(player, character, [2.0, 0.0, 0.0]))
                .unwrap();
        }
        // The one who was CID is the host now, with the number of the host. First everybody leaves, or the numbers of the
        // new session would be taken for those of the old one.
        let there: Vec<_> = game.stores().get(PLAYERS).iter().collect();
        let there: Vec<_> = there.iter().filter_map(|(_, one)| one.player()).collect();
        assert_eq!(there, [ANN, BOB, CID]);
        for player in there {
            game.host(leaves(player)).unwrap();
        }
        assert_eq!(game.host(joins(ANN, 72, [9.0, 0.0, 0.0])), Ok(None));
        assert_eq!(
            game.host(joins(BOB, 73, [9.0, 0.0, 0.0])),
            Ok(Some(made(3)))
        );
        assert_eq!(game.body(ANN), Some(made(2)));
        // The two who are not back are not in the world.
        assert_eq!((game.at(made(0)), game.at(made(1))), (None, None));
    }

    #[test]
    fn what_is_no_place_or_no_object_is_refused_and_nobody_leaves() {
        let mut game = Game::new();
        game.host(joins(BOB, 71, [2.0, 0.0, 0.0])).unwrap();
        for bad in [f32::NAN, f32::INFINITY] {
            let refused = game.host(joins(BOB, 72, [0.0, bad, 0.0])).unwrap_err();
            assert!(refused.contains("is not a position"), "{refused}");
        }
        for (local, name) in [(0x99, "00000099"), (STONE, "00000020")] {
            let ActorCommand::Join(mut command) = joins(BOB, 72, [0.0; 3]) else {
                unreachable!()
            };
            command.base = id(0, local);
            let refused = game.host(ActorCommand::from(command)).unwrap_err();
            assert_eq!(refused, format!("there is no object with the id {name}"));
        }
        assert_eq!(game.body(BOB), Some(made(0)));
        assert_eq!(game.stores().get(PLAYERS).len(), 1);
    }

    #[test]
    fn only_the_host_says_who_plays() {
        let mut game = Game::new();
        game.host(joins(BOB, 71, [2.0, 0.0, 0.0])).unwrap();
        for command in [
            joins(CID, 71, [0.0; 3]),
            joins(CID, 9, [0.0; 3]),
            leaves(BOB),
        ] {
            assert_eq!(
                game.does(CommandSource::Peer(CID), command).unwrap_err(),
                "the permission `actors.run` is missing"
            );
        }
        assert_eq!(game.body(BOB), Some(made(0)));
    }

    #[test]
    fn a_character_gets_a_number_that_nobody_has_and_stays_who_it_is() {
        let mut game = Game::new();
        game.host(joins(ANN, 1, [1.0, 0.0, 0.0])).unwrap();
        game.host(joins(BOB, 71, [2.0, 0.0, 0.0])).unwrap();
        let named = |from, to| {
            let [from, to] = [from, to].map(CharacterId);
            ActorCommand::from(crate::commands::renumber::Command { from, to })
        };
        for (from, to) in [(1, 71), (5, 6)] {
            let refused = game.host(named(from, to));
            assert!(refused.is_err(), "{refused:?}");
        }
        game.host(named(71, 71)).unwrap();
        game.host(named(1, 0x9d2c_5680_1f3a_7be4)).unwrap();
        let players = game.stores().get(PLAYERS);
        let ann = players.get(made(0)).unwrap();
        assert_eq!(ann.id, CharacterId(0x9d2c_5680_1f3a_7be4));
        assert_eq!(ann.player(), Some(ANN));
        assert_eq!(game.at(made(0)), Some([1.0, 0.0, 0.0]));
        assert_eq!(game.body(BOB), Some(made(1)));
        // Nothing happened in the world, so nobody hears of anything but that the two came.
        assert!(names(&game).iter().all(|said| said.contains(" in ")));
        // From now on it is known by that number and by no other.
        game.host(joins(ANN, 1, [9.0, 0.0, 0.0])).unwrap();
        assert_eq!(game.body(ANN), Some(made(2)));
    }
}
