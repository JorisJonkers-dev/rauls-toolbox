// SPDX-License-Identifier: GPL-3.0-only

//! People and chairs in the small game of the tests.

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::Walk;
use nvsim_conditions::Unanswered;
use nvsim_testkit::{id, placed};

use super::*;
use crate::doing::Now;
use crate::events::{chosen, done, gave_up};
use crate::made::game::{
    BEHIND, Chair, Fixed, Game, HALL, KIND_OF_MARK, Order, RING, SITTING, SLEEPING, place, town,
};
use crate::made::people::{
    PATROL, TRAVEL, TaskSpec, WANDER, condition, furniture, idle, linked, person,
};
use crate::numbers::{ARRIVED, CHOICE};

const ANN: u32 = 0x70;
const BEN: u32 = 0x71;
const BASE: u32 = 0x60;
const TASK: u32 = 0x20;
/// A chair in the hall, and its record.
const CHAIR: u32 = 0x48;
const SEAT: u32 = 0x49;
/// The poses: that of somebody on a chair, and the two ways to sit down on one.
const RESTS: u32 = 0x82;
/// The numbers of the marks at the two sides of the chair.
const LEFT: u8 = 11;
const RIGHT: u8 = 12;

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
    let marks = vec![
        (LEFT, [460.0, 200.0], 0x4000),
        (RIGHT, [564.0, 200.0], 0xc000),
    ];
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

fn seat(mark: u8, kind: u8) -> Seat {
    Seat {
        furniture: id(0, CHAIR),
        mark,
        kind,
        lies: false,
        act: Act::Stays,
        pose: Some(id(0, RESTS)),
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
    let seat = seat(1, RIGHT);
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
    assert_eq!(game.seat(ANN), Some(seat(0, LEFT)));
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
        sat_down(ANN, seat(0, LEFT)),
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
    assert_eq!(game.seat(BEN), Some(seat(0, LEFT)));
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
    assert_eq!(game.seat(ANN), Some(seat(1, RIGHT)));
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
