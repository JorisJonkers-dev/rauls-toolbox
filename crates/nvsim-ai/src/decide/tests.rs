// SPDX-License-Identifier: GPL-3.0-only

//! One person at a time, in the small game of the tests.

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::Walk;
use nvsim_conditions::{Doubt, Unanswered};
use nvsim_testkit::{id, placed};

use super::*;
use crate::made::Drawn;
use crate::made::game::{
    BEHIND, BELOW, DOOR, Fixed, Game, HALL, INSIDE, Order, RING, ROOM, SIDE, block, place, town,
};
use crate::made::people::{PATROL, TRAVEL, TaskSpec, WANDER, condition, linked, person, waits};
use crate::numbers::ARRIVED;
use crate::{LeftOut, WhyNot};

const ANN: u32 = 0x70;
const BASE: u32 = 0x60;
const TASK: u32 = 0x20;

/// A person with these tasks, whose numbers count from [`TASK`].
fn game(tasks: &[RecordSpec], at: Spot, fixed: Fixed) -> Game {
    let list: Vec<_> = (TASK..).take(tasks.len()).collect();
    let mut records = tasks.to_vec();
    records.push(person(BASE, &list));
    town(&[(ANN, BASE, at)], &records, fixed)
}

fn one(task: TaskSpec, at: Spot) -> Game {
    game(&[task.record(TASK)], at, Fixed::default())
}

/// A person on a patrol who is linked to this marker, with these other records.
fn patrol(link: u32, at: Spot, others: Vec<RecordSpec>) -> Game {
    let mut ann = linked(placed(ANN, BASE, at.at), link);
    ann.sig = *b"ACHR";
    let task = TaskSpec::new(PATROL, (6, 0, 0)).record(TASK);
    let records = [vec![task, person(BASE, &[TASK]), ann], others].concat();
    town(&[(ANN, BASE, at)], &records, Fixed::default())
}

fn chosen(task: Option<u32>, left_out: &[(u32, WhyNot)]) -> AiEvent {
    let left_out = left_out.iter().map(|&(task, why)| {
        let task = id(0, task);
        LeftOut { task, why }
    });
    let event = chosen::Event {
        person: id(0, ANN),
        task: task.map(|task| id(0, task)),
        left_out: left_out.collect(),
    };
    event.into()
}

fn done() -> AiEvent {
    let (person, task) = (id(0, ANN), id(0, TASK));
    done::Event { person, task }.into()
}

fn gave_up(why: Why) -> AiEvent {
    let (person, task) = (id(0, ANN), id(0, TASK));
    gave_up::Event { person, task, why }.into()
}

/// The events of so many ticks, each with its tick.
fn said(game: &mut Game, ticks: u64) -> Vec<(u64, AiEvent)> {
    let mut said = Vec::new();
    for _ in 0..ticks {
        let events = game.tick();
        said.extend(events.into_iter().map(|event| (game.now(), event)));
    }
    said
}

fn stands(game: &Game) -> bool {
    game.wish(ANN).walk == Walk::STAND
}

/// How far somebody is from a place of his room.
fn far(game: &Game, to: Spot) -> f64 {
    let at = game.at(ANN);
    assert_eq!(at.space, to.space);
    length_over(point(at.at), point(to.at))
}

#[test]
fn a_new_task_is_told_with_those_that_were_left_out() {
    let wander = |hour| TaskSpec::new(WANDER, (3, 0, 0)).from(hour, 1);
    let doubt = Doubt {
        place: 1,
        function: 150,
        why: Unanswered::UnknownFunction,
    };
    let tasks = [
        TaskSpec::new(12, (2, 0, 0)).record(TASK),
        TaskSpec::default()
            .record(0x21)
            .sub(b"CTDA", &condition(150, 1.0)),
        TaskSpec::default()
            .record(0x22)
            .sub(b"CTDA", &condition(60, 1.0)),
        wander(0).record(0x23),
        wander(9).record(0x24),
    ];
    let mut game = game(&tasks, place(HALL, 100.0, 100.0), Fixed::default());
    let left_out = [(TASK, WhyNot::Kind(12)), (0x21, WhyNot::Doubt(doubt))];
    assert_eq!(game.tick(), [chosen(Some(0x23), &left_out)]);
    // The same task goes on, however often he looks.
    assert_eq!(said(&mut game, 700), []);
    for (hour, task) in [(9.0, Some(0x24)), (12.0, None)] {
        game.tell(Order::Hour(hour));
        let said = said(&mut game, CHOICE);
        assert_eq!(said.len(), 1);
        assert_eq!(said[0].1, chosen(task, &left_out));
        assert!(stands(&game));
    }
}

