// SPDX-License-Identifier: GPL-3.0-only

//! What can happen to a reference, all of it in one game: on two machines, through a save, and with a body that goes
//! through a door.

use std::fmt::Debug;

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{
    Access, Change, DomainSection as _, Precision, Schedule, SimLoop, SimSystem, SimWorld, Stores,
    SystemId, TickClock,
};
use nvsim_testkit::{cell, placed};

use crate::commands::{enable, move_, turn};
use crate::rows::reference::ReferenceRow;
use crate::stores::attended::ATTENDED;
use crate::stores::disabled::DISABLED;
use crate::stores::positions::POSITIONS;
use crate::stores::spaces::{SPACES, behind, send_reference, space_of};
use crate::stores::turns::TURNS;
use crate::testing::{
    Game, Open, id, leading, send, small_world, standing, switched_off, with_parent,
};
use crate::{Around, Attend, Body, Space, Stand, WorldCommand, WorldEvent, WorldSection};

/// Somebody who plays.
const BODY: u32 = 0x30;
/// A door out of doors.
const DOOR: u32 = 0x31;
/// A lamp that is off, and one that is its opposite.
const LAMP: u32 = 0x32;
const OTHER: u32 = 0x33;
const NEAR: u32 = 0x20;
const ROOM: u32 = 3;

/// The body as another domain would answer: from the stores.
struct Player;

impl Around<WorldEvent> for Player {
    fn access(&self, access: Access) -> Access {
        access.reads(POSITIONS).reads(SPACES)
    }

    fn players(&self, change: &Change<'_, WorldEvent>) -> Vec<Body> {
        let id = id(0, BODY);
        let space = space_of(change.forms(), change.read(SPACES), id).unwrap();
        let at = *change.read(POSITIONS).get(id).unwrap();
        vec![Body { id, space, at }]
    }
}

/// Goes through the door in the third tick, as a system that has nothing to do with scripts.
struct Goes;

impl SimSystem<WorldEvent> for Goes {
    fn id(&self) -> SystemId {
        SystemId("goes")
    }

    fn access(&self) -> Access {
        let access = Access::new().reads(DISABLED);
        access.writes(POSITIONS).writes(TURNS).writes(SPACES)
    }

    fn run(&self, change: &mut Change<'_, WorldEvent>) {
        if change.tick().0 == 3 {
            let door = behind(change, id(0, DOOR)).unwrap();
            send_reference(change, id(0, BODY), door.space, door.at).unwrap();
        }
    }
}

fn game() -> Game {
    let there = |local| placed(local, 7, [10.0; 3]);
    let out = Stand::turned([-50.0, 0.0, 8.0], [0.0, 0.0, 3.0]);
    let held: Vec<RecordSpec> = vec![
        standing(*b"ACHR", BODY, 7, [10.0; 3]),
        leading(there(DOOR), 0x13, out),
        switched_off(there(LAMP)),
        with_parent(there(OTHER), LAMP, true),
    ];
    let game = small_world(vec![(cell(NEAR, Some([0, 0])), held)]);
    assert_eq!(game.problems, []);
    game
}

fn looped(stores: Stores) -> SimLoop<WorldCommand, WorldEvent> {
    let attend = Attend::new(Player, stores.forms());
    let systems: [Box<dyn SimSystem<WorldEvent>>; 2] = [Box::new(Goes), Box::new(attend)];
    let schedule = Schedule::new(systems).unwrap();
    let apply = |command: &WorldCommand, change: &mut Change<'_, WorldEvent>| command.apply(change);
    let world = SimWorld::new(stores, schedule, apply, Open, 4).unwrap();
    SimLoop::new(world, TickClock::default(), Vec::new())
}

/// What is asked for in these ticks.
fn asked() -> Vec<(u64, WorldCommand)> {
    let [body, lamp, other] = [BODY, LAMP, OTHER].map(|local| id(0, local));
    let moves = |reference, to| move_::Command { reference, to }.into();
    let turns = |reference, to| turn::Command { reference, to }.into();
    let switches = |reference, on| enable::Command { reference, on }.into();
    vec![
        (1, switches(lamp, true)),
        (1, turns(other, [0.0, 1.0, 0.25])),
        (2, moves(body, [20.0, 30.0, 10.0])),
        (4, turns(body, [0.0, 0.0, -1.0])),
        (6, switches(lamp, false)),
        (6, moves(other, [0.0; 3])),
    ]
}

/// Makes this tick with what is asked for in it, and gives the hash after it.
fn tick(sim: &mut SimLoop<WorldCommand, WorldEvent>, number: u64) -> impl PartialEq + Debug {
    for (seq, (tick, command)) in (1..).zip(asked()) {
        if tick == number {
            send(sim, seq, command);
        }
    }
    sim.run(1, |_| ());
    assert_eq!(sim.world().tick().0, number);
    sim.world().hash(Precision::Exact)
}

#[test]
fn two_machines_agree_in_every_tick_and_so_does_one_that_loads_a_save() {
    let (one, two) = (game(), game());
    let [mut here, mut there] = [&one, &two].map(|game| looped(game.stores()));
    for number in 1..=4 {
        assert_eq!(
            tick(&mut here, number),
            tick(&mut there, number),
            "{number}"
        );
    }
    let stores = here.world().stores();
    let section = WorldSection::of(stores, &one.keys(), WorldSection::default()).unwrap();
    let mut stores = two.stores();
    let asleep = section.restore(&mut stores, &two.keys());
    assert_eq!(asleep, WorldSection::default());
    let mut loaded = looped(two.stores());
    loaded.load(here.core(), stores);
    let hash = |sim: &SimLoop<_, _>| sim.world().hash(Precision::Exact);
    assert_eq!(hash(&loaded), hash(&here));
    for number in 5..=7 {
        let hash = tick(&mut here, number);
        assert_eq!(tick(&mut there, number), hash, "{number}");
        assert_eq!(tick(&mut loaded, number), hash, "{number}");
    }
}

#[test]
fn whoever_goes_through_a_door_attends_the_room_behind_it_in_the_same_tick() {
    let mut sim = looped(game().stores());
    let (mut reader, _) = sim.world().subscribe::<ReferenceRow>();
    let attended = |sim: &SimLoop<_, _>| -> Vec<_> {
        let attended = sim.world().stores().get(ATTENDED).iter();
        attended.map(|(cell, _)| cell).collect()
    };
    for number in 1..=2 {
        tick(&mut sim, number);
        assert_eq!(attended(&sim), [id(0, NEAR)]);
    }
    let from = sim.world().events().end();
    sim.world().project(&mut reader);
    tick(&mut sim, 3);
    assert_eq!(attended(&sim), [id(0, ROOM)]);
    let changed = sim.world().project(&mut reader).changed;
    let [(who, row)] = &changed[..] else {
        panic!("{changed:?}")
    };
    assert_eq!(*who, id(0, BODY));
    assert_eq!(row.space, Some(Space::Inside(id(0, ROOM))));
    assert_eq!(row.position.xyz(), [-50.0, 0.0, 8.0]);
    assert_eq!(row.turn.radians(), [0.0, 0.0, 3.0]);
    let said = sim.world().events().since(from).unwrap();
    let said: Vec<_> = said.map(|record| record.event.name()).collect();
    assert_eq!(said, ["crossed", "cell_left", "cell_reached"]);
}
