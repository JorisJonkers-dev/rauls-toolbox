// SPDX-License-Identifier: GPL-3.0-only

//! What a player can reach.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Origin, Refusal};
use nvsim_world::forms::reference;
use nvsim_world::stores::disabled::{DISABLED, is_enabled};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, space_of};

use crate::player_of;
use crate::stores::players::{PLAYERS, body_of, no_body};

/// How far a thing may be from the feet of a body: 200 units, a little less than 3 metres. It is a choice of this engine.
/// Both ends are the places of the references, so a large thing is as far away as its middle or its foot.
pub const REACH: f32 = 200.0;

/// How near a player has to come, in units of a plugin file along the ground, so that somebody who only stands there looks at
/// them: 5 metres. It is a choice of ours. The picture turns people by it, and whoever falls down falls as they stood in it.
pub const NOTICES: f32 = 350.0;

/// Something in the world that a player wants to use and can reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Used {
    /// The body of the player.
    pub body: FormId,
    /// The reference.
    pub thing: FormId,
    /// The object that it is.
    pub base: FormId,
}

impl Used {
    /// The refusal when there is nothing that one does with a thing of this kind.
    #[must_use]
    pub fn useless(&self) -> Refusal {
        impossible(format!("there is nothing to do with {}", self.thing))
    }
}

/// What the player reaches for who sent the present command.
///
/// Where both are follows from the state, so no program of a player can say that it is nearer.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when no player sent it, or one who has no body in the world, and when
/// the thing is not in the world, switched off, in another space, or too far away.
pub fn in_reach<E>(change: &Change<'_, E>, thing: FormId) -> Result<Used, Refusal> {
    let player = match change.origin() {
        Origin::Command { source, .. } => player_of(source),
        Origin::Script(_) | Origin::System(_) => None,
    };
    let player = player.ok_or_else(|| impossible("only a player uses something".to_owned()))?;
    let body = body_of(change.read(PLAYERS), player).ok_or_else(no_body)?;
    let positions = change.read(POSITIONS);
    let find = |id| {
        let form = reference::find(change.forms(), id)?;
        let space = space_of(change.forms(), change.read(SPACES), id);
        Some((form.base, space, positions.get(id)?.xyz()))
    };
    let (_, own, from) = find(body).ok_or_else(no_body)?;
    let (base, space, to) =
        find(thing).ok_or_else(|| impossible(format!("{thing} is not in the world")))?;
    if !is_enabled(change.read(DISABLED), thing) {
        return Err(impossible(format!("{thing} is switched off")));
    }
    if space != own {
        return Err(impossible(format!("{thing} is somewhere else")));
    }
    let [x, y, z] = [0, 1, 2].map(|axis| to[axis] - from[axis]);
    // Only sums and products, which are the same on every machine. Two places at the ends of the range are not near.
    if x * x + y * y + z * z > REACH * REACH {
        return Err(impossible(format!("{thing} is out of reach")));
    }
    Ok(Used { body, thing, base })
}

const fn impossible(reason: String) -> Refusal {
    Refusal::Impossible { reason }
}

#[cfg(test)]
mod tests {
    use nvsim_core::CommandSource;
    use nvsim_testkit::cell;
    use nvsim_world::commands::{enable, place};
    use nvsim_world::{Space, WorldCommand};

    use crate::ActorCommand;
    use crate::commands::use_;
    use crate::testing::{ANN, BOB, FIGURE, Game, ROOM, WORLD, id, joins, leaves, made, puts};

    const OTHER_ROOM: u32 = 0x31;

    #[test]
    fn a_player_reaches_what_is_near_in_the_same_room_and_nothing_else() {
        let mut records = WORLD();
        records.push(cell(OTHER_ROOM, None));
        let mut game = Game::of(&[("Base.esm", &[], &records)]);
        let mut places = |room, at| {
            let (base, space) = (id(0, FIGURE), Space::Inside(id(0, room)));
            let command = WorldCommand::from(place::Command { base, space, at });
            game.host(command).unwrap().unwrap()
        };
        let near = places(ROOM, [100.0, -100.0, 140.0]);
        let elsewhere = places(OTHER_ROOM, [0.0; 3]);
        game.host(joins(BOB, 71, [0.0; 3])).unwrap();
        assert_eq!(game.body(BOB), Some(made(2)));
        let uses = |game: &mut Game, source, thing| {
            let command = ActorCommand::from(use_::Command { thing });
            game.does(source, command).unwrap_err()
        };
        let bob = || CommandSource::Peer(BOB);
        // This crate knows no kind of thing, so what is in reach is refused for that.
        let useless = format!("there is nothing to do with {near}");
        assert_eq!(uses(&mut game, bob(), near), useless);
        assert_eq!(
            uses(&mut game, bob(), elsewhere),
            format!("{elsewhere} is somewhere else")
        );
        let nothing = id(0, 0x99);
        assert_eq!(
            uses(&mut game, bob(), nothing),
            format!("{nothing} is not in the world")
        );
        assert_eq!(
            uses(&mut game, CommandSource::Lab, near),
            "only a player uses something"
        );
        for (on, reason) in [
            (false, format!("{near} is switched off")),
            (true, useless.clone()),
        ] {
            let command = WorldCommand::from(enable::Command {
                reference: near,
                on,
            });
            game.host(command).unwrap();
            assert_eq!(uses(&mut game, bob(), near), reason);
        }
        let nobody = "this player has no body in the world";
        assert_eq!(uses(&mut game, CommandSource::Peer(ANN), near), nobody);

        game.host(puts(made(2), [-40.0, 0.0, 0.0])).unwrap();
        let command = || ActorCommand::from(use_::Command { thing: near });
        let refused = game.does(bob(), command()).unwrap_err();
        assert_eq!(refused, format!("{near} is out of reach"));
        game.host(leaves(BOB)).unwrap();
        assert_eq!(game.does(bob(), command()).unwrap_err(), nobody);
    }
}
