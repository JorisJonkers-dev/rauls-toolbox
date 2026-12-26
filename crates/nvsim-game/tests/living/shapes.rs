// SPDX-License-Identifier: GPL-3.0-only

//! What holds a body is as solid as its model says.

use std::f32::consts::FRAC_PI_2;

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::ActorCommand;
use nvsim_actors::commands::use_;
use nvsim_core::CommandSource;
use nvsim_testkit::records::players;
use nvsim_world::WorldCommand;
use nvsim_world::commands::{enable, move_, turn};

use crate::place::{Played, of};
use crate::street::{
    DOOR, FENCE, FLOOR, GATE, HOUSE, LIGHT, ODD, comes, door, locked, stands, street, walks,
};

/// The thing that stands in the way, 100 units to the north of the player.
const THING: u32 = 0x30;
const NORTH: u16 = 0;
const SOUTH: u16 = 32_768;
/// How long somebody walks who comes 350 units far when nothing holds them.
const SECOND: u32 = 60;

/// Two players in the street with this thing. The first walks towards its middle, and the second 120 units to the east.
fn game(thing: RecordSpec) -> (Played, [CommandSource; 2]) {
    let mut game = street(vec![thing], Vec::new(), &[]);
    game.lab(comes(0, [1000.0, 1000.0, 0.0]));
    game.lab(comes(1, [1120.0, 1000.0, 0.0]));
    (game, players(2).try_into().unwrap())
}

fn in_the_way(base: u32) -> RecordSpec {
    stands(THING, base, [1000.0, 1100.0, 0.0], 0.0)
}

/// How far to the north the first player comes who walks towards this thing.
fn comes_to(thing: RecordSpec) -> f32 {
    let (mut game, [one, _]) = game(thing);
    walks_north(&mut game, &one, 0)
}

fn walks_north(game: &mut Played, source: &CommandSource, player: u16) -> f32 {
    walks(game, source, NORTH, SECOND);
    game.at(player)[1]
}

/// The body is 18 units wide to each side, and the thing 5.
fn is_held(y: f32) -> bool {
    (1070.0..1078.0).contains(&y)
}

fn has_passed(y: f32) -> bool {
    y > 1300.0
}

#[test]
fn a_wall_holds_by_its_shape_and_its_open_doorway_lets_through() {
    let (mut game, [one, two]) = game(in_the_way(GATE));
    let y = walks_north(&mut game, &one, 0);
    assert!(has_passed(y), "{y}");
    let y = walks_north(&mut game, &two, 1);
    assert!(is_held(y), "{y}");
}

#[test]
fn light_holds_nobody_and_a_body_that_nobody_can_read_is_a_box() {
    let y = comes_to(in_the_way(LIGHT));
    assert!(has_passed(y), "{y}");
    let y = comes_to(in_the_way(ODD));
    assert!(is_held(y), "{y}");
}

#[test]
fn a_door_to_another_cell_and_a_locked_one_hold_and_any_other_is_a_way() {
    let at = [1000.0, 1100.0, 0.0];
    // 3 units thick to each side.
    let is_held = |y| (1070.0..1080.0).contains(&y);
    let y = comes_to(door(THING, at, 0x99, [0.0; 3], 0.0));
    assert!(is_held(y), "{y}");
    let y = comes_to(locked(in_the_way(DOOR), 0));
    assert!(is_held(y), "{y}");
    let y = comes_to(in_the_way(DOOR));
    assert!(has_passed(y), "{y}");
}

#[test]
fn a_thing_that_is_turned_moved_or_switched_off_holds_nobody_where_it_was() {
    let reference = of(THING);
    let (quarter, away) = ([0.0, 0.0, FRAC_PI_2], [1500.0, 1100.0, 0.0]);
    let changes: [(WorldCommand, WorldCommand); 3] = [
        (
            turn::Command {
                reference,
                to: quarter,
            }
            .into(),
            turn::Command {
                reference,
                to: [0.0; 3],
            }
            .into(),
        ),
        (
            move_::Command {
                reference,
                to: away,
            }
            .into(),
            move_::Command {
                reference,
                to: [1000.0, 1100.0, 0.0],
            }
            .into(),
        ),
        (
            enable::Command {
                reference,
                on: false,
            }
            .into(),
            enable::Command {
                reference,
                on: true,
            }
            .into(),
        ),
    ];
    for (away, back) in changes {
        let name = format!("{away:?}");
        let mut game = street(vec![in_the_way(FENCE)], Vec::new(), &[]);
        game.lab(comes(0, [1060.0, 1000.0, 0.0]));
        let player = players(1).remove(0);
        let y = walks_north(&mut game, &player, 0);
        assert!(is_held(y), "{name}: {y}");
        game.lab(away);
        let y = walks_north(&mut game, &player, 0);
        assert!(has_passed(y), "{name}: {y}");
        game.lab(back);
        walks(&mut game, &player, SOUTH, SECOND);
        let y = game.at(0)[1];
        assert!((1122.0..1130.0).contains(&y), "{name}: {y}");
    }
}

#[test]
fn the_floor_of_a_room_holds_who_came_through_the_door() {
    const IN: u32 = 0x31;
    const BACK: u32 = 0x40;
    let into = door(IN, [1000.0, 1050.0, 0.0], BACK, [100.0, 100.0, 60.0], 0.0);
    let room = vec![
        stands(0x41, FLOOR, [0.0, 0.0, 50.0], 0.0),
        door(BACK, [100.0, 60.0, 50.0], IN, [0.0; 3], 0.0),
    ];
    let mut game = street(vec![into], vec![(HOUSE, None, room)], &[]);
    game.lab(comes(0, [1000.0, 1000.0, 0.0]));
    let thing = of(IN);
    game.send(
        players(1).remove(0),
        ActorCommand::from(use_::Command { thing }),
    );
    game.ticks(60);
    let [x, y, z] = game.at(0);
    assert_eq!([x, y], [100.0, 100.0]);
    assert!((z - 50.0).abs() < 0.5, "{z}");
    assert_eq!(game.game.models().left_out(), []);
}

/// The index of who is where is no state. After a load nothing in the stores says what is different from before it.
#[test]
fn a_load_and_a_join_bring_back_what_a_later_tick_had_switched_off() {
    let mut game = street(vec![in_the_way(FENCE)], Vec::new(), &[]);
    game.lab(comes(0, [1000.0, 1000.0, 0.0]));
    let save = game.game.save().unwrap();
    let player = players(1).remove(0);
    for joins in [false, true] {
        let (reference, on) = (of(THING), false);
        game.lab(WorldCommand::from(enable::Command { reference, on }));
        let y = walks_north(&mut game, &player, 0);
        assert!(has_passed(y), "{y}");
        if joins {
            game.game.join(save.clone()).unwrap();
        } else {
            game.game.load(save.clone()).unwrap();
        }
        let y = walks_north(&mut game, &player, 0);
        assert!(is_held(y), "{y}");
    }
}
