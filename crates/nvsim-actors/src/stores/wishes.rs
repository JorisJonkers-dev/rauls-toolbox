// SPDX-License-Identifier: GPL-3.0-only

//! What everybody in the world wants to do.

use nvdata_resolve::FormId;
use nvsim_core::{Change, HashState, Origin, Refusal, Start, StateHash, StoreKey, Tick};
use nvsim_save::{SaveError, SectionReader, SectionWriter};
use nvsim_world::Position;
use nvsim_world::stores::positions::POSITIONS;

use crate::stores::players::{PLAYERS, body_of, no_body};
use crate::{Look, Walk, Wish, player_of};

/// The last wish of every person in the world, by the reference that is their body. Whoever is not in the world has none.
pub const WISHES: StoreKey<Asked> = StoreKey::new("actors.wishes");

/// For how many ticks a wish holds, the one in which it came counted: half a second at the usual rate. After that the
/// person stands still, until the next wish. So a player whose messages do not arrive never runs on for ever. The number
/// is a choice of this engine.
pub const HOLDS: u64 = 30;

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(WISHES, []);
}

/// A wish, and the tick in which it came.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Asked {
    pub(crate) wish: Wish,
    pub(crate) at: Tick,
}

impl Asked {
    /// What the person wants in the tick `now`. A jump is wanted only in the tick in which it was asked for, and a walk
    /// for [`HOLDS`] ticks. The look stays.
    #[must_use]
    pub fn in_tick(&self, now: Tick) -> Wish {
        // A wish of a later tick is in no state that this program made.
        match now.0.checked_sub(self.at.0) {
            Some(0) => self.wish,
            Some(1..HOLDS) => Wish {
                jump: false,
                ..self.wish
            },
            _ => Wish::stand(self.wish.look),
        }
    }
}

impl Asked {
    /// The direction and the share as `u8`, the look, the jump as `bool`, and the tick as `u64`.
    pub(crate) fn write(&self, out: &mut SectionWriter) {
        out.u8(self.wish.walk.direction);
        out.u8(self.wish.walk.share);
        self.wish.look.write(out);
        out.bool(self.wish.jump);
        out.u64(self.at.0);
    }

    pub(crate) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let (direction, share) = (input.u8()?, input.u8()?);
        let wish = Wish {
            walk: Walk { direction, share },
            look: Look::read(input)?,
            jump: input.bool()?,
        };
        let at = Tick(input.u64()?);
        Ok(Self { wish, at })
    }
}

impl HashState for Asked {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.wish);
        hash.put(&self.at);
    }
}

/// Says what a person wants from now on. A player and the game itself use this function, so one mover reads one wish.
///
/// Of several wishes in one tick the last counts, with everything in it. So a script that lets somebody stand takes back a
/// jump of the same tick.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when this is nobody in the world. Nothing is changed then.
pub fn ask<E>(change: &mut Change<'_, E>, body: FormId, wish: Wish) -> Result<(), Refusal> {
    let at = change.tick();
    if change.read(WISHES).get(body).is_none() {
        let reason = format!("{body} is no person in the world");
        return Err(Refusal::Impossible { reason });
    }
    change.write(WISHES).insert(body, Asked { wish, at });
    Ok(())
}

/// Says what the player wants who sent the present command. No other body can be named.
///
/// A jump that the body wants in this tick already stays, so none is lost when the messages of a player come in one lump.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when no player sent it, or one who has no body in the world. Nothing is changed then.
pub fn steer<E>(change: &mut Change<'_, E>, wish: Wish) -> Result<(), Refusal> {
    let player = match change.origin() {
        Origin::Command { source, .. } => player_of(source),
        Origin::Script(_) | Origin::System(_) => None,
    };
    let player = player.ok_or_else(|| Refusal::Impossible {
        reason: "only a player steers a body of their own".to_owned(),
    })?;
    let body = body_of(change.read(PLAYERS), player).ok_or_else(no_body)?;
    let before = change.read(WISHES).get(body);
    let jumps = before.is_some_and(|before| before.in_tick(change.tick()).jump);
    let jump = wish.jump || jumps;
    ask(change, body, Wish { jump, ..wish })
}

