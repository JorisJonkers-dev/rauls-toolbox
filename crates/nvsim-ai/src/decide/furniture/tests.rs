// SPDX-License-Identifier: GPL-3.0-only

//! People and chairs in the small game of the tests.

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::Walk;
use nvsim_conditions::Unanswered;
use nvsim_testkit::{id, placed};
use nvsim_world::Space;

use super::*;
use crate::doing::Now;
use crate::events::{chosen, done, gave_up};
use crate::made::game::{
    BEHIND, Chair, Fixed, Game, HALL, KIND_OF_MARK, Order, RING, SITTING, SLEEPING, place, town,
};
use crate::made::people::{
    EAT, PATROL, SLEEP, TRAVEL, TaskSpec, USE_ITEM_AT, WANDER, condition, furniture, idle, linked,
    person,
};
use crate::numbers::{ARRIVED, CHOICE};
use crate::task::{LeftOut, WhyNot};

const ANN: u32 = 0x70;
const BEN: u32 = 0x71;
const BASE: u32 = 0x60;
const TASK: u32 = 0x20;
/// A chair in the hall, and its record.
const CHAIR: u32 = 0x48;
const SEAT: u32 = 0x49;
/// The poses: that of somebody on a chair, and the two ways to sit down on one.
const RESTS: u32 = 0x82;
/// The numbers of the marks at the two sides of the chair, and where they are in the hall.
const LEFT: u8 = 11;
const RIGHT: u8 = 12;
const LEFT_AT: [f32; 2] = [460.0, 200.0];
const RIGHT_AT: [f32; 2] = [564.0, 200.0];
/// Where the third mark of [`wide`] is, behind the chair.
const WIDE_AT: [f32; 2] = [512.0, 280.0];

/// The tree for chairs: who rests, and who comes from the left or from the right. Nothing in it knows any other mark, and
/// before the pose stands one of which nobody can say whether it is his.
fn poses() -> Vec<RecordSpec> {
    let act = |record: RecordSpec, act: Act| {
        record.sub(b"CTDA", &condition(SITTING, f32::from(act.number())))
    };
    let mark = |record: RecordSpec, kind: u8| {
        record.sub(b"CTDA", &condition(KIND_OF_MARK, f32::from(kind)))
    };
    let top = idle(0x80, None, None, "made");
    // At least 1, and any mark.
    let mut some = condition(SITTING, 1.0);
    some[0] = 3 << 5;
    vec![
        top.sub(b"CTDA", &some),
        act(idle(0x81, Some(0x80), None, "made\\drunk.kf"), Act::Rests)
            .sub(b"CTDA", &condition(200, 1.0)),
        act(
            idle(RESTS, Some(0x80), Some(0x81), "made\\sit.kf"),
            Act::Rests,
        ),
        mark(
            act(
                idle(0x83, Some(0x80), Some(RESTS), "made\\left.kf"),
                Act::Comes,
            ),
            LEFT,
        ),
        mark(
            act(
                idle(0x84, Some(0x80), Some(0x83), "made\\right.kf"),
                Act::Comes,
            ),
            RIGHT,
        ),
    ]
}

/// A chair in the middle of the south of the hall. One sits down on it from the west and from the east.
fn chair() -> Chair {
    let marks = vec![(LEFT, LEFT_AT, 0x4000), (RIGHT, RIGHT_AT, 0xc000)];
    Chair {
        id: CHAIR,
        base: SEAT,
        at: [512.0, 200.0],
        marks,
        ..Chair::default()
    }
}

/// The hall with this chair and with the ways to sit down, which bring everybody to its middle.
fn fixed(chair: Chair) -> Fixed {
    let ways = [
        ("meshes\\made\\left.kf".to_owned(), ([52.0, 0.0], 0xc000)),
        ("meshes\\made\\right.kf".to_owned(), ([-52.0, 0.0], 0x4000)),
    ];
    Fixed {
        chairs: vec![chair],
        ways: ways.into(),
        ..Fixed::default()
    }
}

/// These people, each with all the tasks, which count from [`TASK`].
fn game(tasks: &[RecordSpec], people: &[(u32, Spot)], chair: Chair, marks: u32) -> Game {
    let list: Vec<_> = (TASK..).take(tasks.len()).collect();
    let mut records = [tasks, &poses()].concat();
    records.extend([person(BASE, &list), furniture(SEAT, marks)]);
    let people = people.iter().map(|(id, at)| (*id, BASE, *at));
    let people: Vec<_> = people.collect();
    town(&people, &records, fixed(chair))
}