#[test]
fn a_task_whose_place_is_gone_leaves_the_turn_to_the_next_one() {
    let at = place(HALL, 100.0, 100.0);
    // A reference of a plugin that is not there, and a linked one of a person who has none.
    let gone = [
        (TRAVEL, (0, 0x99, 0)),
        (TRAVEL, (6, 0, 0)),
        (PATROL, (6, 0, 0)),
    ];
    for (kind, near) in gone {
        let next = TaskSpec::new(TRAVEL, (0, RING[0], 0)).record(0x21);
        let tasks = [TaskSpec::new(kind, near).record(TASK), next];
        let mut game = game(&tasks, at, Fixed::default());
        let left_out = [(TASK, WhyNot::Nowhere)];
        assert_eq!(game.tick(), [chosen(Some(0x21), &left_out)], "{near:?}");
        said(&mut game, 700);
        assert!(far(&game, place(HALL, 64.0, 64.0)) <= ARRIVED, "{near:?}");
    }
}

#[test]
fn who_has_nothing_to_do_is_told_of_only_when_that_is_new() {
    let mut game = game(&[], place(HALL, 100.0, 100.0), Fixed::default());
    assert_eq!(said(&mut game, 400), []);
    assert_eq!(game.doing(ANN).map(|doing| doing.now), Some(Now::Rests));
    assert_eq!(game.route(ANN), None);
}

#[test]
fn everybody_chooses_in_a_tick_of_his_own() {
    let at = place(HALL, 100.0, 100.0);
    let mut game = town(&[(ANN, BASE, at), (0x71, BASE, at)], &[], Fixed::default());
    for _ in 0..3 {
        for _ in 0..200 {
            game.tick();
            let again = |person| game.doing(person).unwrap().again.0;
            let (one, other) = (again(ANN), again(0x71));
            assert!(one > game.now() && one <= game.now() + CHOICE);
            assert_eq!((one + 1) % CHOICE, other % CHOICE);
        }
    }
}

#[test]
fn a_journey_is_done_once_and_goes_on_when_somebody_pushes_him_away() {
    let at = place(HALL, 300.0, 100.0);
    let mut game = one(TaskSpec::new(TRAVEL, (0, RING[0], 100)), at);
    let first = said(&mut game, 700);
    let events: Vec<_> = first.iter().map(|(_, event)| event.clone()).collect();
    assert_eq!(events, [chosen(Some(TASK), &[]), done()]);
    assert_eq!(game.route(ANN), None);
    // He stands at the edge of the place, and not in its middle.
    let marker = place(HALL, 64.0, 64.0);
    assert!(
        (95.0..=100.0).contains(&far(&game, marker)),
        "{}",
        far(&game, marker)
    );

    game.tell(Order::Put(ANN, at));
    let again = said(&mut game, CHOICE + 100);
    assert_eq!(
        again.iter().map(|(_, event)| event).collect::<Vec<_>>(),
        [&done()]
    );
    assert!(far(&game, marker) <= 100.0);
}

#[test]
fn a_task_has_a_place_of_every_kind() {
    let from = place(HALL, 100.0, 900.0);
    let cases = [
        ((1, ROOM, 0), place(ROOM, 256.0, 256.0)),
        ((2, 0, 0), from),
        ((3, 0, 0), from),
        ((0, INSIDE, 0), place(ROOM, 300.0, 400.0)),
    ];
    for (at, expected) in cases {
        let mut game = one(TaskSpec::new(TRAVEL, at), from);
        let said = said(&mut game, 800);
        assert_eq!(said.last().map(|(_, event)| event), Some(&done()), "{at:?}");
        assert!(far(&game, expected) < 130.0, "{at:?}: {:?}", game.at(ANN));
    }
}

#[test]
fn who_wanders_stays_near_his_place_and_stands_between_his_walks() {
    let home = place(HALL, 256.0, 200.0);
    let mut game = one(TaskSpec::new(WANDER, (3, 0, 180)), home);
    assert_eq!(said(&mut game, 1).len(), 1);
    let (mut walks, mut pauses) = (0, Vec::new());
    let mut stood = 0;
    for _ in 0..4000 {
        assert_eq!(game.tick(), []);
        assert!(far(&game, home) <= 181.0 + ARRIVED, "{:?}", game.at(ANN));
        if stands(&game) {
            stood += 1;
        } else {
            walks += u32::from(stood > 0);
            pauses.extend((stood > 0).then_some(stood));
            stood = 0;
        }
    }
    assert!(walks >= 8, "{walks}");
    let [least, most] = PAUSE;
    assert!(
        pauses[1..].iter().all(|pause| *pause >= least),
        "{pauses:?}"
    );
    // When the next place is where he stands already, two pauses are one. That is seldom.
    let long = pauses.iter().filter(|pause| **pause > most + 1).count();
    assert!(long <= 1, "{pauses:?}");
    // One without a width is a place to stand.
    let mut game = one(TaskSpec::new(WANDER, (0, RING[0], 0)), home);
    said(&mut game, 700);
    assert_eq!(game.doing(ANN).unwrap().now, Now::Rests);
    assert!(far(&game, place(HALL, 64.0, 64.0)) <= ARRIVED);
}

