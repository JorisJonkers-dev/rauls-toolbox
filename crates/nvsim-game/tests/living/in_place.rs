// SPDX-License-Identifier: GPL-3.0-only

//! A door that only closes a wall: a player opens and closes it, a lock is asked, it waits until the way is free, a
//! person opens it on his route, two players share one state, and a save keeps it.

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::ActorCommand;
use nvsim_actors::commands::change_value;
use nvsim_actors::commands::use_;
use nvsim_actors::stores::values::ValueChange;
use nvsim_actors::{ActorValue, People};
use nvsim_core::CommandSource;
use nvsim_items::commands::add;
use nvsim_items::{ItemCommand, Thing};
use nvsim_testkit::records::{healthy, players};
use nvsim_world::WorldCommand;
use nvsim_world::commands::open;
use nvsim_world::stores::doors::{DOORS, State};

use crate::made::Drawn;
use crate::made::people::{TRAVEL, TaskSpec, person};
use crate::place::{Played, of};
use crate::street::{GATE, KEY, STREET, comes, stands, street, walks};

/// The object of a door that only closes a wall. Its file is one that `street::model` serves, so the door is solid.
/// The door of `street` itself has no file that is served, and so no body.
const DOORWAY: u32 = 0x58;
/// The object of the person.
const PERSON: u32 = 0x59;
/// Her task.
const ERRAND: u32 = 0x5a;
/// She who walks.
const ANN: u32 = 0x40;
/// What she walks to.
const MARK: u32 = 0x41;
/// The door in the wall.
const IN_PLACE: u32 = 0x60;
/// The wall around it.
const WALL: u32 = 0x61;
/// The object of a wide door in place: its leaf reaches 128 to each side of where it stands.
const WIDE: u32 = 0x5b;
/// The far end of that leaf: 110 from where the door stands, and on the leaf as seen from the south.
const FAR_END: f32 = 622.0;
/// The floor of the street.
const FLOOR: u32 = 0x100;

/// Where the wall and the door stand.
const MIDDLE: [f32; 3] = [512.0, 512.0, 0.0];

/// A street with a wall across it and a door in the wall. When `with_ann` says so, Ann stands south of the wall with a
/// task to the north of it. The door has a lock that the key opens when `locked` says so.
fn game(locked: bool, with_ann: bool) -> Played {
    let floor = Drawn::squares(&["........"; 8], 128.0, [0.0; 3]);
    let mut door = stands(IN_PLACE, DOORWAY, MIDDLE, 0.0);
    if locked {
        door = door.sub(
            b"XLOC",
            &[[25, 0, 0, 0], KEY.to_le_bytes(), [0; 4]].concat(),
        );
    }
    let mut outside = vec![
        floor.record(FLOOR, STREET),
        stands(WALL, GATE, MIDDLE, 0.0),
        door,
    ];
    let mut others = vec![RecordSpec::new(b"DOOR", DOORWAY).sub(b"MODL", b"door.nif\0")];
    if with_ann {
        let mut ann = stands(ANN, PERSON, [512.0, 300.0, 0.0], 0.0);
        ann.sig = *b"ACHR";
        outside.push(ann);
        // Nobody bumps into a key, so one is a good mark.
        outside.push(stands(MARK, KEY, [512.0, 700.0, 0.0], 0.0));
        others.push(healthy(person(PERSON, &[ERRAND]), 50));
        others.push(TaskSpec::new(TRAVEL, (0, MARK, 0)).record(ERRAND));
    }
    street(outside, Vec::new(), &others)
}

/// The state of the door, when play has put it into one.
fn state(game: &Played) -> Option<State> {
    game.stores().get(DOORS).get(of(IN_PLACE)).copied()
}

/// What a player is told when he uses the door.
fn uses(game: &mut Played, source: &CommandSource) -> Vec<String> {
    let command = use_::Command {
        thing: of(IN_PLACE),
    };
    game.send(source.clone(), ActorCommand::from(command));
    game.tick()
}