/// A journey to the chair.
fn sits() -> RecordSpec {
    TaskSpec::new(TRAVEL, (0, CHAIR, 0)).record(TASK)
}

fn seat(mark: u8, kind: u8, at: [f32; 2]) -> Seat {
    Seat {
        furniture: id(0, CHAIR),
        mark,
        kind,
        lies: false,
        act: Act::Stays,
        pose: Some(id(0, RESTS)),
        mark_at: Some(place(HALL, at[0], at[1])),
    }
}

/// What was left out of the tree for everybody who rests.
fn drunk() -> Vec<PoseLeftOut> {
    let doubt = nvsim_conditions::Doubt {
        place: 2,
        function: 200,
        why: Unanswered::UnknownFunction,
    };
    let idle = id(0, 0x81);
    vec![PoseLeftOut { idle, doubt }]
}

fn sat_down(person: u32, seat: Seat) -> AiEvent {
    let event = sat_down::Event {
        person: id(0, person),
        seat,
        left_out: drunk(),
    };
    event.into()
}

fn chosen(person: u32) -> AiEvent {
    let event = chosen::Event {
        person: id(0, person),
        task: Some(id(0, TASK)),
        left_out: Vec::new(),
    };
    event.into()
}

/// Whether somebody is on his feet at this place. The ground can lift a body a little.
fn stands_at(game: &Game, person: u32, there: Spot) -> bool {
    let far = length(point(game.at(person).at), point(there.at));
    game.seat(person).is_none() && far < 1.0
}

fn stands_still(game: &Game, person: u32) -> bool {
    game.wish(person).walk == Walk::STAND
}

#[test]
fn whoever_is_new_begins_on_the_nearest_mark_of_his_chair() {
    let at = place(HALL, 900.0, 900.0);
    let mut game = game(&[sits()], &[(ANN, at)], chair(), 0x4000_0003);
    let seat = seat(1, RIGHT, RIGHT_AT);
    assert_eq!(game.tick(), [chosen(ANN), sat_down(ANN, seat)]);
    // In the middle of the chair, and with his back to it.
    let middle = place(HALL, 512.0, 200.0);
    assert_eq!((game.seat(ANN), game.at(ANN)), (Some(seat), middle));
    assert_eq!(game.wish(ANN), Wish::stand(Look::level(0)));
    // His journey is done, and nothing changes from then on.
    let (person, task) = (id(0, ANN), id(0, TASK));
    let done: AiEvent = done::Event { person, task }.into();
    let said: Vec<_> = (0..CHOICE * 3).flat_map(|_| game.tick()).collect();
    assert_eq!(said, [done]);
    assert_eq!((game.seat(ANN), game.at(ANN)), (Some(seat), middle));
    assert!(stands_still(&game, ANN));
}

#[test]
fn whoever_comes_later_walks_to_the_mark_and_sits_down_there() {
    let waits = TaskSpec::new(WANDER, (3, 0, 0)).from(0, 9).record(0x21);
    let first = TaskSpec::new(TRAVEL, (0, CHAIR, 0)).from(9, 3);
    let then = TaskSpec::new(TRAVEL, (0, RING[0], 0)).from(12, 3);
    let tasks = [first.record(TASK), waits, then.record(0x22)];
    let at = place(HALL, 100.0, 420.0);
    let mut game = game(&tasks, &[(ANN, at)], chair(), 0x4000_0003);
    game.tick();
    assert!(stands_at(&game, ANN, at));
    game.tell(Order::Hour(9.0));
    let mut nearest = f64::INFINITY;
    while game.seat(ANN).is_none() {
        let far = length(point(game.at(ANN).at), point([460.0, 200.0, 0.0]));
        nearest = nearest.min(far);
        game.tick();
        assert!(game.now() < 1000, "he never sits down");
    }
    // He went to the side from which he came.
    assert!(nearest <= ARRIVED + 3.0, "{nearest}");
    assert_eq!(game.seat(ANN), Some(seat(0, LEFT, LEFT_AT)));
    assert_eq!(game.at(ANN), place(HALL, 512.0, 200.0));
    // For the next task he gets up where he sat down, and walks from there.
    game.tell(Order::Hour(12.0));
    while game.seat(ANN).is_some() {
        game.tick();
    }
    let up = game.at(ANN);
    assert!(
        length(point(up.at), point([460.0, 200.0, 0.0])) < 3.0,
        "{up:?}"
    );
    for _ in 0..600 {
        game.tick();
    }
    let at = game.at(ANN).at;
    assert!(
        length(point(at), point([64.0, 64.0, 0.0])) <= ARRIVED,
        "{at:?}"
    );
}

