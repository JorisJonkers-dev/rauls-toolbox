// SPDX-License-Identifier: GPL-3.0-only

//! A machine goes out of a session, and the others go on.

use std::time::Duration;

use nvsim_core::{PeerId, Tick};
use nvsim_net::WhyOver;
use nvsim_testkit::Weather;
use nvsim_world::stores::positions::POSITIONS;

use crate::testing::{
    CHARACTER, Figures, Table, Wrong, at, busy_game, game, made, moved, reference,
};
use crate::{HOST, HostSetup, NotSent, Numbers, Outcome, SessionEvent};

fn with_figures() -> HostSetup {
    HostSetup {
        characters: Box::new(Figures),
        ..HostSetup::default()
    }
}

fn all_equal(table: &mut Table) {
    let states = table.states();
    assert!(states.iter().all(|state| *state == states[0]), "{states:?}");
}

/// Who came and went, as the host said it.
fn came_and_went(table: &Table) -> Vec<SessionEvent> {
    let said = table.seats[0].said.iter();
    let of_players =
        |event: &&SessionEvent| matches!(event, SessionEvent::Joined(_) | SessionEvent::Left(..));
    said.filter(of_players).cloned().collect()
}

#[test]
fn a_machine_that_says_nothing_is_dropped_with_a_command() {
    let mut table = Table::new(4, Weather::STORM, game(Vec::new()), with_figures());
    let stays = table.add(game(Vec::new()));
    let stops = table.add(game(Vec::new()));
    table.run(Duration::from_secs(2));
    let stands = |table: &mut Table, seat: usize, number| {
        let simulation = table.seats[seat].session.simulation();
        at(simulation, made(number)).map(|[_, _, z]| z)
    };
    assert_eq!(stands(&mut table, stays, 1), Some(0.0));

    // Its program hangs. After ten seconds the others go on without it.
    table.seats[stops].gone = true;
    table.run(Duration::from_secs(9));
    assert!(
        !table.seats[0]
            .said
            .contains(&SessionEvent::Left(PeerId(2), WhyOver::Silent))
    );
    table.run(Duration::from_secs(5));
    let said: Vec<_> = table.seats[0]
        .said
        .iter()
        .filter(|event| !matches!(event, SessionEvent::Answered { .. }))
        .cloned()
        .collect();
    assert_eq!(
        said,
        [
            SessionEvent::Joined(PeerId(1)),
            SessionEvent::Joined(PeerId(2)),
            SessionEvent::Left(PeerId(2), WhyOver::Silent),
        ]
    );
    for seat in [0, stays] {
        assert_eq!(stands(&mut table, seat, 0), Some(0.0));
        assert_eq!(stands(&mut table, seat, 1), Some(-9000.0));
    }
    // When it wakes up it hears why.
    table.seats[stops].gone = false;
    let sent = table
        .peer(stops)
        .send(&moved(reference(0), [0.0; 3]))
        .unwrap();
    table.run(Duration::from_secs(1));
    let outcome = Outcome::Lost;
    let end = [
        SessionEvent::Answered { seq: sent, outcome },
        SessionEvent::Over(WhyOver::Silent),
    ];
    assert_eq!(table.seats[stops].said, end);
    let again = table.peer(stops).send(&moved(reference(0), [0.0; 3]));
    assert_eq!(again, Err(NotSent::NotPlaying));
    table.seats[stops].gone = true;
    let states = table.states();
    assert_eq!(states[0], states[1]);
}

