// SPDX-License-Identifier: GPL-3.0-only

//! A program works out where a body will be before the simulation has moved it.

use nvsim_actors::commands::steer;
use nvsim_actors::rows::person::PersonRow;
use nvsim_actors::stores::persons::PERSONS;
use nvsim_actors::{ActorCommand, Look, Walk};
use nvsim_physics::{Body, CellKey, Motion, step_body};
use nvsim_testkit::records::players;
use nvsim_time::TimeCommand;
use nvsim_time::commands::pause;
use nvsim_world::commands::enable;
use nvsim_world::{Space, WorldCommand};

use crate::place::{Played, of};
use crate::street::{FENCE, GATE, comes, stands, street};

const HERE: [f32; 3] = [1000.0, 1000.0, 0.0];

/// A street with a gate to the north of the player and a fence beside it.
fn game() -> Played {
    let gate = stands(0x30, GATE, [1050.0, 1100.0, 0.0], 0.3);
    let fence = stands(0x31, FENCE, [900.0, 1050.0, 0.0], 1.2);
    let mut played = street(vec![gate, fence], Vec::new(), &[]);
    played.lab(comes(0, HERE));
    played
}

fn row(game: &Played) -> PersonRow {
    let rows = game.stores().get(PERSONS);
    *rows.get(game.body(0).unwrap()).unwrap()
}

#[test]
fn a_body_goes_where_a_program_has_worked_out_that_it_will() {
    let mut game = game();
    let player = players(1).remove(0);
    let body = game.body(0).unwrap();
    let mut held = 0;
    for tick in 0..400_u16 {
        // They walk about, bump into what is there, and jump now and then.
        let steers = steer::Command {
            walk: Walk {
                direction: 0,
                share: 255,
            },
            around: (tick / 40).wrapping_mul(9000),
            up: 0,
            jump: tick % 90 == 5,
        };
        let wish = nvsim_actors::Wish {
            walk: steers.walk,
            look: Look::level(steers.around),
            jump: steers.jump,
        };
        let wish = nvsim_physics::Wish {
            walk: wish.over_ground(),
            jump: wish.jump,
        };
        let before = row(&game);
        let ahead = {
            let moves = game.game.mover_of(body).unwrap();
            let motion = Motion {
                speed: before.velocity.xyz(),
                on_ground: before.on_ground,
            };
            let at = before.position.xyz();
            let cell = CellKey::at(moves.space, moves.room, at).unwrap();
            let solids = moves.around(cell);
            step_body(
                Body { at, motion },
                wish,
                &moves.rules,
                moves.seconds,
                &solids,
            )
        };
        game.send(player.clone(), ActorCommand::from(steers));
        game.ticks(1);
        let after = row(&game);
        let speed = after.velocity.xyz();
        let is_so = (after.position.xyz(), speed, after.on_ground);
        let expected = (ahead.at, ahead.motion.speed, ahead.motion.on_ground);
        assert_eq!(is_so, expected, "tick {tick}");
        held += u32::from(after.on_ground && speed[0].hypot(speed[1]) < 300.0);
    }
    assert!(held > 20, "they never bump into anything");
}

/// Whoever draws the rain asks where it ends, also while the world rests.
#[test]
fn a_program_knows_what_stands_around_a_place() {
    let mut game = game();
    let space = game.game.mover_of(game.body(0).unwrap()).unwrap().space;
    let roofs = |game: &Played| game.game.roofs_around(Space::World(space), HERE);
    let before = roofs(&game);
    let top = before.top([1050.0, 1100.0]).unwrap();
    assert!(top > 50.0 && top < 500.0, "{top}");
    assert_eq!(before.top([1000.0, 400.0]), None);
    game.lab(TimeCommand::from(pause::Command { on: true }));
    assert_eq!(roofs(&game), before);
    // The gate is gone.
    let (reference, on) = (of(0x30), false);
    game.lab(TimeCommand::from(pause::Command { on: false }));
    game.lab(WorldCommand::from(enable::Command { reference, on }));
    let after = roofs(&game);
    assert_ne!(after, before);
    assert_eq!(after.top([1050.0, 1100.0]), None);
    // Nothing is where no cell can be.
    let nowhere = game.game.roofs_around(Space::World(space), [f32::NAN; 3]);
    assert_eq!(nowhere.top([1050.0, 1100.0]), None);
}

#[test]
fn nobody_moves_a_body_that_rests_is_off_or_is_none() {
    let mut game = game();
    let body = game.body(0).unwrap();
    assert_eq!(game.game.mover_of(of(0x30)).map(|it| it.space), None);
    let moves = |game: &Played| game.game.mover_of(body).is_some();
    assert!(moves(&game));
    let pauses = |on| TimeCommand::from(pause::Command { on });
    game.lab(pauses(true));
    assert!(!moves(&game));
    game.lab(pauses(false));
    assert!(moves(&game));
    let (reference, on) = (body, false);
    game.lab(WorldCommand::from(enable::Command { reference, on }));
    assert!(!moves(&game));
}
