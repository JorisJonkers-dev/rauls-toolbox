// SPDX-License-Identifier: GPL-3.0-only

//! A machine whose state differs is put right.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Place, ShardId, SimSystem, SystemId, Tick};
use nvsim_game::Event;
use nvsim_net::{Copied, Hashes, Message, Piece, RepairRequest, ShardName, Wanted, WhyOver};
use nvsim_physics::{
    Body, CellKey, Contents, Motion, Rules, Solids, Thing, Wish, seconds_per_tick, step_body,
};
use nvsim_testkit::{Weather, systems};
use nvsim_world::Position;
use nvsim_world::stores::positions::POSITIONS;

use crate::testing::{
    Pair, REFERENCES, ROOM, Table, Wrong, at, busy_game, first_place, game, hosts, id, joins,
    moved, reference, state, tell,
};
use crate::{HostSetup, Numbers, Outcome, Repair, Repaired, SessionEvent};

fn cell(x: i32) -> ShardId {
    ShardId {
        store: POSITIONS.id(),
        place: Place::Cell { x, y: 0 },
    }
}

/// The repairs that a machine told.
fn repairs(said: &[SessionEvent]) -> Vec<Repair> {
    let repair = |event: &SessionEvent| match event {
        SessionEvent::Repaired(repair) => Some(repair.clone()),
        _ => None,
    };
    said.iter().filter_map(repair).collect()
}

/// Host and peers end with the same bits in the same tick.
fn all_equal(table: &mut Table) {
    let states = table.states();
    assert!(states.iter().all(|state| *state == states[0]), "{states:?}");
}

#[test]
fn one_wrong_value_is_found_and_repaired_and_nothing_else_changes() {
    let mut table = Table::new(11, Weather::STORM, game(Vec::new()), hosts());
    let good = table.add(game(Vec::new()));
    let wrong = Wrong {
        first: Tick(100),
        every: 0,
        references: vec![reference(5)],
        by: 40.0,
    };
    let bad = table.add(game(vec![Box::new(wrong)]));
    // The players move what stands elsewhere.
    let others: Vec<_> = (8..REFERENCES).map(reference).collect();
    table.play(Duration::from_secs(10), &others);

    let [repair] = &repairs(&table.seats[bad].said)[..] else {
        panic!("{:?}", table.seats[bad].said);
    };
    // The second comparison after the change asks for it, and the answer takes about a round trip.
    assert!((Tick(120)..Tick(160)).contains(&repair.tick), "{repair}");
    let shards = [(cell(1), 1)].into();
    let (written, removed) = (1, 0);
    let what = Repaired::Shards {
        shards,
        written,
        removed,
    };
    assert_eq!(repair.what, what);
    let told = format!(
        "repair 1 after tick {}: 1 values written and 0 removed in world.positions in the cell 1, 0",
        repair.tick
    );
    assert_eq!(repair.to_string(), told);
    assert_eq!(repairs(&table.seats[good].said), []);

    all_equal(&mut table);
    let bad = table.seats[bad].session.simulation();
    assert_eq!(at(bad, reference(5)), Some(first_place(5)));
    // The repair sent no event, and it is a change of this one reference, which no command moved.
    let host = table.seats[0].session.simulation();
    let ends = [host, bad].map(|simulation| simulation.sim().world().events().end());
    assert_eq!(ends[0], ends[1]);
    let marks = |simulation: &nvsim_game::Simulation| -> BTreeMap<_, _> {
        let positions = simulation.sim().world().stores().get(POSITIONS);
        let ids = positions.iter().map(|(id, _)| id);
        ids.map(|id| (id, positions.mark(id).cloned())).collect()
    };
    let (mut expected, mut found) = (marks(host), marks(bad));
    let of_host = expected.remove(&reference(5));
    assert_ne!(found.remove(&reference(5)), of_host);
    assert_eq!(found, expected);
}

#[test]
fn a_value_in_the_wrong_cell_goes_back_to_its_own() {
    let mut table = Table::new(12, Weather::FINE, game(Vec::new()), hosts());
    let wrong = Wrong {
        first: Tick(50),
        every: 0,
        references: vec![reference(4)],
        by: 2048.0,
    };
    let bad = table.add(game(vec![Box::new(wrong)]));
    table.run(Duration::from_secs(3));
    let repairs = repairs(&table.seats[bad].said);
    let shards = [(cell(1), 1), (cell(2), 1)].into();
    let (written, removed) = (1, 0);
    let what = Repaired::Shards {
        shards,
        written,
        removed,
    };
    assert_eq!(repairs.len(), 1);
    assert_eq!(repairs[0].what, what);
    all_equal(&mut table);
}