/// Walks north until the player is at `y` or higher, at most `ticks` ticks.
fn walks_to(game: &mut Played, source: &CommandSource, y: f32, ticks: u32) {
    for _ in 0..ticks / 10 {
        if game.at(0)[1] >= y {
            return;
        }
        walks(game, source, 0, 10);
    }
    panic!("not at {y}: {:?}", game.at(0));
}

/// Whether Ann is at her mark.
fn is_at_mark(game: &Played) -> bool {
    match (where_is(game, ANN), where_is(game, MARK)) {
        (Some([x, y, _]), Some([to_x, to_y, _])) => (x - to_x).hypot(y - to_y) <= 12.0,
        _ => false,
    }
}

/// Where a reference stands.
fn where_is(game: &Played, local: u32) -> Option<[f32; 3]> {
    let stores = game.stores();
    let positions = stores.get(nvsim_world::stores::positions::POSITIONS);
    positions.get(of(local)).map(|at| at.xyz())
}

#[test]
fn a_player_opens_a_locked_door_with_the_key_walks_through_and_closes_it_again() {
    let mut game = game(true, false);
    let player = players(1).remove(0);
    game.lab(comes(0, [512.0, 400.0, 0.0]));
    // The door is locked and starts closed, so it holds him.
    assert_eq!(state(&game), None);
    walks_to(&mut game, &player, 490.0, 200);
    let held = game.at(0)[1];
    assert!(held < 509.0, "held south of the door: {held}");
    let locked = format!("{} is locked", of(IN_PLACE));
    assert_eq!(uses(&mut game, &player), [locked]);
    // With the key it opens.
    let body = game.body(0).unwrap();
    game.lab(ItemCommand::from(add::Command {
        holder: body,
        thing: Thing::plain(of(KEY)),
        count: 1,
    }));
    assert_eq!(uses(&mut game, &player), [""; 0]);
    assert_eq!(state(&game), Some(State::Open));
    // Through, and far enough north that he is not in its way.
    walks_to(&mut game, &player, 600.0, 200);
    assert!(game.at(0)[1] > 515.0, "through: {:?}", game.at(0));
    // From there it closes at once, and holds him again.
    assert_eq!(uses(&mut game, &player), [""; 0]);
    assert_eq!(state(&game), Some(State::Closed));
    walks(&mut game, &player, 32_768, 100);
    let held = game.at(0)[1];
    assert!(
        held > 515.0 && held < 576.0,
        "held north of the door: {held}"
    );
    // And it opens again from the other side.
    assert_eq!(uses(&mut game, &player), [""; 0]);
    assert_eq!(state(&game), Some(State::Open));
}

#[test]
fn a_door_without_a_lock_starts_open_and_a_player_shuts_it() {
    let mut game = game(false, false);
    let player = players(1).remove(0);
    game.lab(comes(0, [512.0, 400.0, 0.0]));
    // Nothing has put it into a state, and it holds nobody.
    assert_eq!(state(&game), None);
    walks_to(&mut game, &player, 600.0, 200);
    assert!(game.at(0)[1] > 515.0, "through: {:?}", game.at(0));
    // Shut from the north, out of its way.
    assert_eq!(uses(&mut game, &player), [""; 0]);
    assert_eq!(state(&game), Some(State::Closed));
    walks(&mut game, &player, 32_768, 100);
    let held = game.at(0)[1];
    assert!(
        held > 515.0 && held < 576.0,
        "held north of the door: {held}"
    );
}

#[test]
fn a_door_that_shall_close_on_a_player_waits_until_he_is_out_of_the_way() {
    let mut game = game(false, false);
    let player = players(1).remove(0);
    // Near enough to be in its way.
    game.lab(comes(0, [512.0, 480.0, 0.0]));
    assert_eq!(uses(&mut game, &player), [""; 0]);
    assert_eq!(state(&game), Some(State::Closing));
    // It is still open, so he walks through.
    walks_to(&mut game, &player, 600.0, 200);
    assert!(game.at(0)[1] > 515.0, "through: {:?}", game.at(0));
    // Out of its way, it closes in the same tick.
    assert_eq!(state(&game), Some(State::Closed));
    walks(&mut game, &player, 32_768, 100);
    let held = game.at(0)[1];
    assert!(
        held > 515.0 && held < 576.0,
        "held north of the door: {held}"
    );
}

