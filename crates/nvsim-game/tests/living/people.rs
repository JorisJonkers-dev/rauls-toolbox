// SPDX-License-Identifier: GPL-3.0-only

//! People of the plugins do their tasks.

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::commands::change_value;
use nvsim_actors::stores::values::ValueChange;
use nvsim_actors::{ActorCommand, ActorValue};
use nvsim_game::{Command, Floor};
use nvsim_items::commands::add;
use nvsim_items::{ItemCommand, Thing};
use nvsim_testkit::records::{Whom, asks, healthy};
use nvsim_time::TimeCommand;
use nvsim_time::commands::pause;
use nvsim_world::commands::enable;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{Space, WorldCommand};

use crate::made::Drawn;
use crate::made::cells::Cell;
use crate::made::people::{TRAVEL, TaskSpec, person};
use crate::place::{Played, of};
use crate::street::{
    FLOOR, HOUSE, KEY, STREET, comes, comes_inside, door, outside, space, stands, street,
};

/// The room behind the second door.
pub const SHOP: u32 = 0x12;
/// She lives in the house.
pub const ANN: u32 = 0x40;
const PERSON: u32 = 0x5a;
/// Her task: she goes to the counter in the shop.
pub const ERRAND: u32 = 0x5b;
/// Another one: she goes to the window of the house.
const LOOK_OUT: u32 = 0x5c;
pub const COUNTER: u32 = 0x41;
const WINDOW: u32 = 0x42;
/// From the house into the street, and the other side of that doorway.
const OUT: u32 = 0x30;
const FROM_HOUSE: u32 = 0x31;
/// From the street into the shop, and the other side.
const IN: u32 = 0x32;
const FROM_SHOP: u32 = 0x33;

/// The side of a square of ground.
const SIDE: f32 = 128.0;

/// A person who stands in the house, with these tasks.
fn ann() -> RecordSpec {
    let mut ann = stands(ANN, PERSON, [400.0, 400.0, 0.0], 0.0);
    ann.sig = *b"ACHR";
    ann
}

/// The way to a mark.
pub fn to(mark: u32) -> TaskSpec {
    TaskSpec::new(TRAVEL, (0, mark, 0))
}

/// A room of four squares to each side with a door in the middle of its south.
fn room(cell: u32, mesh: u32, door: RecordSpec, others: Vec<RecordSpec>) -> Cell {
    let mut floor = Drawn::squares(&["...."; 4], SIDE, [0.0; 3]);
    floor.doors = vec![(door.form_id, floor.at(2, 0)[0])];
    let ground = stands(mesh + 0x10, FLOOR, [256.0, 256.0, 0.0], 0.0);
    let held = [vec![floor.record(mesh, cell), ground, door], others].concat();
    (cell, None, held)
}

/// A house and a shop in one street, and Ann with these tasks, the first one first.
fn town(tasks: &[RecordSpec]) -> Played {
    let (outside, rooms, others) = things(tasks);
    street(outside, rooms, &others)
}

/// What is in that street and in its rooms, and what else is in the plugin.
pub fn things(tasks: &[RecordSpec]) -> (Vec<RecordSpec>, Vec<Cell>, Vec<RecordSpec>) {
    // The doors of the street are in walls to the north of it, 900 units from each other.
    let mut pavement = Drawn::squares(&["........"; 2], SIDE, [1000.0, 900.0, 0.0]);
    pavement.doors = vec![
        (FROM_HOUSE, pavement.at(0, 1)[1]),
        (IN, pavement.at(7, 1)[1]),
    ];
    let outside = vec![
        pavement.record(0x100, STREET),
        door(
            FROM_HOUSE,
            [1064.0, 1150.0, 0.0],
            OUT,
            [256.0, 60.0, 0.0],
            0.0,
        ),
        door(
            IN,
            [1960.0, 1150.0, 0.0],
            FROM_SHOP,
            [256.0, 60.0, 0.0],
            0.0,
        ),
    ];
    let out = door(
        OUT,
        [256.0, 10.0, 0.0],
        FROM_HOUSE,
        [1064.0, 1090.0, 0.0],
        0.0,
    );
    let from_shop = door(
        FROM_SHOP,
        [256.0, 10.0, 0.0],
        IN,
        [1960.0, 1090.0, 0.0],
        0.0,
    );
    // Nobody bumps into a key, so one is a good mark.
    let mark = |local, x, y| stands(local, KEY, [x, y, 0.0], 0.0);
    let rooms = vec![
        room(HOUSE, 0x101, out, vec![ann(), mark(WINDOW, 100.0, 400.0)]),
        room(SHOP, 0x102, from_shop, vec![mark(COUNTER, 400.0, 400.0)]),
    ];
    let ids: Vec<_> = tasks.iter().map(|task| task.form_id).collect();
    let others = [tasks, &[healthy(person(PERSON, &ids), 50)]].concat();
    (outside, rooms, others)
}