#[test]
fn a_mark_is_for_one_person_and_the_next_one_stays_where_he_is() {
    let [ann, ben] = [place(HALL, 100.0, 100.0), place(HALL, 700.0, 700.0)];
    // Its record switches only the first mark on.
    let people = [(ANN, ann), (BEN, ben)];
    let mut game = game(&[sits()], &people, chair(), 0x4000_0001);
    let why = Why::NoMark(id(0, CHAIR), WhyNoMark::Taken);
    let (person, task) = (id(0, BEN), id(0, TASK));
    let gave_up = gave_up::Event { person, task, why };
    let expected = [
        chosen(ANN),
        sat_down(ANN, seat(0, LEFT, LEFT_AT)),
        chosen(BEN),
        gave_up.into(),
    ];
    assert_eq!(game.tick(), expected);
    assert!(stands_at(&game, BEN, ben));
    // When she is gone he goes there.
    game.tell(Order::Forget(ANN));
    for _ in 0..1200 {
        game.tick();
    }
    assert_eq!(game.seat(BEN), Some(seat(0, LEFT, LEFT_AT)));
}

#[test]
fn a_chair_without_a_mark_is_told_and_nobody_goes_there() {
    let at = place(HALL, 100.0, 100.0);
    let bare = Chair {
        marks: Vec::new(),
        ..chair()
    };
    for (chair, marks) in [(bare, 0x4000_0003), (chair(), 0x4000_0000)] {
        let mut game = game(&[sits()], &[(ANN, at)], chair, marks);
        let why = Why::NoMark(id(0, CHAIR), WhyNoMark::None);
        let (person, task) = (id(0, ANN), id(0, TASK));
        let gave_up = gave_up::Event { person, task, why };
        assert_eq!(game.tick(), [chosen(ANN), gave_up.into()]);
        assert_eq!(
            why.to_string(),
            format!("a piece of furniture has no mark: {}", id(0, CHAIR))
        );
        assert!(stands_at(&game, ANN, at));
    }
}

#[test]
fn without_a_pose_somebody_stands_at_the_mark() {
    let mark = (19, [460.0, 200.0], 0x4000);
    let wall = Chair {
        marks: vec![mark],
        ..chair()
    };
    let at = place(HALL, 100.0, 100.0);
    // Bit 31: it is a bed, and the files of the test have no pose for one.
    let mut game = game(&[sits()], &[(ANN, at)], wall, 0x8000_0001);
    game.tick();
    let seat = game.seat(ANN).unwrap();
    assert_eq!((seat.lies, seat.kind, seat.pose), (true, 19, None));
    assert_eq!(game.at(ANN), place(HALL, 460.0, 200.0));
    assert_eq!(game.wish(ANN), Wish::stand(Look::level(0x4000)));
    assert_eq!(SLEEPING, 49);
}

#[test]
fn on_a_patrol_somebody_sits_for_as_long_as_he_waits_at_the_chair() {
    let ring = Chair {
        patrol: Some((RING[0], 2.0)),
        ..chair()
    };
    let mut ann = linked(nvsim_testkit::placed(ANN, BASE, [0.0; 3]), CHAIR);
    ann.sig = *b"ACHR";
    let task = TaskSpec::new(PATROL, (6, 0, 0)).record(TASK);
    let mut game = game(&[task, ann], &[(ANN, place(HALL, 500.0, 300.0))], ring, 3);
    game.tick();
    // The chair is the nearest marker, so he is there at once.
    assert!(game.seat(ANN).is_some());
    let since = game.now();
    while game.seat(ANN).is_some() {
        assert!(matches!(game.doing(ANN).unwrap().now, Now::Waits(_)));
        game.tick();
    }
    assert_eq!(game.now() - since, 120);
    assert_eq!(game.doing(ANN).unwrap().mark, Some((id(0, RING[0]), false)));
}

#[test]
fn somebody_who_sits_does_so_after_a_load() {
    let at = place(HALL, 100.0, 100.0);
    let mut game = game(&[sits()], &[(ANN, at)], chair(), 0x4000_0003);
    for _ in 0..3 {
        game.tick();
    }
    let mut loaded = game.saved_and_loaded();
    assert_eq!(loaded.seat(ANN), game.seat(ANN));
    for _ in 0..CHOICE {
        assert_eq!(game.tick(), loaded.tick());
    }
    assert_eq!(game.hash(), loaded.hash());
}