/// Lets everybody stand still, with the look that they have. Whoever brings the world to rest, such as for a
/// conversation, calls it in the same tick.
///
/// So nobody walks on after the rest with a wish from before it. A wish that comes during the rest is kept like any other
/// and moves nobody, because the mover does not run. The newest counts when the world goes on, as long as it holds.
pub fn halt<E>(change: &mut Change<'_, E>) {
    let wishes = change.read(WISHES).iter();
    let moving = wishes.filter(|(_, asked)| asked.wish != Wish::stand(asked.wish.look));
    let moving: Vec<_> = moving
        .map(|(body, asked)| (body, asked.wish.look))
        .collect();
    for (body, look) in moving {
        begin(change, body, look);
    }
}

/// Everybody in the world with a body, where it stands and what they want in this tick, in the order of the ids. A mover
/// needs nothing else of this crate.
#[must_use]
pub fn bodies<E>(change: &Change<'_, E>) -> Vec<(FormId, Position, Wish)> {
    let (positions, now) = (change.read(POSITIONS), change.tick());
    let wishes = change.read(WISHES).iter();
    let there = wishes.filter_map(|(body, asked)| {
        let position = positions.get(body)?;
        Some((body, *position, asked.in_tick(now)))
    });
    there.collect()
}

/// This body is in the world from now on, and stands still.
pub(crate) fn begin<E>(change: &mut Change<'_, E>, body: FormId, look: Look) {
    let (wish, at) = (Wish::stand(look), change.tick());
    change.write(WISHES).insert(body, Asked { wish, at });
}

