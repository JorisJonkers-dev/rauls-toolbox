// SPDX-License-Identifier: GPL-3.0-only

//! The quest that each player follows.
//!
//! At most one quest is followed at a time, and each player follows his own: claim C27 of
//! `specs/quests/stages-and-objectives.md`. Which quest a player follows is his own state, so it is kept under his
//! character, like who plays is.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, StoreKey};

use crate::QuestEvent;
use crate::events::followed;
use crate::forms::quest::quest as quest_form;
use crate::stores::players::PLAYERS;
use crate::stores::progress::impossible;

/// The quest that each player follows, under the reference of his character. One who follows none is not in it.
pub const FOLLOWED: StoreKey<FormId> = StoreKey::new("quests.followed");

/// Adds the store of this file. The build calls it. Nobody follows anything until somebody says so.
pub fn register(start: &mut Start<'_>) {
    start.store(FOLLOWED, []);
}

/// Makes a quest the one that a player follows, or none. Any quest can be followed, also one that is done or has
/// failed: for Fallout 3 that is claim C31 of `specs/menus/wrist-computer.md`; for New Vegas it is claim C32 there, a
/// `[hypothesis]`.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such character, when he does not play, or when there is no such
/// quest. Nothing is changed then.
pub fn follow<E: From<QuestEvent>>(
    change: &mut Change<'_, E>,
    character: FormId,
    quest: Option<FormId>,
) -> Result<(), Refusal> {
    if change.read(PLAYERS).get(character).is_none() {
        let reason = format!("there is no player with the character {character}");
        return Err(impossible(reason));
    }
    if let Some(quest) = quest
        && quest_form(change.forms(), quest).is_none()
    {
        return Err(impossible(format!("there is no quest {quest}")));
    }
    if change.read(FOLLOWED).get(character).copied() == quest {
        return Ok(());
    }
    match quest {
        Some(quest) => change.write(FOLLOWED).insert(character, quest),
        None => change.write(FOLLOWED).remove(character),
    };
    let event = followed::Event { character, quest };
    change.emit(QuestEvent::from(event).into());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mark;
    use crate::commands::{follow, mark_quest};
    use crate::testing::{ANN, BOB, Game, bare, of};
    use nvsim_core::{CommandSource, PeerId};

    /// A quest that Ann and Bob can follow.
    fn game() -> Game {
        Game::of(&[bare(*b"QUST", 0x10)]).with_players()
    }

    #[test]
    fn each_player_follows_his_own_quest() {
        let mut game = game();
        let ann = follow::Command {
            character: of(ANN),
            quest: Some(of(0x10)),
        };
        let bob = follow::Command {
            character: of(BOB),
            quest: Some(of(0x10)),
        };
        game.does(ann.clone()).unwrap();
        game.does(bob).unwrap();
        let followed = game.stores().get(FOLLOWED);
        assert_eq!(followed.get(of(ANN)), Some(&of(0x10)));
        assert_eq!(followed.get(of(BOB)), Some(&of(0x10)));
        // The same quest again changes nothing and says nothing.
        let said = game.said();
        game.does(ann).unwrap();
        assert_eq!(game.said(), said);
        // And none again.
        game.does(follow::Command {
            character: of(ANN),
            quest: None,
        })
        .unwrap();
        assert_eq!(game.stores().get(FOLLOWED).get(of(ANN)), None);
        assert_eq!(game.stores().get(FOLLOWED).get(of(BOB)), Some(&of(0x10)));
    }

    #[test]
    fn one_who_is_not_here_follows_nothing() {
        let mut game = Game::of(&[bare(*b"QUST", 0x10)]);
        let refused = game
            .does(follow::Command {
                character: of(ANN),
                quest: Some(of(0x10)),
            })
            .unwrap_err();
        assert!(refused.contains("no player"), "{refused}");
        assert!(game.stores().get(FOLLOWED).is_empty());
    }

    #[test]
    fn no_quest_that_is_not_there_is_followed() {
        let mut game = game();
        let refused = game
            .does(follow::Command {
                character: of(ANN),
                quest: Some(of(0x99)),
            })
            .unwrap_err();
        assert!(refused.contains("no quest"), "{refused}");
        assert!(game.stores().get(FOLLOWED).is_empty());
    }

    #[test]
    fn each_player_follows_his_own_quest_and_no_other() {
        let mut game = Game::of(&[bare(*b"QUST", 0x10), bare(*b"QUST", 0x11)]).with_players();
        // Each sends for himself, and names the character of the other: the sender decides, not the name.
        game.send_as(
            CommandSource::Peer(PeerId(1)),
            follow::Command {
                character: of(BOB),
                quest: Some(of(0x10)),
            },
        );
        game.send_as(
            CommandSource::Peer(PeerId(2)),
            follow::Command {
                character: of(ANN),
                quest: Some(of(0x11)),
            },
        );
        game.tick();
        let followed = game.stores().get(FOLLOWED);
        assert_eq!(
            followed.get(of(ANN)),
            Some(&of(0x10)),
            "Ann follows her own"
        );
        assert_eq!(
            followed.get(of(BOB)),
            Some(&of(0x11)),
            "Bob follows his own"
        );
        // Nobody changes the quest that another follows.
        game.send_as(
            CommandSource::Peer(PeerId(1)),
            follow::Command {
                character: of(BOB),
                quest: None,
            },
        );
        game.tick();
        let followed = game.stores().get(FOLLOWED);
        assert_eq!(followed.get(of(ANN)), None, "Ann follows none now");
        assert_eq!(
            followed.get(of(BOB)),
            Some(&of(0x11)),
            "the quest of Bob is not Ann's to change"
        );
    }

    #[test]
    fn a_quest_that_is_done_or_has_failed_can_be_followed() {
        let mut game = game();
        for mark in [Mark::Completed, Mark::Failed] {
            game.does(mark_quest::Command {
                quest: of(0x10),
                mark,
                on: true,
            })
            .unwrap();
            game.does(follow::Command {
                character: of(ANN),
                quest: Some(of(0x10)),
            })
            .unwrap();
            assert_eq!(game.stores().get(FOLLOWED).get(of(ANN)), Some(&of(0x10)));
            game.does(follow::Command {
                character: of(ANN),
                quest: None,
            })
            .unwrap();
            game.does(mark_quest::Command {
                quest: of(0x10),
                mark,
                on: false,
            })
            .unwrap();
        }
    }
}