#[test]
fn whoever_is_taken_from_his_chair_walks_back_to_it() {
    let at = place(HALL, 100.0, 100.0);
    let mut game = game(&[sits()], &[(ANN, at)], chair(), 0x4000_0003);
    game.tick();
    let far = place(HALL, 900.0, 900.0);
    game.tell(Order::Put(ANN, far));
    // He looks round every five seconds.
    while game.seat(ANN).is_some() {
        game.tick();
        assert!(game.now() <= CHOICE + 2, "he sits in the air");
    }
    assert!(game.at(ANN).at[0] > 800.0, "he goes from where he was put");
    for _ in 0..1200 {
        game.tick();
    }
    assert_eq!(game.seat(ANN), Some(seat(1, RIGHT, RIGHT_AT)));
}

/// Somebody on a patrol over the chair and the marker behind it, where one waits these seconds.
fn round(seconds: f32, at: Spot) -> Game {
    let seat = Chair {
        patrol: Some((BEHIND, seconds)),
        ..chair()
    };
    let mut ann = linked(placed(ANN, BASE, [0.0; 3]), CHAIR);
    ann.sig = *b"ACHR";
    let task = TaskSpec::new(PATROL, (6, 0, 0)).record(TASK);
    let records: &[RecordSpec] = &[task, ann, person(BASE, &[TASK]), furniture(SEAT, 3)];
    let fixed = Fixed {
        chairs: vec![seat],
        ..Fixed::default()
    };
    town(&[(ANN, BASE, at)], records, fixed)
}

#[test]
fn nobody_sits_on_a_chair_he_only_passes_and_nobody_waits_at() {
    // The round is the chair and the marker behind it, and nobody waits at either. He walks
    // from the one to the other and back, and sits down nowhere: not at once, and not when he
    // comes to a marker.
    let mut game = round(0.0, place(HALL, 500.0, 300.0));
    let behind = place(HALL, 900.0, 512.0);
    let mut reached = false;
    for _ in 0..1500 {
        game.tick();
        assert!(game.seat(ANN).is_none(), "he sits in tick {}", game.now());
        if !reached {
            let at = game.at(ANN);
            reached = length(point(at.at), point(behind.at)) < 20.0;
        }
    }
    assert!(reached, "he never walks to the marker behind the chair");
}

#[test]
fn on_a_patrol_somebody_sits_at_the_chair_where_he_waits() {
    // He begins near the marker behind the chair, where nobody waits, walks there, and then
    // back to the chair, where he waits 5 seconds. Coming there he sits down.
    let mut game = round(5.0, place(HALL, 900.0, 400.0));
    let sat = (0..2000).any(|_| {
        game.tick();
        game.seat(ANN).is_some()
    });
    assert!(sat, "he never sits at the chair where he waits");
}

const CID: u32 = 0x72;

/// The tasks of the first person in [`village`] count from here, and those of each next person from sixteen above,
/// so that no two records have one number.
const FIRST_TASK: u32 = 0x90;

/// A chair with three marks: one to each side and one behind it.
fn wide() -> Chair {
    Chair {
        marks: vec![
            (LEFT, LEFT_AT, 0x4000),
            (RIGHT, RIGHT_AT, 0xc000),
            (LEFT, WIDE_AT, 0x4000),
        ],
        ..chair()
    }
}

/// A game in which everybody has his own tasks and his own record. The tasks of the first person count from
/// [`FIRST_TASK`], those of each next person from sixteen above, and his record is [`BASE`] plus his place in the
/// list.
fn village(people: &[(u32, Spot, &[TaskSpec])], fixed: Fixed, marks: u32) -> Game {
    let mut records = poses();
    let mut bodies = Vec::new();
    for (number, (who, at, specs)) in people.iter().enumerate() {
        let number = u32::try_from(number).unwrap();
        let base = BASE + number;
        let first = FIRST_TASK + 0x10 * number;
        let list: Vec<u32> = (first..).take(specs.len()).collect();
        for (spec, id) in specs.iter().zip(&list) {
            records.push(spec.record(*id));
        }
        records.push(person(base, &list));
        bodies.push((*who, base, *at));
    }
    records.push(furniture(SEAT, marks));
    town(&bodies, &records, fixed)
}

/// The event that this task was chosen for somebody, with what was left out before it.
fn chose(person: u32, task: u32, left_out: Vec<LeftOut>) -> AiEvent {
    let event = chosen::Event {
        person: id(0, person),
        task: Some(id(0, task)),
        left_out,
    };
    event.into()
}

/// The event that somebody gave up this task.
fn gave_up_at(person: u32, task: u32, why: Why) -> AiEvent {
    gave_up::Event {
        person: id(0, person),
        task: id(0, task),
        why,
    }
    .into()
}