/// Many shards differ at once, so the whole state is copied. The machine plays on meanwhile.
#[test]
fn too_much_that_differs_ends_with_a_copy_of_the_whole_state() {
    let numbers = Numbers {
        shards_at_once: 4,
        ..Numbers::default()
    };
    let setup = HostSetup { numbers, ..hosts() };
    // The copy takes some seconds.
    let slow = Weather {
        bulk_per_second: 700,
        ..Weather::STORM
    };
    let mut table = Table::new(13, Weather::STORM, game(Vec::new()), setup);
    let every: Vec<_> = (0..REFERENCES).map(reference).collect();
    let wrong = Wrong {
        first: Tick(100),
        every: 0,
        references: every.clone(),
        by: 3.0,
    };
    let bad = table.add(game(vec![Box::new(wrong)]));
    table.net.set_weather(slow);
    let end = Duration::from_secs(8);
    let mut longest = Duration::ZERO;
    while table.net.now() < end {
        table.play(Duration::from_millis(20), &every);
        let now = table.net.now();
        if now > Duration::from_secs(1) {
            longest = longest.max(table.peer(bad).waits(now).unwrap_or_default());
        }
    }
    let repairs = repairs(&table.seats[bad].said);
    assert_eq!(repairs.len(), 1);
    assert_eq!(repairs[0].what, Repaired::Whole);
    assert!(repairs[0].to_string().ends_with(": the whole state"));
    assert!(
        longest < Duration::from_millis(500),
        "it stood for {longest:?}"
    );
    all_equal(&mut table);
    // The ticks after the copy were made twice, and every command has one answer all the same.
    let mut answers = BTreeMap::new();
    for event in &table.seats[bad].said {
        if let SessionEvent::Answered { seq, outcome } = event {
            assert!(matches!(outcome, Outcome::Answer(_)));
            assert_eq!(answers.insert(seq, outcome), None);
        }
    }
    assert!(answers.len() > 50);
}

#[test]
fn a_copy_that_takes_too_long_ends_the_session() {
    let numbers = Numbers {
        shards_at_once: 0,
        batches_kept: 300,
        ..Numbers::default()
    };
    let setup = HostSetup { numbers, ..hosts() };
    let slow = Weather {
        bulk_per_second: 50,
        ..Weather::FINE
    };
    let mut table = Table::new(16, Weather::FINE, game(Vec::new()), setup);
    let wrong = Wrong {
        first: Tick(50),
        every: 0,
        references: vec![reference(0)],
        by: 5.0,
    };
    let bad = table.add(game(vec![Box::new(wrong)]));
    table.net.set_weather(slow);
    table.run(Duration::from_secs(10));
    let over = SessionEvent::Over(WhyOver::TooSlow);
    assert_eq!(table.seats[bad].said, [over]);
}

/// One number in one tick is wrong, and every later tick carries it on to all the others.
#[test]
fn a_difference_that_spreads_is_repaired_while_the_game_goes_on() {
    let mut table = Table::new(14, Weather::STORM, busy_game(), hosts());
    let good = table.add(busy_game());
    let bad = table.add(game(systems(Some(Tick(200)))));
    let every: Vec<_> = (0..REFERENCES).map(reference).collect();
    table.play(Duration::from_secs(12), &every);
    let of_bad = repairs(&table.seats[bad].said);
    assert!((1..=3).contains(&of_bad.len()), "{of_bad:?}");
    assert_eq!(repairs(&table.seats[good].said), []);
    all_equal(&mut table);
}

#[test]
fn a_shard_that_is_wrong_again_and_again_is_named_with_the_number_of_its_repairs() {
    let mut table = Table::new(15, Weather::FINE, game(Vec::new()), hosts());
    let wrong = Wrong {
        first: Tick(50),
        every: 100,
        references: vec![reference(0)],
        by: 5.0,
    };
    let bad = table.add(game(vec![Box::new(wrong)]));
    table.run(Duration::from_secs(8));
    let repairs = repairs(&table.seats[bad].said);
    assert!(repairs.len() >= 4, "{repairs:?}");
    for (repair, times) in repairs.iter().zip(1..) {
        assert_eq!(repair.number, u64::from(times));
        let Repaired::Shards { shards, .. } = &repair.what else {
            panic!("{repair}");
        };
        assert_eq!(*shards, [(cell(0), times)].into());
    }
    assert!(
        repairs[3]
            .to_string()
            .ends_with("in the cell 0, 0 (repaired 4 times)")
    );
}

/// A reference that walks east over a floor until a wall holds it, by the rules of `nvsim-physics`.
struct Walks {
    solids: [Arc<Solids>; 1],
}

impl Walks {
    /// `wall` is where the mesh of the wall begins on this machine.
    fn to(wall: f32) -> Self {
        let box_of = |number, low, high| Thing {
            id: reference(number),
            at: [0.0; 3],
            turn: [0.0, 0.0, 0.0, 1.0],
            size: 1.0,
            low,
            high,
            shapes: None,
        };
        let floor = box_of(1, [-500.0, -500.0, -10.0], [500.0, 500.0, 0.0]);
        let wall = box_of(2, [wall, -500.0, 0.0], [wall + 10.0, 500.0, 300.0]);
        let room = CellKey {
            space: id(0, ROOM),
            grid: None,
        };
        let contents = Contents {
            land: None,
            things: vec![floor, wall].into(),
        };
        let solids = [Arc::new(Solids::of(room, contents))];
        Self { solids }
    }
}