#[test]
fn a_person_opens_a_closed_door_on_his_route_and_gets_there() {
    let mut game = game(false, true);
    game.lab(comes(0, [700.0, 300.0, 0.0]));
    // Shut before she comes near, so that she has to open it.
    game.lab(WorldCommand::from(open::Command {
        reference: of(IN_PLACE),
        open: false,
    }));
    assert_eq!(state(&game), Some(State::Closed));
    game.ticks(600);
    assert!(is_at_mark(&game), "Ann is at {:?}", where_is(&game, ANN));
    // She opened it, and nobody closes it behind her.
    assert_eq!(state(&game), Some(State::Open));
}

#[test]
fn a_locked_door_holds_a_person_who_has_no_key() {
    let mut game = game(true, true);
    game.lab(comes(0, [700.0, 300.0, 0.0]));
    game.ticks(600);
    assert!(!is_at_mark(&game));
    // Nobody has put it into a state: it is as its plugin has it, locked and closed.
    assert_eq!(state(&game), None);
}

#[test]
fn two_players_share_one_state_and_a_save_keeps_it() {
    let start = || game(false, false);
    let mut game = start();
    let sources = players(2);
    let (one, other) = (sources[0].clone(), sources[1].clone());
    // Both near the door, and neither in its way.
    game.lab(comes(0, [512.0, 380.0, 0.0]));
    game.lab(comes(1, [512.0, 644.0, 0.0]));
    assert_eq!(uses(&mut game, &one), [""; 0]);
    assert_eq!(state(&game), Some(State::Closed));
    assert_eq!(uses(&mut game, &other), [""; 0]);
    assert_eq!(state(&game), Some(State::Open));
    // A save keeps the state, and another machine agrees with every store.
    let mut loaded = game.loaded(start());
    assert_eq!(state(&loaded), Some(State::Open));
    for tick in 0..60 {
        game.ticks(1);
        loaded.ticks(1);
        assert_eq!(loaded.digests(), game.digests(), "tick {tick}");
    }
    assert_eq!(state(&loaded), state(&game));
}

#[test]
fn a_corpse_in_the_doorway_does_not_hold_the_door() {
    let mut game = game(false, false);
    // The player stands in the way of the door and dies there.
    game.lab(comes(0, [512.0, 480.0, 0.0]));
    let body = game.body(0).unwrap();
    game.lab(ActorCommand::from(change_value::Command {
        person: body,
        value: ActorValue::HEALTH.code(),
        what: ValueChange::Force(0.0),
        by: None,
    }));
    game.ticks(2);
    let health = People::of(game.stores()).now(body, ActorValue::HEALTH);
    assert!(health.is_ok_and(|health| health <= 0.0), "{health:?}");
    // The door is shut although he lies in its way, and it does not wait for him to get up.
    game.lab(WorldCommand::from(open::Command {
        reference: of(IN_PLACE),
        open: false,
    }));
    game.ticks(2);
    assert_eq!(state(&game), Some(State::Closed));
    // One who lives still holds it.
    game.lab(comes(0, [512.0, 480.0, 0.0]));
    game.lab(ActorCommand::from(change_value::Command {
        person: body,
        value: ActorValue::HEALTH.code(),
        what: ValueChange::Force(50.0),
        by: None,
    }));
    game.ticks(2);
    // What is closed stays closed when it is told to close again, also with somebody in it.
    game.lab(shut());
    assert_eq!(state(&game), Some(State::Closed));
    // Opened and told to close, it waits for him.
    game.lab(WorldCommand::from(open::Command {
        reference: of(IN_PLACE),
        open: true,
    }));
    game.lab(shut());
    game.ticks(2);
    assert_eq!(state(&game), Some(State::Closing));
}

