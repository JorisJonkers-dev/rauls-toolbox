// SPDX-License-Identifier: GPL-3.0-only

//! People in a small game whose bodies those of `nvsim-physics` are: they do their tasks, on every machine alike.

mod made;

use made::game::{
    BEHIND, DOOR, Fixed, Game, HALL, INSIDE, Order, PILLAR, RING, ROOM, SIDE, place, town,
};
use made::people::{PATROL, TRAVEL, TaskSpec, WANDER, linked, person};
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_ai::{AiEvent, Routes, Seats, Stage, Tasks};
use nvsim_core::ShardMap;
use nvsim_testkit::{id, placed};

const ANN: u32 = 0x70;

/// A person in the hall with this one task.
fn one(task: TaskSpec, x: f32, y: f32) -> Game {
    let records = [task.record(0x20), person(0x60, &[0x20])];
    town(
        &[(ANN, 0x60, place(HALL, x, y))],
        &records,
        Fixed::default(),
    )
}

/// Makes ticks until a journey is done, and gives how many.
fn until_done(game: &mut Game, most: u64) -> u64 {
    let begin = game.now();
    loop {
        for event in game.tick() {
            match event {
                AiEvent::Done(done) => {
                    assert_eq!((done.person, done.task), (id(0, ANN), id(0, 0x20)));
                    return game.now() - begin;
                }
                AiEvent::GaveUp(gave_up) => panic!("{}", gave_up.why),
                AiEvent::Chosen(_) | AiEvent::SatDown(_) => {}
            }
        }
        assert!(game.now() - begin < most, "{:?}", game.at(ANN));
    }
}

#[test]
fn a_body_walks_round_the_pillar_and_never_touches_it() {
    let mut game = one(TaskSpec::new(TRAVEL, (0, BEHIND, 20)), 100.0, 512.0);
    let mut nearest = f32::INFINITY;
    let mut length = 0.0;
    let mut before = game.at(ANN).at;
    for _ in 0..600 {
        game.tick();
        let [x, y, z] = game.at(ANN).at;
        assert!(z.abs() < 1.0, "on the floor");
        let out = |at: f32| (PILLAR[0] - at).max(at - PILLAR[1]).max(0.0);
        nearest = nearest.min(out(x).hypot(out(y)));
        length += (x - before[0]).hypot(y - before[1]);
        before = [x, y, z];
    }
    assert!(nearest > 18.0, "{nearest}");
    let [x, y, _] = before;
    assert!((x - 900.0).hypot(y - 512.0) <= 20.0, "{x} {y}");
    // From end to end past two corners, each of them passed at 24 units.
    let past = (284.0_f32 - 24.0).hypot(152.0) + 256.0 + 48.0 + (260.0_f32 - 24.0).hypot(152.0);
    assert!(
        (past - 40.0..past + 10.0).contains(&length),
        "{length} is not {past}"
    );
}

#[test]
fn a_person_goes_through_a_door_into_another_room() {
    let mut game = one(TaskSpec::new(TRAVEL, (0, INSIDE, 0)), 100.0, 900.0);
    let ticks = until_done(&mut game, 1200);
    let at = game.at(ANN);
    assert_eq!(at.space, place(ROOM, 0.0, 0.0).space);
    assert!((at.at[0] - 300.0).hypot(at.at[1] - 400.0) <= 12.0, "{at:?}");
    // It is about 1,600 units, at 2.5 in a tick.
    assert!((560..720).contains(&ticks), "{ticks}");
    for _ in 0..400 {
        assert_eq!(game.tick(), [], "it is done once");
    }
}

/// Which way somebody goes round the markers, with the ticks at which he sets out for each.
fn marks(game: &mut Game, ticks: u64) -> Vec<(u32, u64)> {
    let mut marks: Vec<(u32, u64)> = Vec::new();
    for _ in 0..ticks {
        game.tick();
        let Some((mark, _)) = game.doing(ANN).and_then(|doing| doing.mark) else {
            continue;
        };
        let mark = (0x40..0x60).find(|local| id(0, *local) == mark).unwrap();
        if marks.last().is_none_or(|(last, _)| *last != mark) {
            marks.push((mark, game.now()));
        }
    }
    marks
}

#[test]
fn a_ring_of_marks_is_walked_round_and_round() {
    let mut ann = linked(placed(ANN, 0x60, [900.0, 100.0, 0.0]), RING[3]);
    ann.sig = *b"ACHR";
    let task = TaskSpec::new(PATROL, (6, 0, 0));
    let records = [task.record(0x20), person(0x60, &[0x20]), ann];
    let people = [(ANN, 0x60, place(HALL, 900.0, 100.0))];
    let mut game = town(&people, &records, Fixed::default());
    let marks = marks(&mut game, 2600);
    let [a, b, c, d] = RING;
    let order: Vec<_> = marks.iter().map(|(mark, _)| *mark).collect();
    // The nearest comes first, and not the one that he is linked to.
    assert_eq!(order[..7], [b, c, d, a, b, c, d]);
    let took = |at: usize| marks[at + 1].1 - marks[at].1;
    // Each is 896 units from the next, and at `b` he waits for a second.
    assert!((345..375).contains(&took(1)), "{}", took(1));
    assert!((345..375).contains(&took(3)), "{}", took(3));
    assert!((405..435).contains(&took(4)), "{}", took(4));
}