#[test]
fn one_of_each_of_the_three_kinds_is_on_a_mark_after_the_first_tick() {
    // One chair with three marks, and one person for each kind. Everybody is new, so everybody begins on the nearest
    // free mark at once, and one mark is for one person.
    let at = |x, y| place(HALL, x, y);
    let people = [
        (
            ANN,
            at(100.0, 100.0),
            &[TaskSpec::new(EAT, (0, CHAIR, 0))][..],
        ),
        (
            BEN,
            at(900.0, 100.0),
            &[TaskSpec::new(SLEEP, (0, CHAIR, 0))][..],
        ),
        (
            CID,
            at(100.0, 900.0),
            &[TaskSpec::new(USE_ITEM_AT, (0, CHAIR, 0))][..],
        ),
    ];
    let mut game = village(&people, fixed(wide()), 0x4000_0007);
    let expected = [
        chose(ANN, FIRST_TASK, Vec::new()),
        sat_down(ANN, seat(0, LEFT, LEFT_AT)),
        chose(BEN, FIRST_TASK + 0x10, Vec::new()),
        sat_down(BEN, seat(1, RIGHT, RIGHT_AT)),
        chose(CID, FIRST_TASK + 0x20, Vec::new()),
        sat_down(CID, seat(2, LEFT, WIDE_AT)),
    ];
    assert_eq!(game.tick(), expected);
    assert_eq!(game.seat(ANN), Some(seat(0, LEFT, LEFT_AT)));
    assert_eq!(game.seat(BEN), Some(seat(1, RIGHT, RIGHT_AT)));
    assert_eq!(game.seat(CID), Some(seat(2, LEFT, WIDE_AT)));
}

#[test]
fn through_a_whole_day_each_of_the_three_kinds_keeps_its_hours() {
    // ANN sleeps from 22 to 6, BEN eats at 12, and CID uses a thing at 9 and 10. Behind each task stands a wander
    // where he is, so that somebody whose task is over gets up, the mark is free, and the next task begins.
    let rest = TaskSpec::new(WANDER, (2, 0, 0));
    let at = |x, y| place(HALL, x, y);
    let people = [
        (
            ANN,
            at(100.0, 100.0),
            &[TaskSpec::new(SLEEP, (0, CHAIR, 0)).from(22, 8), rest][..],
        ),
        (
            BEN,
            at(900.0, 100.0),
            &[TaskSpec::new(EAT, (0, CHAIR, 0)).from(12, 1), rest][..],
        ),
        (
            CID,
            at(100.0, 900.0),
            &[TaskSpec::new(USE_ITEM_AT, (0, CHAIR, 0)).from(9, 2), rest][..],
        ),
    ];
    let mut game = village(&people, fixed(wide()), 0x4000_0007);
    // At midnight ANN is new and his hour is one of his, so he is on the mark at once. The others stand.
    game.tick();
    assert_eq!(game.seat(ANN), Some(seat(0, LEFT, LEFT_AT)));
    assert_eq!((game.seat(BEN), game.seat(CID)), (None, None));
    // At nine CID's task begins and ANN's hours are over.
    game.tell(Order::Hour(9.0));
    for _ in 0..CHOICE + 60 {
        game.tick();
    }
    assert_eq!(game.seat(ANN), None, "he sits after his hours");
    let sat = (0..2000).any(|_| {
        game.tick();
        game.seat(CID).is_some()
    });
    assert!(sat, "he never sits down at nine");
    assert_eq!(game.seat(CID), Some(seat(2, LEFT, WIDE_AT)));
    assert_eq!(game.seat(BEN), None);
    // At twelve BEN eats, and CID's two hours are over.
    game.tell(Order::Hour(12.0));
    for _ in 0..CHOICE + 60 {
        game.tick();
    }
    assert_eq!(game.seat(CID), None, "he sits after his hours");
    let sat = (0..2000).any(|_| {
        game.tick();
        game.seat(BEN).is_some()
    });
    assert!(sat, "he never sits down at twelve");
    assert_eq!(game.seat(BEN), Some(seat(1, RIGHT, RIGHT_AT)));
    // At thirteen BEN's hour is over, and nobody sits.
    game.tell(Order::Hour(13.0));
    for _ in 0..CHOICE + 60 {
        game.tick();
    }
    assert_eq!(
        (game.seat(ANN), game.seat(BEN), game.seat(CID)),
        (None, None, None)
    );
    // At 22 ANN sleeps again, and at 6 the next morning his hours are over.
    game.tell(Order::Hour(22.0));
    let sat = (0..CHOICE + 60).any(|_| {
        game.tick();
        game.seat(ANN).is_some()
    });
    assert!(sat, "he never sits down at 22");
    assert_eq!(game.seat(ANN), Some(seat(0, LEFT, LEFT_AT)));
    game.tell(Order::Hour(6.0));
    for _ in 0..CHOICE + 60 {
        game.tick();
    }
    assert_eq!(game.seat(ANN), None, "he sits after his hours");
}