/// Whoever draws a lamp asks which floor its light can fall on.
#[test]
fn the_floor_around_a_lamp_is_where_people_walk() {
    let game = town(&[]);
    let floor = |space, reach| -> Vec<Floor> {
        let lamp = [256.0, 256.0, 100.0];
        if let Err(models) = game.game.walls_around(space, lamp) {
            models.read();
        }
        let walls = game.game.walls_around(space, lamp).unwrap();
        walls.floor(lamp, reach).collect()
    };
    let area = |floor: &[Floor]| floor.iter().map(|one| one.area).sum::<f32>();
    let house = Space::Inside(of(HOUSE));
    let whole = floor(house, 1000.0);
    assert!((area(&whole) - 512.0 * 512.0).abs() < 1.0);
    assert!(
        whole
            .iter()
            .all(|one| one.at[2] == 0.0 && one.at[0] < 512.0)
    );
    // The four squares at the lamp, and the street has none here.
    assert_eq!(floor(house, 50.0).len(), 8);
    assert_eq!(floor(outside(), 50.0), []);

    // A large piece has several places on it, and they share its area.
    let square = Drawn::squares(&["."], 512.0, [0.0; 3]);
    let game = street(vec![square.record(0x100, STREET)], Vec::new(), &[]);
    let lamp = [0.0, 0.0, 100.0];
    let walls = game.game.walls_around(outside(), lamp).unwrap();
    let large: Vec<_> = walls.floor(lamp, 1000.0).collect();
    // Half of a square has 131,072 square units, so it is cut into four by four parts.
    assert_eq!(large.len(), 32);
    assert!(large.iter().all(|one| (one.area - 8192.0).abs() < 0.1));
    let middle = large.iter().map(|one| one.at[0]).sum::<f32>() / 32.0;
    assert!((middle - 256.0).abs() < 0.1, "{middle}");
    assert!((area(&large) - 512.0 * 512.0).abs() < 1.0);
}

fn place(game: &Played, reference: u32) -> [f32; 3] {
    let positions = game.stores().get(POSITIONS);
    positions.get(of(reference)).unwrap().xyz()
}

fn is_at(game: &Played, mark: u32) -> bool {
    let ([x, y, _], [to_x, to_y, _]) = (place(game, ANN), place(game, mark));
    space(game, ANN) == space(game, mark) && (x - to_x).hypot(y - to_y) <= 12.0
}

/// Whether she is somewhere else after so many ticks. Nobody moves a body that stands, not even a little.
fn moves(game: &mut Played, ticks: u32) -> bool {
    let bits = |game: &Played| place(game, ANN).map(f32::to_bits);
    let before = bits(game);
    game.ticks(ticks);
    bits(game) != before
}