/// This body is not in the world any more. Gives where it looked.
pub(crate) fn end<E>(change: &mut Change<'_, E>, body: FormId) -> Option<Look> {
    let asked = change.write(WISHES).remove(body)?;
    Some(asked.wish.look)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::steer;
    use crate::testing::{ANN, BOB, CID, Game, Rest, joins, leaves, made, wants};
    use nvsim_core::{CommandSource, PeerId};

    const AHEAD: Walk = Walk {
        direction: 0,
        share: 255,
    };

    /// A game with ANN and BOB, whose bodies are the first two references made in play.
    fn two() -> Game {
        let mut game = Game::new();
        game.host(joins(ANN, 70, [0.0; 3])).unwrap();
        game.host(joins(BOB, 71, [0.0; 3])).unwrap();
        game
    }

    fn sends(game: &mut Game, player: PeerId, command: steer::Command) -> Result<(), String> {
        game.does(
            CommandSource::Peer(player),
            crate::ActorCommand::from(command),
        )
        .map(|made| assert_eq!(made, None))
    }

    /// What this body wants in the tick that was made last.
    fn wish(game: &Game, body: FormId) -> Wish {
        let world = game.sim.world();
        let asked = world.stores().get(WISHES).get(body).unwrap();
        asked.in_tick(world.tick())
    }

    #[test]
    fn a_player_steers_their_own_body_and_no_other() {
        let mut game = two();
        let before = wish(&game, made(0));
        sends(&mut game, BOB, wants(AHEAD, 500, true)).unwrap();
        let wanted = Wish {
            walk: AHEAD,
            look: Look::level(500),
            jump: true,
        };
        assert_eq!(wish(&game, made(1)), wanted);
        assert_eq!(wish(&game, made(0)), before);
        // One without a body moves nobody.
        for player in [CID, PeerId(9)] {
            assert_eq!(
                sends(&mut game, player, wants(AHEAD, 0, false)).unwrap_err(),
                "this player has no body in the world"
            );
        }
        game.host(leaves(BOB)).unwrap();
        assert!(sends(&mut game, BOB, wants(AHEAD, 0, false)).is_err());
        assert_eq!(game.stores().get(WISHES).len(), 1);
    }

    #[test]
    fn who_is_no_player_has_no_body_of_their_own() {
        let mut game = two();
        let command = crate::ActorCommand::from(wants(AHEAD, 0, false));
        assert_eq!(
            game.does(CommandSource::Lab, command).unwrap_err(),
            "only a player steers a body of their own"
        );
    }

    #[test]
    fn a_look_that_nobody_has_is_refused_before_it_is_stored() {
        let mut game = two();
        let before = wish(&game, made(1));
        for up in [Look::STRAIGHT_UP + 1, i16::MAX, i16::MIN] {
            let mut command = wants(AHEAD, 0, true);
            command.up = up;
            let refused = sends(&mut game, BOB, command).unwrap_err();
            assert!(refused.starts_with("nobody looks"), "{refused}");
        }
        assert_eq!(wish(&game, made(1)), before);
    }

    #[test]
    fn a_player_who_says_nothing_more_stands_still_after_half_a_second() {
        let mut game = two();
        sends(&mut game, BOB, wants(AHEAD, 500, true)).unwrap();
        for tick in 1..40 {
            game.tick();
            let expected = if tick < HOLDS { AHEAD } else { Walk::STAND };
            let wish = wish(&game, made(1));
            assert_eq!((wish.walk, wish.jump), (expected, false), "{tick}");
            assert_eq!(wish.look, Look::level(500));
        }
    }

    #[test]
    fn a_wish_of_a_later_tick_is_none() {
        let (wish, at) = (
            Wish {
                walk: AHEAD,
                ..Wish::default()
            },
            Tick(u64::MAX),
        );
        let asked = Asked { wish, at };
        assert_eq!(asked.in_tick(Tick(7)), Wish::default());
    }

    #[test]
    fn a_jump_is_not_lost_when_messages_come_in_a_lump() {
        let mut game = two();
        let back = Walk {
            direction: 128,
            share: 9,
        };
        for command in [wants(AHEAD, 1, true), wants(back, 2, false)] {
            game.send(CommandSource::Peer(BOB), crate::ActorCommand::from(command));
        }
        game.tick();
        let wish = wish(&game, made(1));
        assert_eq!(
            (wish.walk, wish.look, wish.jump),
            (back, Look::level(2), true)
        );
    }

    #[test]
    fn a_script_that_lets_somebody_stand_takes_back_a_jump_of_the_same_tick() {
        let mut world = crate::values::testing::World::of(&[]);
        let body = made(0);
        let jumps = Wish {
            walk: AHEAD,
            jump: true,
            ..Wish::default()
        };
        world.tick(|change| {
            begin(change, body, Look::default());
            ask(change, body, jumps).unwrap();
            ask(change, body, Wish::default()).unwrap();
            let asked = change.read(WISHES).get(body).unwrap();
            assert_eq!(asked.in_tick(change.tick()), Wish::default());
        });
    }

    #[test]
    fn a_wish_from_before_a_rest_is_gone_and_the_newest_of_the_rest_holds() {
        let mut game = two();
        sends(&mut game, ANN, wants(AHEAD, 400, false)).unwrap();
        // The rest begins in the tick in which BOB jumps.
        game.send(
            CommandSource::Peer(BOB),
            crate::ActorCommand::from(wants(AHEAD, 500, true)),
        );
        game.host(Rest(true)).unwrap();
        // The commands of a tick go by the number of the player, so this one of BOB came after the rest began.
        assert_eq!(wish(&game, made(0)), Wish::stand(Look::level(400)));
        assert!(wish(&game, made(1)).jump);
        game.host(Rest(true)).unwrap();
        assert_eq!(wish(&game, made(1)), Wish::stand(Look::level(500)));

        sends(&mut game, BOB, wants(AHEAD, 600, true)).unwrap();
        game.host(Rest(false)).unwrap();
        let after = wish(&game, made(1));
        assert_eq!(
            (after.walk, after.look, after.jump),
            (AHEAD, Look::level(600), false)
        );
        assert_eq!(wish(&game, made(0)), Wish::stand(Look::level(400)));
    }

    /// A player who has left in the middle of a jump comes back standing, and looks where they looked.
    #[test]
    fn who_comes_back_wants_nothing_yet() {
        let mut game = two();
        sends(&mut game, BOB, wants(AHEAD, 500, true)).unwrap();
        game.host(leaves(BOB)).unwrap();
        game.host(joins(BOB, 71, [9.0; 3])).unwrap();
        assert_eq!(wish(&game, made(1)), Wish::stand(Look::level(500)));
    }
}