#[test]
fn two_who_sleep_on_one_bed_and_the_second_takes_it_when_the_first_gets_up() {
    // One mark, and bit 31 says that it is a bed. ANN sleeps at midnight for one hour, BEN at any time.
    let bed = Chair {
        marks: vec![(LEFT, LEFT_AT, 0x4000)],
        ..chair()
    };
    let at = |x, y| place(HALL, x, y);
    let people = [
        (
            ANN,
            at(100.0, 100.0),
            &[TaskSpec::new(SLEEP, (0, CHAIR, 0)).from(0, 1)][..],
        ),
        (
            BEN,
            at(900.0, 100.0),
            &[TaskSpec::new(SLEEP, (0, CHAIR, 0))][..],
        ),
    ];
    let mut game = village(&people, fixed(bed), 0x8000_0001);
    // ANN is on the bed at once, and BEN gives up: the one mark is taken. The files have no pose for a bed, so he
    // lies at the mark itself.
    let lies = Seat {
        lies: true,
        pose: None,
        ..seat(0, LEFT, LEFT_AT)
    };
    let why = Why::NoMark(id(0, CHAIR), WhyNoMark::Taken);
    let expected = [
        chose(ANN, FIRST_TASK, Vec::new()),
        sat_down::Event {
            person: id(0, ANN),
            seat: lies,
            left_out: Vec::new(),
        }
        .into(),
        chose(BEN, FIRST_TASK + 0x10, Vec::new()),
        gave_up_at(BEN, FIRST_TASK + 0x10, why),
    ];
    assert_eq!(game.tick(), expected);
    assert_eq!(game.seat(ANN), Some(lies));
    assert_eq!(game.seat(BEN), None);
    // When his hour is over ANN gets up, and BEN walks to the bed and lies down on it.
    game.tell(Order::Hour(1.0));
    for _ in 0..CHOICE + 60 {
        game.tick();
    }
    assert_eq!(game.seat(ANN), None, "he lies after his hour");
    let sat = (0..2000).any(|_| {
        game.tick();
        game.seat(BEN).is_some()
    });
    assert!(sat, "he never lies down on the bed");
    assert_eq!(game.seat(BEN), Some(lies));
}

#[test]
fn whoever_is_on_a_mark_of_his_piece_is_there_after_a_load() {
    let at = |x, y| place(HALL, x, y);
    let people = [
        (
            ANN,
            at(100.0, 100.0),
            &[TaskSpec::new(EAT, (0, CHAIR, 0))][..],
        ),
        (
            BEN,
            at(900.0, 100.0),
            &[TaskSpec::new(SLEEP, (0, CHAIR, 0))][..],
        ),
        (
            CID,
            at(100.0, 900.0),
            &[TaskSpec::new(USE_ITEM_AT, (0, CHAIR, 0))][..],
        ),
    ];
    let mut game = village(&people, fixed(wide()), 0x4000_0007);
    for _ in 0..3 {
        game.tick();
    }
    let mut loaded = game.saved_and_loaded();
    assert_eq!(loaded.seat(ANN), game.seat(ANN));
    assert_eq!(loaded.seat(BEN), game.seat(BEN));
    assert_eq!(loaded.seat(CID), game.seat(CID));
    for _ in 0..70 {
        assert_eq!(game.tick(), loaded.tick());
        assert_eq!(game.hash(), loaded.hash());
    }
}

#[test]
fn a_radius_of_two_hundred_does_not_keep_him_from_the_mark() {
    // The radius makes no area around the piece for these kinds: claim C32 of `specs/actors/tasks-of-a-person.md`.
    // ANN sits, is put far away, and walks back to the mark all the same.
    let at = place(HALL, 100.0, 100.0);
    let people = [(ANN, at, &[TaskSpec::new(SLEEP, (0, CHAIR, 200))][..])];
    let mut game = village(&people, fixed(chair()), 0x4000_0003);
    game.tick();
    assert!(game.seat(ANN).is_some());
    game.tell(Order::Put(ANN, place(HALL, 900.0, 900.0)));
    // He looks round every five seconds, gets up, and walks back.
    while game.seat(ANN).is_some() {
        game.tick();
        assert!(game.now() <= CHOICE + 2, "he sits in the air");
    }
    let sat = (0..2000).any(|_| {
        game.tick();
        game.seat(ANN).is_some()
    });
    assert!(sat, "he never comes back to the mark");
    assert_eq!(game.seat(ANN), Some(seat(1, RIGHT, RIGHT_AT)));
}

