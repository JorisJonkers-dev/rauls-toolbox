// SPDX-License-Identifier: GPL-3.0-only

//! The system that puts the rows of all people together.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, PeerId, SimSystem, StoreKey, SystemId};
use nvsim_world::Position;
use nvsim_world::stores::positions::POSITIONS;

use crate::rows::person::PersonRow;
use crate::stores::persons::PERSONS;
use crate::stores::players::PLAYERS;
use crate::stores::wishes::{WISHES, bodies};
use crate::{Character, Velocity, Wish};

/// What the mover knows of a body at the end of a tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    /// How fast it moved in the world in this tick along X, Y and Z, by the formula in the README. While the world rests
    /// that is nothing, also for a body in the air. Numbers that are no [`Velocity`] are shown as 0.
    pub velocity: [f32; 3],
    /// Whether it stands on something. One that nobody has moved yet does.
    pub on_ground: bool,
}

/// Asks the mover about a body. This crate does not know who moves, so whoever joins the domains answers.
pub type MotionOf<E> = fn(&Change<'_, E>, FormId) -> Motion;

/// Writes the row of everybody in the world. A person of whom nothing changed is not written, and no reader is told.
#[derive(Debug, Clone)]
pub struct Show<E> {
    mover: Access,
    motion: MotionOf<E>,
}

impl<E> Show<E> {
    /// Its name.
    pub const ID: SystemId = SystemId("actors.show");

    /// `mover` states the stores that `motion` reads, and what this system has to run after besides.
    #[must_use]
    pub const fn new(mover: Access, motion: MotionOf<E>) -> Self {
        Self { mover, motion }
    }
}

impl<E> SimSystem<E> for Show<E> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        let access = self.mover.clone().reads(POSITIONS).reads(WISHES);
        access.reads(PLAYERS).writes(PERSONS)
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let (persons, players) = (change.read(PERSONS), change.read(PLAYERS));
        let rows = bodies(change).into_iter().map(|(body, position, wish)| {
            let player = players.get(body).and_then(Character::player);
            let motion = (self.motion)(change, body);
            let row = row(persons.get(body), position, wish, player, motion);
            (body, row)
        });
        let rows = rows.collect();
        put(change, PERSONS, rows);
    }
}

/// Puts these rows in the place of those of the last tick. One that is the same is not written, so no reader is told.
pub(crate) fn put<E, R: PartialEq + 'static>(
    change: &mut Change<'_, E>,
    key: StoreKey<R>,
    mut rows: BTreeMap<FormId, R>,
) {
    let mut gone = Vec::new();
    for (body, before) in change.read(key).iter() {
        match rows.get(&body) {
            Some(row) if row == before => drop(rows.remove(&body)),
            Some(_) => {}
            None => gone.push(body),
        }
    }
    for body in gone {
        change.write(key).remove(body);
    }
    for (body, row) in rows {
        change.write(key).insert(body, row);
    }
}