#[test]
fn a_locked_door_that_stands_open_is_shut_without_the_key() {
    let mut game = game(true, false);
    let player = players(1).remove(0);
    game.lab(comes(0, [512.0, 600.0, 0.0]));
    // The door has a lock that no key of the player opens, and a rule opens it anyway, as a script does.
    game.lab(WorldCommand::from(open::Command {
        reference: of(IN_PLACE),
        open: true,
    }));
    assert_eq!(state(&game), Some(State::Open));
    // Shutting it asks for no key.
    assert_eq!(uses(&mut game, &player), [""; 0]);
    assert_eq!(state(&game), Some(State::Closed));
    // Opening it again asks for one.
    let locked = format!("{} is locked", of(IN_PLACE));
    assert_eq!(uses(&mut game, &player), [locked]);
}

/// A street with one wide door and no wall. Ann stands at `ann`, and walks to `mark` when there is one.
fn wide(ann: Option<[f32; 3]>, mark: Option<[f32; 3]>) -> Played {
    let floor = Drawn::squares(&["........"; 8], 128.0, [0.0; 3]);
    let mut outside = vec![
        floor.record(FLOOR, STREET),
        stands(IN_PLACE, WIDE, MIDDLE, 0.0),
    ];
    let mut others = vec![RecordSpec::new(b"DOOR", WIDE).sub(b"MODL", b"wide.nif\0")];
    if let Some(at) = ann {
        let mut ann = stands(ANN, PERSON, at, 0.0);
        ann.sig = *b"ACHR";
        outside.push(ann);
        let tasks: &[u32] = if mark.is_some() { &[ERRAND] } else { &[] };
        others.push(healthy(person(PERSON, tasks), 50));
    }
    if let Some(at) = mark {
        outside.push(stands(MARK, KEY, at, 0.0));
        others.push(TaskSpec::new(TRAVEL, (0, MARK, 0)).record(ERRAND));
    }
    street(outside, Vec::new(), &others)
}

/// The command that shuts the door.
fn shut() -> WorldCommand {
    WorldCommand::from(open::Command {
        reference: of(IN_PLACE),
        open: false,
    })
}

#[test]
fn a_player_at_the_far_end_of_a_wide_leaf_holds_the_door_that_he_uses() {
    let mut game = wide(None, None);
    let player = players(1).remove(0);
    game.lab(comes(0, [FAR_END, 482.0, 0.0]));
    assert_eq!(uses(&mut game, &player), [""; 0]);
    assert_eq!(state(&game), Some(State::Closing));
    // It waits as long as he stands there, and closes when he has left.
    game.ticks(60);
    assert_eq!(state(&game), Some(State::Closing));
    walks(&mut game, &player, 32_768, 60);
    assert_eq!(state(&game), Some(State::Closed));
}

#[test]
fn a_player_at_the_far_end_of_a_wide_leaf_holds_the_door_against_the_command() {
    let mut game = wide(None, None);
    game.lab(comes(0, [FAR_END, 482.0, 0.0]));
    game.lab(shut());
    game.ticks(2);
    assert_eq!(state(&game), Some(State::Closing));
}

#[test]
fn a_person_at_the_far_end_of_a_wide_leaf_holds_the_door() {
    let mut game = wide(Some([FAR_END, 482.0, 0.0]), None);
    game.lab(comes(0, [512.0, 200.0, 0.0]));
    game.lab(shut());
    game.ticks(60);
    assert_eq!(state(&game), Some(State::Closing));
}

#[test]
fn a_person_who_walks_at_the_far_end_of_a_wide_leaf_opens_the_door() {
    let mut game = wide(Some([FAR_END, 300.0, 0.0]), Some([FAR_END, 700.0, 0.0]));
    game.lab(comes(0, [512.0, 200.0, 0.0]));
    game.lab(shut());
    assert_eq!(state(&game), Some(State::Closed));
    game.ticks(600);
    assert!(is_at_mark(&game), "Ann is at {:?}", where_is(&game, ANN));
    assert_eq!(state(&game), Some(State::Open));
}