impl SimSystem<Event> for Walks {
    fn id(&self) -> SystemId {
        SystemId("test.walks")
    }

    fn access(&self) -> Access {
        Access::new().writes(POSITIONS)
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        let mut positions = change.write(POSITIONS);
        let at = positions.get(reference(0)).unwrap().xyz();
        let motion = Motion {
            on_ground: true,
            ..Motion::default()
        };
        let east = Wish {
            walk: [1.0, 0.0],
            jump: false,
        };
        let (body, rules) = (Body { at, motion }, Rules::default());
        let body = step_body(body, east, &rules, seconds_per_tick(), &self.solids);
        positions.insert(reference(0), Position::new(body.at).unwrap());
    }
}

/// The door compares the plugins and not the files of the pictures. When the mesh of a wall is another one on two
/// machines, so is what is solid, and nobody is told before they play. Then the same shard is repaired again and again
/// from the moment in which somebody touches that wall, and the line for the run log counts it.
#[test]
fn a_wall_with_another_mesh_shows_in_repairs_of_one_place_that_do_not_end() {
    let with_wall = |at| game(vec![Box::new(Walks::to(at))]);
    let mut table = Table::new(17, Weather::FINE, with_wall(300.0), hosts());
    let same = table.add(with_wall(300.0));
    let other = table.add(with_wall(340.0));
    table.run(Duration::from_secs(8));

    let of_host = table.seats[0].session.simulation();
    let [stands, ..] = at(of_host, reference(0)).unwrap();
    assert!((270.0..300.0).contains(&stands), "{stands}");
    assert_eq!(repairs(&table.seats[same].said), []);
    let repairs = repairs(&table.seats[other].said);
    // The session goes on, and the wall stands where the host has it.
    assert!(repairs.len() >= 4, "{repairs:?}");
    assert!(repairs[0].tick > Tick(45), "{}", repairs[0]);
    for (repair, times) in repairs.iter().zip(1..) {
        let Repaired::Shards { shards, .. } = &repair.what else {
            panic!("{repair}");
        };
        assert_eq!(*shards, [(cell(0), times)].into());
    }
    let last = repairs.last().unwrap().to_string();
    let counted = format!("(repaired {} times)", repairs.len());
    assert!(last.ends_with(&counted), "{last}");
}

/// Requests of a program that is not this one: they cost the host nothing but the look at them.
#[test]
fn who_asks_for_a_repair_out_of_turn_is_out() {
    let ask = |after, wanted| {
        let after = Tick(after);
        Message::Repair(RepairRequest { after, wanted })
    };
    let shards = |store: &str| {
        let place = Place::Whole;
        let store = store.to_owned();
        Wanted::Shards(vec![ShardName { store, place }])
    };
    let good = || ask(90, Wanted::Whole);
    let cases = [
        vec![ask(90, shards("nobody"))],
        vec![ask(90, shards("core.forms"))],
        vec![ask(3, Wanted::Whole)],
        vec![good(), good()],
        vec![ask(u64::MAX, Wanted::Whole), ask(u64::MAX, Wanted::Whole)],
    ];
    for messages in cases {
        let mut pair = Pair::playing(hosts(), joins());
        for message in &messages[1..] {
            tell(&mut pair.there, message);
        }
        let said = pair.tell_host(&messages[0]);
        let left = SessionEvent::Left(nvsim_core::PeerId(1), WhyOver::Broken);
        assert_eq!(said, [left], "{messages:?}");
    }
}

#[test]
fn a_host_that_sends_what_nobody_asked_for_ends_the_session_and_leaves_the_state() {
    let piece = Piece {
        copy: 2,
        of: Copied::Whole,
        tick: Tick(0),
        index: 0,
        count: 1,
        bytes: vec![1, 2, 3],
    };
    let hashes = Hashes {
        tick: Tick(7),
        part: 0,
        parts: 1,
        shards: vec![],
    };
    for message in [Message::Piece(piece), Message::Hashes(hashes)] {
        let mut pair = Pair::playing(hosts(), joins());
        let before = state(pair.other.simulation());
        let said = pair.tell_other(&message);
        assert_eq!(said, [SessionEvent::Over(WhyOver::Broken)], "{message:?}");
        assert_eq!(state(pair.other.simulation()), before);
        assert!(
            pair.other
                .send(&moved(
                    FormId::run_time(nvdata_resolve::LocalId::new(1).unwrap()),
                    [0.0; 3]
                ))
                .is_err()
        );
    }
}