/// A town in which everybody does something else. The tasks change with the hour.
fn busy() -> Game {
    let near = |kind, reference, radius| TaskSpec::new(kind, (0, reference, radius));
    let mut patrol = linked(placed(0x74, 0x64, [0.0; 3]), RING[0]);
    patrol.sig = *b"ACHR";
    let records: Vec<RecordSpec> = vec![
        near(TRAVEL, INSIDE, 30).from(6, 6).record(0x20),
        near(TRAVEL, BEHIND, 30).record(0x21),
        TaskSpec::new(WANDER, (3, 0, 260)).record(0x22),
        TaskSpec::new(PATROL, (6, 0, 0)).record(0x23),
        near(TRAVEL, made::game::BELOW, 0).record(0x24),
        TaskSpec::new(WANDER, (1, HALL, 0)).from(8, 2).record(0x25),
        TaskSpec::new(12, (2, 0, 0)).record(0x26),
        person(0x60, &[0x20, 0x21]),
        person(0x61, &[0x26, 0x25, 0x22]),
        person(0x62, &[0x24]),
        person(0x64, &[0x23]),
        patrol,
    ];
    let people = [
        (0x70, 0x60, place(HALL, 100.0, 512.0)),
        (0x71, 0x60, place(ROOM, 400.0, 100.0)),
        (0x72, 0x61, place(HALL, 700.0, 700.0)),
        (0x73, 0x61, place(ROOM, 256.0, 256.0)),
        (0x74, 0x64, place(HALL, 500.0, 100.0)),
        (0x75, 0x62, place(HALL, 200.0, 200.0)),
    ];
    town(&people, &records, Fixed::default())
}

#[test]
fn two_machines_stay_the_same_also_when_one_goes_on_from_a_save() {
    let mut one = busy();
    let mut other = busy();
    let mut said = [0; 3];
    let mut saved_on_the_way = 0;
    for tick in 0..3000_u32 {
        let order = match tick {
            500 => Some(Order::Hour(7.0)),
            900 => Some(Order::Quiet(Some(HALL), true)),
            1000 => Some(Order::Quiet(Some(HALL), false)),
            1400 => Some(Order::Hour(8.5)),
            1700 => Some(Order::Quiet(None, true)),
            1750 => Some(Order::Quiet(None, false)),
            2000 => Some(Order::Put(0x72, place(ROOM, 100.0, 300.0))),
            2200 => Some(Order::Hour(13.0)),
            _ => None,
        };
        for game in [&mut one, &mut other] {
            if let Some(order) = &order {
                game.tell(order.clone());
            }
        }
        let events = one.tick();
        assert_eq!(events, other.tick());
        assert_eq!(one.hash(), other.hash(), "{tick}");
        for event in events {
            said[match event {
                AiEvent::Chosen(_) => 0,
                AiEvent::Done(_) => 1,
                AiEvent::GaveUp(_) => 2,
                AiEvent::SatDown(sat) => panic!("there is no chair: {sat:?}"),
            }] += 1;
        }
        // Now and then the second machine stops, and another one goes on from a save.
        if tick % 173 == 90 {
            let walks = |person| {
                let route = one.route(person);
                route.is_some_and(|route| matches!(route.stage, Stage::Walks { .. }))
            };
            saved_on_the_way += (0x70..0x76).filter(|person| walks(*person)).count();
            other = one.saved_and_loaded();
            assert_eq!(one.hash(), other.hash(), "{tick}");
            assert_eq!(one.save(), other.save());
        }
    }
    let [chosen, done, gave_up] = said;
    assert!(chosen >= 10 && done >= 5 && gave_up >= 4, "{said:?}");
    assert!(saved_on_the_way >= 5, "{saved_on_the_way}");
}

#[test]
fn a_machine_that_differs_is_repaired() {
    let shards = ShardMap::new()
        .with::<Tasks>()
        .with::<Routes>()
        .with::<Seats>();
    let [mut one, mut other] = [busy(), busy()];
    for _ in 0..200 {
        one.tick();
        other.tick();
    }
    // The world rests, and one of them loses two ways.
    for game in [&mut one, &mut other] {
        game.tell(Order::Quiet(None, true));
    }
    other.tell(Order::Lose(0x70));
    other.tell(Order::Lose(0x74));
    one.tick();
    other.tick();
    let differing = shards
        .hashes(one.stores())
        .differing(&shards.hashes(other.stores()));
    assert_eq!(differing.len(), 1);
    let (tick, keys) = (one.sim.world().tick(), one.keys());
    let taken = shards.take(one.stores(), tick, &differing, &keys).unwrap();
    other.sim.repair(&shards, &taken, &keys).unwrap();
    assert_eq!(one.hash(), other.hash());
}

#[test]
fn the_door_of_the_hall_is_where_the_test_says() {
    // Whoever stands at the door goes through it at once, and not to another square.
    let mut game = one(
        TaskSpec::new(TRAVEL, (0, DOOR + 1, 200)),
        7.5 * SIDE,
        0.5 * SIDE,
    );
    assert!(until_done(&mut game, 60) < 40);
}