#[test]
fn somebody_walks_from_one_house_into_another_and_a_save_on_the_way_changes_nothing() {
    let start = || town(&[to(COUNTER).record(ERRAND)]);
    let mut game = start();
    game.lab(comes_inside(0, HOUSE, [100.0, 300.0, 0.0]));
    game.lab(comes(1, [1500.0, 700.0, 0.0]));
    game.lab(comes_inside(2, SHOP, [100.0, 300.0, 0.0]));
    game.ticks(300);
    assert_eq!(space(&game, ANN), Some(outside()));

    let mut loaded = game.loaded(start());
    for tick in 0..450 {
        game.ticks(1);
        loaded.ticks(1);
        assert_eq!(loaded.digests(), game.digests(), "tick {tick}");
    }
    assert!(is_at(&game, COUNTER), "{:?}", place(&game, ANN));
}

#[test]
fn nobody_does_anything_while_the_world_rests_or_far_from_every_player() {
    let mut game = town(&[to(COUNTER).record(ERRAND)]);
    game.lab(comes(0, [1500.0, 700.0, 0.0]));
    assert!(!moves(&mut game, 30), "nobody is in the house");
    game.lab(comes_inside(1, HOUSE, [100.0, 300.0, 0.0]));
    assert!(moves(&mut game, 30));
}

#[test]
fn nobody_goes_through_a_door_that_is_switched_off_by_then() {
    let mut game = town(&[to(COUNTER).record(ERRAND)]);
    game.lab(comes_inside(0, HOUSE, [100.0, 300.0, 0.0]));
    assert!(moves(&mut game, 30));
    let inside = Some(Space::Inside(of(HOUSE)));
    let switches = |on, game: &mut Played| {
        let reference = of(OUT);
        game.lab(WorldCommand::from(enable::Command { reference, on }));
    };
    switches(false, &mut game);
    game.ticks(300);
    assert_eq!(space(&game, ANN), inside);
    // She has given up by now and tries again after a while.
    switches(true, &mut game);
    game.ticks(900);
    assert_eq!(space(&game, ANN), Some(outside()));
}

#[test]
fn whoever_is_switched_off_or_dead_does_nothing() {
    let mut game = town(&[to(COUNTER).record(ERRAND)]);
    game.lab(comes_inside(0, HOUSE, [100.0, 300.0, 0.0]));
    assert!(moves(&mut game, 30));
    let pauses = |on| Command::from(TimeCommand::from(pause::Command { on }));
    let switches = |on| {
        let reference = of(ANN);
        Command::from(WorldCommand::from(enable::Command { reference, on }))
    };
    for (stops, goes_on) in [
        (pauses(true), pauses(false)),
        (switches(false), switches(true)),
    ] {
        game.lab(stops.clone());
        assert!(!moves(&mut game, 30), "{stops:?}");
        game.lab(goes_on.clone());
        assert!(moves(&mut game, 30), "{goes_on:?}");
    }
    let dies = change_value::Command {
        person: of(ANN),
        value: ActorValue::HEALTH.code(),
        what: ValueChange::Damage(1000.0),
        by: None,
    };
    game.lab(ActorCommand::from(dies));
    // She falls down, and then she lies there.
    game.ticks(420);
    assert!(!moves(&mut game, 30));
}

#[test]
fn a_condition_of_a_task_asks_the_person_and_any_player_who_is_here() {
    let has_key = |whom| asks(whom, 47, [KEY, 0], 1.0);
    let task = |whom| to(WINDOW).record(LOOK_OUT).sub(b"CTDA", &has_key(whom));
    for whom in [Whom::Speaker, Whom::Player] {
        let mut game = town(&[task(whom)]);
        game.lab(comes_inside(0, HOUSE, [100.0, 300.0, 0.0]));
        game.lab(comes(1, [1500.0, 700.0, 0.0]));
        assert!(!moves(&mut game, 301), "nobody has the key");
        let holder = match whom {
            Whom::Speaker => of(ANN),
            Whom::Player => game.body(1).unwrap(),
        };
        game.lab(ItemCommand::from(add::Command {
            holder,
            thing: Thing::plain(of(KEY)),
            count: 1,
        }));
        // She looks again every five seconds.
        game.ticks(301 + 130);
        assert!(is_at(&game, WINDOW), "{:?}", place(&game, ANN));
    }
}