#[test]
fn who_leaves_is_gone_and_when_the_host_leaves_it_is_over_for_all() {
    let mut table = Table::new(8, Weather::STORM, game(Vec::new()), HostSetup::default());
    let (first, second) = (table.add(game(Vec::new())), table.add(game(Vec::new())));
    table.run(Duration::from_secs(1));
    let seat = &mut table.seats[first];
    let said = seat.session.leave(&mut seat.link);
    assert_eq!(said, [SessionEvent::Over(WhyOver::Left)]);
    assert_eq!(seat.session.leave(&mut seat.link), []);
    table.run(Duration::from_secs(1));
    let left = SessionEvent::Left(PeerId(1), WhyOver::Left);
    assert_eq!(table.seats[0].said.last(), Some(&left));

    let seq = table.host().send(&moved(reference(0), [0.0; 3])).unwrap();
    let seat = &mut table.seats[0];
    let said = seat.session.leave(&mut seat.link);
    let outcome = Outcome::Lost;
    let lost = SessionEvent::Answered { seq, outcome };
    assert_eq!(said, [lost, SessionEvent::Over(WhyOver::Left)]);
    let refused = seat.session.send(&moved(reference(0), [0.0; 3]));
    assert_eq!(refused, Err(NotSent::NotPlaying));
    table.run(Duration::from_secs(1));
    assert_eq!(
        table.seats[second].said,
        [SessionEvent::Over(WhyOver::Left)]
    );
}

/// Sent away in the moment in which it comes in, its character is on its way into the world and goes out again. Then it
/// joins once more.
#[test]
fn who_is_sent_away_goes_everywhere_in_the_same_tick_and_can_join_again() {
    let mut table = Table::new(41, Weather::STORM, game(Vec::new()), with_figures());
    let stays = table.add(game(Vec::new()));
    let first = table.knock(game(Vec::new()));
    let joined = SessionEvent::Joined(PeerId(2));
    while !table.seats[0].said.contains(&joined) {
        table.step();
    }
    let host = &mut table.seats[0];
    let crate::Session::Host(session) = &mut host.session else {
        panic!("the first seat is the host's");
    };
    assert!(!session.send_away(HOST, &mut host.link));
    assert!(session.send_away(PeerId(2), &mut host.link));
    assert!(!session.send_away(PeerId(2), &mut host.link));
    table.run(Duration::from_secs(1));
    let over = SessionEvent::Over(WhyOver::SentAway);
    assert_eq!(table.seats[first].said.last(), Some(&over));
    table.seats[first].gone = true;
    let again = table.add(game(Vec::new()));
    table.run(Duration::from_secs(1));

    let expected = [
        SessionEvent::Joined(PeerId(1)),
        joined,
        SessionEvent::Left(PeerId(2), WhyOver::SentAway),
        SessionEvent::Joined(PeerId(3)),
    ];
    assert_eq!(came_and_went(&table), expected);
    assert_eq!(table.peer(again).me(), Some(PeerId(3)));
    // The mark of a value names the tick and the command that wrote it.
    let marks = [0, stays].map(|seat| {
        let positions = table.seats[seat].session.simulation().sim().world();
        let positions = positions.stores().get(POSITIONS);
        assert_eq!(positions.get(made(1)).unwrap().xyz(), [2.0, 0.0, -9000.0]);
        assert_eq!(positions.get(made(2)).unwrap().xyz(), [3.0, 0.0, 0.0]);
        positions.mark(made(1)).cloned()
    });
    assert_eq!(marks[0], marks[1]);
    all_equal(&mut table);
}

/// The player leaves so many milliseconds after the machine said that it plays: before its character is in the world,
/// about then, and after it.
#[test]
fn who_leaves_at_any_moment_leaves_nothing_behind() {
    for wait in [0, 30, 60, 90, 120, 150, 300] {
        let mut table = Table::new(42, Weather::STORM, game(Vec::new()), with_figures());
        let stays = table.add(game(Vec::new()));
        let leaves = table.add(game(Vec::new()));
        table.run(Duration::from_millis(wait));
        let seat = &mut table.seats[leaves];
        let seq = seat.session.send(&moved(reference(0), [0.0; 3])).unwrap();
        let said = seat.session.leave(&mut seat.link);
        let outcome = Outcome::Lost;
        let lost = SessionEvent::Answered { seq, outcome };
        assert_eq!(said, [lost, SessionEvent::Over(WhyOver::Left)]);
        seat.gone = true;
        table.run(Duration::from_secs(1));
        let left = SessionEvent::Left(PeerId(2), WhyOver::Left);
        assert_eq!(came_and_went(&table).last(), Some(&left));
        for seat in [0, stays] {
            let simulation = table.seats[seat].session.simulation();
            assert_eq!(at(simulation, made(0)), Some([1.0, 0.0, 0.0]));
            assert_eq!(at(simulation, made(1)), Some([2.0, 0.0, -9000.0]));
        }
        all_equal(&mut table);
    }
}