#[test]
fn what_is_not_a_piece_is_left_out_with_its_reason() {
    // Behind each task stands a wander where he is, and that one is taken.
    let rest = TaskSpec::new(WANDER, (2, 0, 0));
    let at = place(HALL, 100.0, 100.0);
    let cases = [
        // A Sleep whose place is where he stands.
        (TaskSpec::new(SLEEP, (2, 0, 0)), WhyNot::NoFurniture),
        // A Sleep that names a marker, which is no piece of furniture.
        (TaskSpec::new(SLEEP, (0, RING[0], 0)), WhyNot::NoFurniture),
        // A Sleep that looks for a bed by itself, and an Eat that looks for a seat and food: nobody knows the rule
        // by which one is chosen, so the person stays where he is: claims C33 and the request `actor-task-wander`.
        (TaskSpec::new(SLEEP, (4, 0, 200)), WhyNot::Place(4)),
        (TaskSpec::new(EAT, (5, 0, 200)), WhyNot::Place(5)),
    ];
    for (task, why) in cases {
        let people = [(ANN, at, &[task, rest][..])];
        let mut game = village(&people, fixed(chair()), 0x4000_0003);
        let left = LeftOut {
            task: id(0, FIRST_TASK),
            why,
        };
        assert_eq!(
            game.tick(),
            [chose(ANN, FIRST_TASK + 1, vec![left])],
            "{why:?}"
        );
        assert_eq!(game.seat(ANN), None, "{why:?}");
    }
}

#[test]
fn a_sleep_whose_place_is_the_linked_reference_goes_to_the_piece() {
    // The linked reference of ANN is the chair, and his task names no reference at all.
    let mut ann = linked(placed(ANN, BASE, [0.0; 3]), CHAIR);
    ann.sig = *b"ACHR";
    let sleep = TaskSpec::new(SLEEP, (6, 0, 0)).record(FIRST_TASK);
    let records: Vec<_> = [
        sleep,
        ann,
        person(BASE, &[FIRST_TASK]),
        furniture(SEAT, 0x4000_0003),
    ]
    .into_iter()
    .chain(poses())
    .collect();
    let at = place(HALL, 100.0, 100.0);
    let mut game = town(&[(ANN, BASE, at)], &records, fixed(chair()));
    assert_eq!(
        game.tick(),
        [
            chose(ANN, FIRST_TASK, Vec::new()),
            sat_down(ANN, seat(0, LEFT, LEFT_AT))
        ]
    );
    assert_eq!(game.seat(ANN), Some(seat(0, LEFT, LEFT_AT)));
}

#[test]
fn a_piece_without_a_mark_that_can_be_used_is_left_out_with_that_reason() {
    // No model with marks, or all of them switched off: the task is left out, and the next one is taken. A journey to
    // the same piece goes on as it did, and gives up there: `a_chair_without_a_mark_is_told_and_nobody_goes_there`.
    let rest = TaskSpec::new(WANDER, (2, 0, 0));
    let at = place(HALL, 100.0, 100.0);
    let bare = Chair {
        marks: Vec::new(),
        ..chair()
    };
    for (piece, marks) in [(bare, 0x4000_0003), (chair(), 0x4000_0000)] {
        let people = [(ANN, at, &[TaskSpec::new(SLEEP, (0, CHAIR, 0)), rest][..])];
        let mut game = village(&people, fixed(piece), marks);
        let left = LeftOut {
            task: id(0, FIRST_TASK),
            why: WhyNot::NoMark,
        };
        assert_eq!(game.tick(), [chose(ANN, FIRST_TASK + 1, vec![left])]);
        assert_eq!(game.seat(ANN), None);
        assert!(stands_at(&game, ANN, at));
    }
}