#[test]
fn who_cannot_get_there_says_why_and_tries_again() {
    let at = place(HALL, 900.0, 100.0);
    let shut = Fixed {
        shut: [DOOR].into(),
        ..Fixed::default()
    };
    let nowhere = place(HALL, -500.0, 100.0);
    let cases = [
        ((1, 0x99, 0), at, Why::NoWay(NoWay::NoGroundThere)),
        ((0, BELOW, 0), at, Why::NoWay(NoWay::NotJoined)),
        ((0, BEHIND, 0), nowhere, Why::NoWay(NoWay::NoGroundHere)),
        ((0, INSIDE, 0), at, Why::Door(id(0, DOOR))),
    ];
    for (to, at, why) in cases {
        let mut game = game(&[TaskSpec::new(TRAVEL, to).record(TASK)], at, shut.clone());
        let said = said(&mut game, 1400);
        let gave_up = gave_up(why);
        let ticks: Vec<_> = said.iter().filter(|(_, said)| *said == gave_up).collect();
        assert_eq!(ticks.len() + 1, said.len(), "{said:?}");
        assert!((2..=3).contains(&ticks.len()), "{why:?}: {said:?}");
        let between = ticks[1].0 - ticks[0].0;
        assert!(
            (GIVEN_UP..GIVEN_UP + 5).contains(&between),
            "{why:?}: {between}"
        );
        assert_eq!(game.route(ANN), None);
        assert!(stands(&game));
        assert_ne!(why.to_string(), "");
    }
}

#[test]
fn who_is_held_takes_other_ways_and_gives_up_after_a_while() {
    // No mesh knows of this wall.
    let wall = block(3, [500.0, -100.0, 0.0], [520.0, 380.0, 300.0]);
    let fixed = Fixed {
        things: [(HALL, vec![wall])].into(),
        ..Fixed::default()
    };
    let task = TaskSpec::new(TRAVEL, (0, RING[1], 0)).record(TASK);
    let mut game = game(&[task], place(HALL, 400.0, 100.0), fixed);
    let mut failed = Vec::new();
    let said = loop {
        let said = game.tick();
        let now = game.route(ANN).map(|route| route.failed);
        if failed.last() != Some(&now) {
            failed.push(now);
        }
        if game.now() > 1 && !said.is_empty() {
            break said;
        }
    };
    assert_eq!(said, [gave_up(Why::Stuck)]);
    assert_eq!(failed, [Some(0), Some(1), Some(2), Some(3), Some(4), None]);
    // He came to the wall in the first of them, and each of the others took one look.
    assert!(
        (5 * LOOK_AT..7 * LOOK_AT).contains(&game.now()),
        "{}",
        game.now()
    );
    assert!(stands(&game));
}

#[test]
fn in_a_room_that_nobody_attends_everybody_stands_and_goes_on_later() {
    let at = place(HALL, 100.0, 900.0);
    for quiet in [Some(HALL), None] {
        let mut game = one(TaskSpec::new(TRAVEL, (0, INSIDE, 0)), at);
        said(&mut game, 100);
        assert!(!stands(&game));
        let ours = |game: &Game| (game.doing(ANN), game.route(ANN).cloned());
        let before = ours(&game);
        game.tell(Order::Quiet(quiet, true));
        game.tick();
        let there = game.at(ANN);
        assert_eq!(said(&mut game, 1000), []);
        assert_eq!((ours(&game), game.at(ANN)), (before, there));
        if quiet.is_some() {
            assert!(stands(&game));
        }
        game.tell(Order::Quiet(quiet, false));
        let said = said(&mut game, 800);
        assert_eq!(
            said.last().map(|(_, event)| event),
            Some(&done()),
            "{quiet:?}"
        );
        assert_eq!(said.len(), 1, "he has not given up a way");
    }
}

#[test]
fn a_person_who_is_put_into_another_room_looks_for_a_new_way() {
    let mut game = one(
        TaskSpec::new(TRAVEL, (0, BEHIND, 0)),
        place(HALL, 100.0, 512.0),
    );
    said(&mut game, 50);
    game.tell(Order::Put(ANN, place(ROOM, 300.0, 300.0)));
    let said = said(&mut game, 1000);
    assert_eq!(said.last().map(|(_, event)| event), Some(&done()));
    assert!(far(&game, place(HALL, 900.0, 512.0)) <= ARRIVED);
}