/// The row after this tick of somebody who had the row `before`, if any.
fn row(
    before: Option<&PersonRow>,
    position: Position,
    wish: Wish,
    player: Option<PeerId>,
    motion: Motion,
) -> PersonRow {
    let mut row = PersonRow::standing(position, wish.look);
    row.velocity = Velocity::new(motion.velocity).unwrap_or_default();
    row.on_ground = motion.on_ground;
    row.player = player;
    if let Some(before) = before {
        row.happened = before.happened;
        let jumps = before.on_ground && !row.on_ground && wish.jump;
        let lands = !before.on_ground && row.on_ground;
        let happened = &mut row.happened;
        happened.jumps = happened.jumps.wrapping_add(jumps.into());
        happened.landings = happened.landings.wrapping_add(lands.into());
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{ANN, BOB, CID, Game, Rest, joins, leaves, made, puts, wants};
    use crate::{Look, Walk};
    use nvsim_core::{CommandSource, ProjectionDelta};

    const AHEAD: Walk = Walk {
        direction: 0,
        share: 255,
    };

    /// A game with ANN and BOB on the ground, whose bodies are the first two references made in play.
    fn two() -> Game {
        let mut game = Game::new();
        game.host(joins(ANN, 70, [0.0; 3])).unwrap();
        game.host(joins(BOB, 71, [50.0, 0.0, 0.0])).unwrap();
        game
    }

    fn says(game: &mut Game, walk: Walk, around: u16, jump: bool) {
        let command = crate::ActorCommand::from(wants(walk, around, jump));
        game.does(CommandSource::Peer(BOB), command).unwrap();
    }

    fn row_of(game: &Game, number: u32) -> PersonRow {
        *game.stores().get(PERSONS).get(made(number)).unwrap()
    }

    fn told(delta: &ProjectionDelta<PersonRow>) -> [Vec<FormId>; 3] {
        let ids = |rows: &[(FormId, PersonRow)]| rows.iter().map(|(id, _)| *id).collect();
        [
            ids(&delta.added),
            ids(&delta.changed),
            delta.removed.clone(),
        ]
    }

    #[test]
    fn a_reader_is_told_of_who_comes_and_moves_and_goes_and_of_nobody_else() {
        let mut game = Game::new();
        let (mut reader, _) = game.sim.world().subscribe::<PersonRow>();
        game.host(joins(ANN, 70, [0.0; 3])).unwrap();
        game.host(joins(BOB, 71, [0.0; 3])).unwrap();
        let mut next = |game: &Game| told(&game.sim.world().project(&mut reader));
        assert_eq!(next(&game), [vec![made(0), made(1)], vec![], vec![]]);
        assert_eq!(row_of(&game, 0).player, Some(ANN));

        says(&mut game, AHEAD, 16_384, false);
        assert_eq!(next(&game), [vec![], vec![made(1)], vec![]]);
        let walks = row_of(&game, 1);
        assert_eq!(walks.position.xyz(), [2.0, 0.0, 0.0]);
        assert_eq!(walks.velocity.xyz(), [120.0, 0.0, 0.0]);
        assert_eq!(walks.look, Look::level(16_384));

        says(&mut game, Walk::STAND, 16_384, false);
        next(&game);
        game.tick();
        assert_eq!(next(&game), [vec![], vec![], vec![]]);
        game.host(leaves(BOB)).unwrap();
        assert_eq!(next(&game), [vec![], vec![], vec![made(1)]]);
    }

    #[test]
    fn a_jump_and_a_landing_are_counted_once_and_a_fall_is_no_jump() {
        let mut game = two();
        let counted = |game: &Game| {
            let happened = row_of(game, 1).happened;
            (happened.jumps, happened.landings)
        };
        says(&mut game, Walk::STAND, 0, true);
        assert_eq!(counted(&game), (1, 0));
        assert!(!row_of(&game, 1).on_ground);
        // Asking again in the air is no second jump.
        says(&mut game, Walk::STAND, 0, true);
        for _ in 0..60 {
            game.tick();
        }
        assert_eq!(counted(&game), (1, 1));
        assert!(row_of(&game, 1).on_ground);

        // Somebody puts the body into the air.
        game.host(puts(made(1), [0.0, 0.0, 30.0])).unwrap();
        assert!(!row_of(&game, 1).on_ground);
        for _ in 0..60 {
            game.tick();
        }
        assert_eq!(counted(&game), (1, 2));
        // Nothing happened to the other one.
        assert_eq!(row_of(&game, 0).happened, crate::Happened::default());
    }

    /// Such as when a session starts from the state of another one. The leaving and the coming are one tick.
    #[test]
    fn who_leaves_and_comes_back_in_one_tick_was_there_all_the_time() {
        let mut game = two();
        says(&mut game, Walk::STAND, 0, true);
        let (mut reader, _) = game.sim.world().subscribe::<PersonRow>();
        for command in [leaves(BOB), joins(CID, 71, [0.0; 3])] {
            game.send(CommandSource::Peer(ANN), command);
        }
        game.tick();
        let delta = game.sim.world().project(&mut reader);
        assert_eq!(told(&delta), [vec![], vec![made(1)], vec![]]);
        let row = row_of(&game, 1);
        assert_eq!((row.player, row.happened.jumps), (Some(CID), 1));
    }

    #[test]
    fn while_the_world_rests_nobody_moves_and_who_joins_is_there() {
        let mut game = two();
        says(&mut game, AHEAD, 0, true);
        let before = row_of(&game, 1);
        assert!(before.velocity.xyz()[2] > 0.0);
        game.host(Rest(true)).unwrap();
        for _ in 0..5 {
            says(&mut game, AHEAD, 900, true);
        }
        let rests = row_of(&game, 1);
        assert_eq!(rests.position, before.position);
        assert_eq!(rests.velocity, Velocity::default());
        assert_eq!((rests.on_ground, rests.look), (false, Look::level(900)));

        game.host(leaves(ANN)).unwrap();
        game.host(joins(ANN, 77, [5.0, 5.0, 0.0])).unwrap();
        assert_eq!(row_of(&game, 2).position.xyz(), [5.0, 5.0, 0.0]);

        // It goes on in the middle of the jump, and nobody has gained a tick or a second jump.
        game.host(Rest(false)).unwrap();
        let after = row_of(&game, 1);
        assert_eq!(after.happened.jumps, 1);
        let [x, y, _] = after.position.xyz();
        let [from_x, from_y, _] = before.position.xyz();
        let way = f64::from(x - from_x).hypot(f64::from(y - from_y));
        assert!((way - 2.0).abs() < 1e-5, "{way}");
    }

    #[test]
    fn a_speed_that_is_no_number_is_shown_as_none() {
        let motion = Motion {
            velocity: [1.0, f32::NAN, 1.0],
            on_ground: true,
        };
        let position = Position::new([0.0; 3]).unwrap();
        let row = row(None, position, Wish::default(), None, motion);
        assert_eq!(row, PersonRow::standing(position, Look::default()));
    }

    #[test]
    fn it_runs_after_the_mover() {
        let game = Game::new();
        let order: Vec<_> = game.sim.world().schedule().order().map(|id| id.0).collect();
        assert_eq!(order, ["actors.show-values", "test.move", "actors.show"]);
    }
}