#[test]
fn a_piece_that_is_switched_off_is_left_out_with_that_reason() {
    // For the three kinds that go to a piece, and for a journey to one: the task is not taken while the piece is off,
    // and the next one is.
    let rest = TaskSpec::new(WANDER, (2, 0, 0));
    let at = place(HALL, 100.0, 100.0);
    for kind in [SLEEP, EAT, USE_ITEM_AT, TRAVEL] {
        let people = [(ANN, at, &[TaskSpec::new(kind, (0, CHAIR, 0)), rest][..])];
        let with_off = Fixed {
            off: [CHAIR].into(),
            ..fixed(chair())
        };
        let mut game = village(&people, with_off, 0x4000_0003);
        let left = LeftOut {
            task: id(0, FIRST_TASK),
            why: WhyNot::Nowhere,
        };
        assert_eq!(
            game.tick(),
            [chose(ANN, FIRST_TASK + 1, vec![left])],
            "{kind}"
        );
        assert_eq!(game.seat(ANN), None, "{kind}");
        assert!(stands_at(&game, ANN, at), "{kind}");
    }
    // A patrol whose linked reference is the piece that is off is left out as well.
    let mut ann = linked(placed(ANN, BASE, [0.0; 3]), CHAIR);
    ann.sig = *b"ACHR";
    let patrol = TaskSpec::new(PATROL, (6, 0, 0)).record(FIRST_TASK);
    let rest = TaskSpec::new(WANDER, (2, 0, 0)).record(FIRST_TASK + 1);
    let records: Vec<_> = [
        patrol,
        rest,
        ann,
        person(BASE, &[FIRST_TASK, FIRST_TASK + 1]),
        furniture(SEAT, 0x4000_0003),
    ]
    .into_iter()
    .chain(poses())
    .collect();
    let with_off = Fixed {
        off: [CHAIR].into(),
        ..fixed(chair())
    };
    let mut game = town(&[(ANN, BASE, at)], &records, with_off);
    let left = LeftOut {
        task: id(0, FIRST_TASK),
        why: WhyNot::Nowhere,
    };
    assert_eq!(game.tick(), [chose(ANN, FIRST_TASK + 1, vec![left])]);
    assert_eq!(game.seat(ANN), None);
    assert!(stands_at(&game, ANN, at));
}

#[test]
fn a_marker_that_is_switched_off_still_says_where_a_journey_ends_and_is_no_place_of_a_patrol() {
    let at = place(HALL, 100.0, 100.0);
    let with_off = || Fixed {
        off: [BEHIND].into(),
        ..fixed(chair())
    };
    let rest = TaskSpec::new(WANDER, (2, 0, 0));
    let journey = TaskSpec::new(TRAVEL, (0, BEHIND, 100));
    let mut game = village(&[(ANN, at, &[journey, rest][..])], with_off(), 0x4000_0003);
    let told = game.tick();
    assert_eq!(told.first(), Some(&chose(ANN, FIRST_TASK, Vec::new())));

    let mut ann = linked(placed(ANN, BASE, [0.0; 3]), BEHIND);
    ann.sig = *b"ACHR";
    let records = [
        TaskSpec::new(PATROL, (6, 0, 0)).record(FIRST_TASK),
        rest.record(FIRST_TASK + 1),
        ann,
        person(BASE, &[FIRST_TASK, FIRST_TASK + 1]),
    ];
    let mut game = town(&[(ANN, BASE, at)], &records, with_off());
    let left = LeftOut {
        task: id(0, FIRST_TASK),
        why: WhyNot::Nowhere,
    };
    let told = game.tick();
    assert_eq!(told.first(), Some(&chose(ANN, FIRST_TASK + 1, vec![left])));
}

#[test]
fn a_mark_counts_as_moved_only_when_it_is_not_where_it_was_taken() {
    let spot = |at: [f32; 3]| Spot {
        space: Space::Inside(id(0, HALL)),
        at,
    };
    let mark = |at: [f32; 3]| Mark {
        kind: LEFT,
        spot: spot(at),
        look: 0,
    };
    let seat = |mark_at: Option<Spot>| Seat {
        furniture: id(0, CHAIR),
        mark: 0,
        kind: LEFT,
        lies: false,
        act: Act::Stays,
        pose: None,
        mark_at,
    };
    let was = [LEFT_AT[0], LEFT_AT[1], 0.0];
    // A save from before version 2 kept no place, and that is no move, wherever the mark is now.
    assert!(!moved(&seat(None), &mark([900.0, 900.0, 0.0])));
    // The same place, and a nudge of a unit, are no move.
    assert!(!moved(&seat(Some(spot(was))), &mark(was)));
    assert!(!moved(
        &seat(Some(spot(was))),
        &mark([was[0] + 1.0, was[1], was[2]])
    ));
    // A hundred units up, down or aside are a move.
    for at in [
        [was[0], was[1], was[2] + 100.0],
        [was[0], was[1], was[2] - 100.0],
        [was[0] + 100.0, was[1], was[2]],
    ] {
        assert!(moved(&seat(Some(spot(was))), &mark(at)), "{at:?}");
    }
    // Another space is a move, however near the mark is.
    let elsewhere = Mark {
        spot: Spot {
            space: Space::World(id(0, 1)),
            at: was,
        },
        ..mark(was)
    };
    assert!(moved(&seat(Some(spot(was))), &elsewhere));
}