#[test]
fn a_way_that_is_lost_is_looked_for_again_and_who_leaves_leaves_nothing() {
    let mut game = one(
        TaskSpec::new(TRAVEL, (0, BEHIND, 0)),
        place(HALL, 100.0, 512.0),
    );
    said(&mut game, 50);
    let goal = game.route(ANN).unwrap().goal;
    game.tell(Order::Lose(ANN));
    game.tick();
    assert_eq!(game.route(ANN).map(|route| route.goal), Some(goal));
    game.tell(Order::Forget(ANN));
    game.tick();
    assert_eq!((game.doing(ANN), game.route(ANN)), (None, None));
}

#[test]
fn a_person_waits_at_a_marker_turned_as_it_is() {
    let mut game = patrol(RING[1], place(HALL, 900.0, 100.0), Vec::new());
    said(&mut game, 60);
    assert!(matches!(game.doing(ANN).unwrap().now, Now::Waits(_)));
    // The test kit turns everything by an eighth of a radian.
    assert_eq!(game.wish(ANN).look.around(), 1304);
    assert!(stands(&game));
}

#[test]
fn a_marker_that_nobody_reaches_is_left_for_the_next_one() {
    // A row of three. The one in the middle is in the cellar, which no way leads to.
    let mark = |id, at: Spot| placed(id, 0x07, at.at);
    let row = vec![
        linked(waits(mark(0x90, place(HALL, 100.0, 100.0)), 1.0), BELOW),
        // The marker in the cellar is linked to nothing, so the row ends there.
    ];
    // A record outside of a cell has no place, so the first marker is nowhere either.
    let mut game = patrol(BELOW, place(HALL, 300.0, 100.0), row);
    let said = said(&mut game, 1300);
    let whys: Vec<_> = said[1..].iter().map(|(_, event)| event.clone()).collect();
    let [one, other] = [Why::NoWay(NoWay::NotJoined), Why::NoPlace].map(gave_up);
    assert!(
        whys.len() >= 2 && whys.contains(&one) && whys.contains(&other),
        "{whys:?}"
    );
}

#[test]
fn one_marker_alone_is_a_place_to_stay() {
    let mut game = patrol(BEHIND, place(HALL, 800.0, 512.0), Vec::new());
    said(&mut game, 200);
    assert_eq!(game.doing(ANN).unwrap().now, Now::Rests);
    assert!(far(&game, place(HALL, 900.0, 512.0)) <= ARRIVED);
}

/// A search that is too long for one tick goes on in the next, holds nobody up, and is the same after a save.
#[test]
fn a_long_search_goes_on_over_ticks_and_after_a_save() {
    let row = ".".repeat(40);
    // Every other wall is open at its other end.
    let rows: Vec<_> = (0..39)
        .map(|number| match number % 4 {
            1 => format!("{}.", "#".repeat(39)),
            3 => format!(".{}", "#".repeat(39)),
            _ => row.clone(),
        })
        .collect();
    let rows: Vec<_> = rows.iter().map(String::as_str).collect();
    let maze = Drawn::squares(&rows, SIDE, [0.0; 3]);
    let end = placed(0x50, 0x07, [100.0, 38.5 * SIDE, 0.0]);
    let near = placed(0x51, 0x07, [900.0, 64.0, 0.0]);
    let cells = vec![(HALL, None, vec![maze.record(0x100, HALL), end, near])];
    let others = [
        TaskSpec::new(TRAVEL, (0, 0x50, 0)).record(TASK),
        TaskSpec::new(TRAVEL, (0, 0x51, 0)).record(0x21),
        person(BASE, &[TASK]),
        person(0x61, &[0x21]),
    ];
    let at = place(HALL, 64.0, 64.0);
    let people = [(ANN, BASE, at), (0x71, 0x61, at)];
    let mut game = Game::new(cells, &others, &people, Fixed::default());
    game.tick();
    let spent = |game: &Game, who| match game.route(who).unwrap().stage {
        Stage::Seeks { spent, .. } => Some(spent),
        Stage::Walks { .. } => None,
    };
    assert_eq!(spent(&game, ANN), Some(STEPS_IN_A_TICK));
    assert_eq!(spent(&game, 0x71), Some(0), "she had the lower number");
    // From now on the shorter search comes first.
    game.tick();
    assert_eq!(spent(&game, 0x71), None);
    let mut other = game.saved_and_loaded();
    let mut ticks = 0;
    while spent(&game, ANN).is_some() {
        ticks += 1;
        assert_eq!(game.tick(), other.tick());
        assert_eq!(game.hash(), other.hash(), "{ticks}");
    }
    assert!((2..40).contains(&ticks), "{ticks}");
}
