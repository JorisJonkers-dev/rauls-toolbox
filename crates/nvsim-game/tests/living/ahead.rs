// SPDX-License-Identifier: GPL-3.0-only

//! A program works out where a body will be before the simulation has moved it.

use nvsim_actors::commands::steer;
use nvsim_actors::rows::person::PersonRow;
use nvsim_actors::stores::persons::PERSONS;
use nvsim_actors::{ActorCommand, Look, Walk};
use nvsim_game::Walls;
use nvsim_physics::{Body, CellKey, Motion, step_body};
use nvsim_testkit::records::players;
use nvsim_time::TimeCommand;
use nvsim_time::commands::pause;
use nvsim_world::commands::enable;
use nvsim_world::{Space, WorldCommand};

use crate::place::{Played, of};
use crate::street::{DOOR, FENCE, GATE, comes, outside, stands, street};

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

/// Whoever draws a lamp asks where its light ends.
#[test]
fn light_ends_on_what_stands_there_and_on_a_door_that_holds_nobody() {
    // The gate is a hundred units to the north of the lamp, with a door in its doorway. Behind it is a fence.
    let frame = stands(0x30, GATE, [1000.0, 1100.0, 0.0], 0.0);
    let door = stands(0x31, DOOR, [1000.0, 1100.0, 0.0], 0.0);
    let fence = stands(0x32, FENCE, [1000.0, 1300.0, 0.0], 0.0);
    let mut game = street(vec![frame, door, fence], Vec::new(), &[]);
    game.lab(comes(0, HERE));
    game.ticks(1);
    let lamp = [1000.0, 1000.0, 80.0];
    // No body bumps into the door, so no tick has read its model. Whoever asks does not read it either.
    let late = game.game.models().late();
    let unread = game.game.walls_around(outside(), lamp).unwrap_err();
    let paths: Vec<_> = unread.paths().collect();
    assert_eq!(paths.len(), 1, "{paths:?}");
    unread.read();
    let walls = |game: &Played| game.game.walls_around(outside(), lamp).unwrap();
    let before = walls(&game);
    assert_eq!(game.game.models().late(), late);
    let to = |walls: &Walls, lamp_is: u32, [x, y]: [f32; 2]| {
        let length = x.hypot(y);
        let far = walls.sight(of(lamp_is), lamp, 1000.0);
        far.far([x / length, y / length, 0.0])
            .map(|far| (far * y / length).round())
    };
    // The place of a body does not count: whoever stands at the lamp is no wall.
    assert_eq!(to(&before, 0x99, [0.0, 1.0]), Some(97.0), "the door");
    assert_eq!(to(&before, 0x99, [1.0, 1.0]), Some(95.0), "the gate");
    assert_eq!(to(&before, 0x99, [0.0, -1.0]), None);
    // A lamp is not in its own way.
    assert_eq!(to(&before, 0x31, [0.0, 1.0]), Some(295.0), "the fence");
    // As long as nothing moves they are the same, also while the world rests.
    game.lab(TimeCommand::from(pause::Command { on: true }));
    assert_eq!(walls(&game), before);
    game.lab(TimeCommand::from(pause::Command { on: false }));
    let (reference, on) = (of(0x31), false);
    game.lab(WorldCommand::from(enable::Command { reference, on }));
    let after = walls(&game);
    assert_ne!(after, before);
    assert_eq!(
        to(&after, 0x99, [0.0, 1.0]),
        Some(295.0),
        "through the doorway"
    );
    // Nothing is where no cell can be.
    let nowhere = game.game.walls_around(outside(), [f32::NAN; 3]).unwrap();
    assert_eq!(to(&nowhere, 0x99, [0.0, 1.0]), None);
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