#[test]
fn a_machine_that_cannot_keep_up_is_dropped_although_it_speaks() {
    let mut table = Table::new(43, Weather::FINE, busy_game(), HostSetup::default());
    let (stays, slow) = (table.add(busy_game()), table.add(busy_game()));
    // It makes at most 20 ticks in a second.
    table.seats[slow].frame = Duration::from_millis(400);
    table.run(Duration::from_secs(11));
    assert_eq!(table.seats[slow].said, []);
    table.run(Duration::from_secs(5));
    let left = SessionEvent::Left(PeerId(2), WhyOver::Behind);
    assert_eq!(came_and_went(&table).last(), Some(&left));
    let over = SessionEvent::Over(WhyOver::Behind);
    assert_eq!(table.seats[slow].said, [over]);
    table.seats[slow].gone = true;
    assert_eq!(table.seats[stays].said, []);
    all_equal(&mut table);
}

/// Nobody can hear an answer before a message went there and one came back. Whoever is new is not silent meanwhile, also
/// when that takes longer than a machine that plays may say nothing.
#[test]
fn who_is_new_on_a_long_way_is_not_silent() {
    let far = Weather {
        fastest: Duration::from_millis(600),
        slowest: Duration::from_millis(600),
        ..Weather::FINE
    };
    let numbers = Numbers {
        drop_after: Duration::from_secs(1),
        ..Numbers::default()
    };
    let setup = HostSetup {
        numbers,
        ..HostSetup::default()
    };
    let mut table = Table::new(45, far, busy_game(), setup);
    let (_, back, link) = table.connect();
    let session = crate::Session::join(busy_game(), back, crate::JoinSetup::new(CHARACTER));
    let seat = table.sit(session, link);
    table.run(Duration::from_secs(10));
    let joined = SessionEvent::Joined(PeerId(1));
    assert_eq!(&table.seats[seat].said[1..], std::slice::from_ref(&joined));
    assert_eq!(came_and_went(&table), [joined]);
    all_equal(&mut table);
}

/// A machine that waits for a part of the state makes no tick. It says that it is there all the same.
#[test]
fn a_machine_that_stands_still_is_not_silent() {
    let numbers = Numbers {
        behind: 10_000,
        ..Numbers::default()
    };
    let setup = HostSetup {
        numbers,
        ..HostSetup::default()
    };
    let mut table = Table::new(44, Weather::FINE, game(Vec::new()), setup);
    let wrong = Wrong {
        first: Tick(100),
        every: 0,
        references: vec![reference(0)],
        by: 5.0,
    };
    let waits = table.add(game(vec![Box::new(wrong)]));
    let slow = Weather {
        bulk_per_second: 20,
        ..Weather::FINE
    };
    table.net.set_weather(slow);
    table.run(Duration::from_secs(15));
    let now = table.net.now();
    let stood = table.peer(waits).waits(now).unwrap();
    assert!(stood > Duration::from_secs(11), "{stood:?}");
    table.net.set_weather(Weather::FINE);
    table.run(Duration::from_secs(10));
    let said = &table.seats[waits].said;
    assert!(matches!(said[..], [SessionEvent::Repaired(_)]), "{said:?}");
    all_equal(&mut table);
}
