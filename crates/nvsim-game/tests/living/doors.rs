// SPDX-License-Identifier: GPL-3.0-only

//! A player uses a door.

use nvdata_resolve::FormId;
use nvsim_actors::commands::use_;
use nvsim_actors::stores::wishes::WISHES;
use nvsim_actors::{ActorCommand, Look};
use nvsim_core::CommandSource;
use nvsim_game::Event;
use nvsim_items::commands::add;
use nvsim_items::{ItemCommand, Thing};
use nvsim_testkit::records::players;
use nvsim_world::commands::enable;
use nvsim_world::stores::spaces::{SPACES, space_of};
use nvsim_world::{Space, WorldCommand, WorldEvent};

use crate::made::cells::WORLD;
use crate::place::{Played, of};
use crate::street::{HOUSE, KEY, VISITOR, comes, door, locked, street};

/// Where the player stands, and the doors around them.
const HERE: [f32; 3] = [1000.0, 1000.0, 0.0];
/// Leads into the house.
const IN: u32 = 0x30;
/// Leads back.
const BACK: u32 = 0x31;
/// Leads into the house, has a lock and belongs to somebody else.
const LOCKED: u32 = 0x32;
/// The same, and belongs to the visitor.
const OWN: u32 = 0x33;
/// Leads to a door that no plugin has.
const NOWHERE: u32 = 0x34;

/// A quarter of a turn to the east, in radians and in steps.
const EAST: (f32, u16) = (std::f32::consts::FRAC_PI_2, 16_384);

fn game() -> (Played, CommandSource) {
    let near = |x: f32| [HERE[0] + x, HERE[1] + 60.0, 0.0];
    let into = |local, x| door(local, near(x), BACK, [100.0, 50.0, 8.0], EAST.0);
    let outside = vec![
        into(IN, 50.0),
        locked(into(LOCKED, 60.0), KEY).sub(b"XOWN", &0x60_u32.to_le_bytes()),
        locked(into(OWN, 70.0), KEY).sub(b"XOWN", &VISITOR.to_le_bytes()),
        door(NOWHERE, near(80.0), 0x99, [0.0; 3], 0.0),
    ];
    let inside = vec![door(
        BACK,
        [100.0, 0.0, 0.0],
        IN,
        [HERE[0] + 20.0, HERE[1], 0.0],
        0.0,
    )];
    let mut game = street(outside, vec![(HOUSE, None, inside)], &[]);
    game.lab(comes(0, HERE));
    (game, players(1).remove(0))
}

fn uses(game: &mut Played, source: &CommandSource, thing: u32) -> Vec<String> {
    let command = use_::Command { thing: of(thing) };
    game.send(source.clone(), ActorCommand::from(command));
    game.tick()
}

fn place(game: &Played, body: FormId) -> (Option<Space>, [f32; 2], Look) {
    let stores = game.stores();
    let space = space_of(stores.forms(), stores.get(SPACES), body);
    let [x, y, _] = game.at(0);
    let asked = stores.get(WISHES).get(body).unwrap();
    (space, [x, y], asked.in_tick(game.now()).look)
}

#[test]
fn a_door_leads_to_the_other_side_in_the_tick_in_which_it_is_used() {
    let (mut game, player) = game();
    let body = game.body(0).unwrap();
    let before = game.game.sim().world().events().end();
    assert_eq!(uses(&mut game, &player, IN), [""; 0]);
    let inside = Some(Space::Inside(of(HOUSE)));
    let turned = Look::level(EAST.1);
    assert_eq!(place(&game, body), (inside, [100.0, 50.0], turned));
    let events = game.game.sim().world().events().since(before).unwrap();
    let crossed = events.filter_map(|record| match &record.event {
        Event::World(WorldEvent::Crossed(crossed)) => Some(crossed.reference),
        _ => None,
    });
    assert_eq!(crossed.collect::<Vec<_>>(), [body]);

    // The door on the other side is near now, and the first one is somewhere else.
    let elsewhere = format!("{} is somewhere else", of(IN));
    assert_eq!(uses(&mut game, &player, IN), [elsewhere]);
    assert_eq!(uses(&mut game, &player, BACK), [""; 0]);
    let outside = Some(Space::World(of(WORLD)));
    let back = (outside, [HERE[0] + 20.0, HERE[1]], Look::level(0));
    assert_eq!(place(&game, body), back);
}

#[test]
fn a_lock_is_asked_before_the_door_leads_through() {
    let (mut game, player) = game();
    let body = game.body(0).unwrap();
    let closed = format!("{} is locked", of(LOCKED));
    assert_eq!(uses(&mut game, &player, LOCKED), [closed]);
    game.lab(ItemCommand::from(add::Command {
        holder: body,
        thing: Thing::plain(of(KEY)),
        count: 1,
    }));
    assert_eq!(uses(&mut game, &player, LOCKED), [""; 0]);
    let inside = Some(Space::Inside(of(HOUSE)));
    assert_eq!(place(&game, body).0, inside);
}

#[test]
fn who_owns_a_door_needs_no_key() {
    let (mut game, player) = game();
    let body = game.body(0).unwrap();
    assert_eq!(uses(&mut game, &player, OWN), [""; 0]);
    assert_eq!(place(&game, body).0, Some(Space::Inside(of(HOUSE))));
}

#[test]
fn a_door_that_is_off_or_leads_nowhere_is_refused() {
    let (mut game, player) = game();
    let nothing = format!("there is nothing to do with {}", of(NOWHERE));
    assert_eq!(uses(&mut game, &player, NOWHERE), [nothing]);
    let (reference, on) = (of(IN), false);
    game.lab(WorldCommand::from(enable::Command { reference, on }));
    let off = format!("{reference} is switched off");
    assert_eq!(uses(&mut game, &player, IN), [off]);
}
