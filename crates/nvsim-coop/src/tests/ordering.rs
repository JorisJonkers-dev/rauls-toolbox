// SPDX-License-Identifier: GPL-3.0-only

//! One order of the commands on every machine.

use std::collections::BTreeMap;
use std::time::Duration;

use nvsim_core::{Answer, PeerId, Refusal, Tick};
use nvsim_net::{Channel, Loopback, Message, Transport as _, WhyOver, loopback};
use nvsim_testkit::Weather;

use crate::testing::{
    REFERENCES, Table, at, busy_game, game, id, moved, placed_at, reference, tick,
};
use crate::{Characters, HOST, Host, HostSetup, NotSent, Outcome, Peer, SessionEvent};

/// A host and three players in a storm, who play for this long.
fn a_party(seed: u64, time: Duration) -> Table {
    let mut table = Table::new(seed, Weather::STORM, busy_game(), HostSetup::default());
    for _ in 0..3 {
        table.add(busy_game());
    }
    let all: Vec<_> = (0..REFERENCES).map(reference).collect();
    table.play(time, &all);
    table
}

/// The answers that a machine got, by the number of the command.
fn answers(said: &[SessionEvent]) -> BTreeMap<u64, Outcome> {
    let mut answers = BTreeMap::new();
    for event in said {
        if let SessionEvent::Answered { seq, outcome } = event {
            let before = answers.insert(*seq, outcome.clone());
            assert_eq!(before, None, "the command {seq} is answered twice");
        }
    }
    answers
}

#[test]
fn every_machine_makes_the_same_ticks_from_the_commands_of_all() {
    let mut table = a_party(1, Duration::from_secs(50));
    let states = table.states();
    assert!(states[0].0 > Tick(2900), "{:?}", states[0]);
    assert_eq!(states, [states[0]; 4]);
    for seat in &table.seats {
        let answers = answers(&seat.said);
        assert!(answers.len() > 100, "{}", answers.len());
        assert!(
            (1..)
                .zip(answers.keys())
                .all(|(number, seq)| number == *seq)
        );
        let of = |wanted: fn(&Answer) -> bool| {
            let answers = answers.values();
            answers
                .filter(|outcome| matches!(outcome, Outcome::Answer(answer) if wanted(answer)))
                .count()
        };
        assert!(of(|answer| matches!(answer, Answer::Applied { .. })) > 50);
        assert!(of(|answer| matches!(answer, Answer::Refused(Refusal::Impossible { .. }))) > 10);
    }
}

#[test]
fn a_seed_gives_the_same_session_again() {
    let run = |seed| {
        let mut table = a_party(seed, Duration::from_secs(8));
        let states = table.states();
        let said: Vec<_> = table.seats.into_iter().map(|seat| seat.said).collect();
        (states, said)
    };
    assert_eq!(run(5), run(5));
    assert_ne!(run(5), run(6));
}

#[test]
fn a_command_applies_in_one_tick_for_all_and_its_player_gets_the_answer() {
    let (mut here, mut there) = loopback();
    let mut host = Host::new(game(Vec::new()), HostSetup::default());
    let me = host.seat(Loopback::LINK);
    let rules = host.rules().clone();
    let mut peer = Peer::seated(
        game(Vec::new()),
        Loopback::LINK,
        me,
        rules,
        host.numbers().clone(),
    );
    let second = Duration::from_secs(1);
    assert_eq!(
        host.poll(second, &mut here),
        [SessionEvent::Joined(PeerId(1))]
    );
    assert_eq!(peer.poll(second, &mut there), []);

    assert_eq!(host.send(&moved(reference(0), [1.0; 3])), Ok(1));
    assert_eq!(peer.send(&moved(reference(0), [2.0; 3])), Ok(1));
    assert_eq!(peer.send(&placed_at(id(0, 1), [3.0; 3])), Ok(2));
    let (mut to_host, mut to_peer) = (Vec::new(), Vec::new());
    for frame in 1..=10 {
        let now = second + Duration::from_millis(20) * frame;
        to_peer.extend(peer.poll(now, &mut there));
        to_host.extend(host.poll(now, &mut here));
    }
    // The number of a player settles who comes first in a tick, so the second one has the last word.
    for simulation in [host.simulation(), peer.simulation()] {
        assert_eq!(at(simulation, reference(0)), Some([2.0; 3]));
    }
    let Outcome::Answer(Answer::Applied {
        tick: applied,
        created: None,
    }) = answers(&to_host)[&1]
    else {
        panic!("{to_host:?}");
    };
    let of_peer = answers(&to_peer);
    let made = nvdata_resolve::FormId::run_time(nvdata_resolve::LocalId::new(0).unwrap());
    let answer = |created| {
        Outcome::Answer(Answer::Applied {
            tick: applied,
            created,
        })
    };
    assert_eq!(of_peer, [(1, answer(None)), (2, answer(Some(made)))].into());
}

#[test]
fn a_machine_without_a_batch_waits_and_then_catches_up() {
    let mut table = Table::new(3, Weather::FINE, busy_game(), HostSetup::default());
    let seat = table.add(busy_game());
    // Several frames in a tick, so in most of them none is due.
    table.seats[seat].frame = Duration::from_millis(5);
    table.run(Duration::from_secs(1));
    let now = table.net.now();
    assert_eq!(table.peer(seat).waits(now), None);

    // The link stalls for two seconds. Everything that was sent arrives after that.
    let stalled = Weather {
        fastest: Duration::from_secs(2),
        slowest: Duration::from_secs(2),
        ..Weather::FINE
    };
    table.net.set_weather(stalled);
    table.run(Duration::from_millis(1500));
    let now = table.net.now();
    let stands = tick(table.peer(seat).simulation());
    let waits = table.peer(seat).waits(now).unwrap();
    assert!(waits > Duration::from_secs(1), "{waits:?}");
    assert!(tick(table.host().simulation()).0 > stands.0 + 60);

    table.net.set_weather(Weather::FINE);
    table.run(Duration::from_millis(2500));
    let (host, peer) = (
        tick(table.host().simulation()),
        tick(table.peer(seat).simulation()),
    );
    assert!(host.0 - peer.0 < 10, "{host} and {peer}");
    let now = table.net.now();
    assert_eq!(table.peer(seat).waits(now), None);
    let states = table.states();
    assert_eq!(states[0], states[1]);
}

/// The character of each player is a reference to the object 2 that stands at the place of their number, and goes far
/// away when they leave.
struct Figures;

impl Characters for Figures {
    fn enter(&mut self, peer: PeerId) -> Option<nvsim_game::Command> {
        Some(placed_at(id(0, 2), [f32::from(peer.0), 0.0, 0.0]))
    }

    fn leave(
        &mut self,
        peer: PeerId,
        character: Option<nvdata_resolve::FormId>,
    ) -> Option<nvsim_game::Command> {
        Some(moved(character?, [f32::from(peer.0), 0.0, -9000.0]))
    }
}

#[test]
fn a_machine_that_stays_behind_is_dropped_with_a_command() {
    let setup = HostSetup {
        characters: Box::new(Figures),
        ..HostSetup::default()
    };
    let mut table = Table::new(4, Weather::STORM, game(Vec::new()), setup);
    let stays = table.add(game(Vec::new()));
    let stops = table.add(game(Vec::new()));
    table.run(Duration::from_secs(2));
    let figure =
        |number| nvdata_resolve::FormId::run_time(nvdata_resolve::LocalId::new(number).unwrap());
    let stands = |table: &mut Table, seat: usize, number| {
        let simulation = table.seats[seat].session.simulation();
        at(simulation, figure(number)).map(|[_, _, z]| z)
    };
    assert_eq!(stands(&mut table, stays, 1), Some(0.0));

    // Its program hangs. After ten seconds the others go on without it.
    table.seats[stops].gone = true;
    table.run(Duration::from_secs(9));
    assert!(
        !table.seats[0]
            .said
            .contains(&SessionEvent::Left(PeerId(2), WhyOver::Behind))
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
            SessionEvent::Left(PeerId(2), WhyOver::Behind),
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
        SessionEvent::Over(WhyOver::Behind),
    ];
    assert_eq!(table.seats[stops].said, end);
    let again = table.peer(stops).send(&moved(reference(0), [0.0; 3]));
    assert_eq!(again, Err(NotSent::NotPlaying));
    table.seats[stops].gone = true;
    let states = table.states();
    assert_eq!(states[0], states[1]);
}

#[test]
fn who_sends_too_much_or_nonsense_costs_only_themselves() {
    let mut table = Table::new(5, Weather::FINE, game(Vec::new()), HostSetup::default());
    let loud = table.add(game(Vec::new()));
    let broken = table.add(game(Vec::new()));
    table.run(Duration::from_secs(1));
    // More than wait for one batch, and more than one batch names. Each of them has an answer all the same.
    for number in 0..1500_u16 {
        let to = [f32::from(number), 0.0, 0.0];
        table.peer(loud).send(&moved(reference(1), to)).unwrap();
        table.host().send(&moved(reference(2), to)).unwrap();
    }
    table.run(Duration::from_secs(1));
    for seat in [0, loud] {
        let answers = answers(&table.seats[seat].said);
        assert_eq!(answers.len(), 1500);
        let dropped = answers
            .values()
            .filter(|outcome| **outcome == Outcome::Answer(Answer::Dropped));
        assert_eq!(
            dropped.count(),
            1500 - table.host().numbers().commands_waiting
        );
        assert_eq!(answers[&1500], Outcome::Answer(Answer::Dropped));
        assert_eq!(
            at(table.host().simulation(), reference(1)),
            Some([63.0, 0.0, 0.0])
        );
    }

    let host = table.peer(broken).host();
    let link = &mut table.seats[broken].link;
    link.send(host, Channel::Ordered, vec![1, 0, 0, 0, 200]);
    table.run(Duration::from_secs(1));
    let left = SessionEvent::Left(PeerId(2), WhyOver::Broken);
    assert!(table.seats[0].said.contains(&left));
    assert_eq!(
        table.seats[broken].said,
        [SessionEvent::Over(WhyOver::Broken)]
    );
    table.seats[broken].gone = true;
    table.play(Duration::from_secs(1), &[reference(3)]);
    let states = table.states();
    assert_eq!(states[0], states[1]);
}

#[test]
fn who_never_stops_sending_is_out() {
    let numbers = crate::Numbers {
        dropped_waiting: 200,
        ..crate::Numbers::default()
    };
    let setup = HostSetup {
        numbers,
        ..HostSetup::default()
    };
    let mut table = Table::new(9, Weather::FINE, game(Vec::new()), setup);
    let (loud, quiet) = (table.add(game(Vec::new())), table.add(game(Vec::new())));
    for _ in 0..300 {
        let command = moved(reference(1), [0.0; 3]);
        table.peer(loud).send(&command).unwrap();
    }
    table.run(Duration::from_secs(1));
    let left = SessionEvent::Left(PeerId(1), WhyOver::Broken);
    assert!(table.seats[0].said.contains(&left));
    assert_eq!(table.seats[quiet].said, []);
}

#[test]
fn a_machine_does_not_keep_batches_without_end() {
    let (mut here, mut there) = loopback();
    let host = Host::new(game(Vec::new()), HostSetup::default());
    let numbers = crate::Numbers {
        batches_kept: 20,
        ..crate::Numbers::default()
    };
    let rules = host.rules().clone();
    let game = game(Vec::new());
    let mut peer = Peer::seated(game, Loopback::LINK, PeerId(1), rules, numbers);
    let mut send = |ticks: std::ops::RangeInclusive<u64>| {
        for tick in ticks.map(Tick) {
            let batch = Message::Batch(nvsim_net::Batch {
                tick,
                delay: 1,
                commands: vec![],
                dropped: vec![],
            });
            let bytes = batch.to_bytes().unwrap();
            here.send(Loopback::LINK, Channel::Ordered, bytes);
        }
    };
    send(1..=20);
    assert_eq!(peer.poll(Duration::ZERO, &mut there), []);
    send(21..=60);
    let said = peer.poll(Duration::ZERO, &mut there);
    assert_eq!(said, [SessionEvent::Over(WhyOver::Behind)]);
}

#[test]
fn what_a_player_who_is_gone_still_wanted_is_not_done() {
    let (mut here, mut there) = loopback();
    let mut host = Host::new(game(Vec::new()), HostSetup::default());
    let peer = host.seat(Loopback::LINK);
    let command = moved(reference(0), [7.0; 3]);
    let command = crate::journal::written(&command, host.simulation().keys()).unwrap();
    let commands = vec![nvsim_net::Numbered { seq: 1, command }];
    let made = Tick(0);
    let wish = Message::Commands(nvsim_net::Commands { made, commands });
    for message in [wish, Message::Leave(WhyOver::Left)] {
        there.send(
            Loopback::LINK,
            Channel::Ordered,
            message.to_bytes().unwrap(),
        );
    }
    for frame in 0..10 {
        host.poll(Duration::from_millis(20) * frame, &mut here);
    }
    assert!(tick(host.simulation()) > Tick(5));
    let stands = at(host.simulation(), reference(0));
    assert_eq!(stands, Some(crate::testing::first_place(0)), "{peer:?}");
}

/// What only a broken program sends: numbers that do not rise, a tick that was never closed, and what is not for a host.
#[test]
fn a_host_believes_no_number() {
    let commands = |made, seq: &[u64]| {
        let bytes =
            crate::journal::written(&moved(reference(0), [0.0; 3]), game(Vec::new()).keys())
                .unwrap();
        let numbered = |seq: &u64| nvsim_net::Numbered {
            seq: *seq,
            command: bytes.clone(),
        };
        let commands = seq.iter().map(numbered).collect();
        Message::Commands(nvsim_net::Commands {
            made: Tick(made),
            commands,
        })
    };
    let nonsense = nvsim_net::Numbered {
        seq: 1,
        command: vec![7; 9],
    };
    let unreadable = Message::Commands(nvsim_net::Commands {
        made: Tick(0),
        commands: vec![nonsense],
    });
    let cases = [
        commands(0, &[1, 1]),
        commands(0, &[3, 2]),
        commands(4000, &[]),
        unreadable,
        Message::Accept,
        Message::Admit(HOST),
    ];
    for message in cases {
        let (mut here, mut there) = loopback();
        let mut host = Host::new(game(Vec::new()), HostSetup::default());
        host.seat(Loopback::LINK);
        there.send(
            Loopback::LINK,
            Channel::Ordered,
            message.to_bytes().unwrap(),
        );
        let said = host.poll(Duration::ZERO, &mut here);
        assert_eq!(
            said[1],
            SessionEvent::Left(PeerId(1), WhyOver::Broken),
            "{message:?}"
        );
    }
}

#[test]
fn the_host_closes_a_batch_as_early_as_the_slowest_link_needs() {
    let delay_with = |millis| {
        let weather = Weather {
            fastest: Duration::from_millis(millis),
            slowest: Duration::from_millis(millis),
            ..Weather::FINE
        };
        let mut table = Table::new(6, weather, game(Vec::new()), HostSetup::default());
        let seat = table.add(game(Vec::new()));
        table.run(Duration::from_secs(4));
        let before = tick(table.host().simulation()).0;
        let seq = table
            .peer(seat)
            .send(&moved(reference(0), [0.0; 3]))
            .unwrap();
        table.run(Duration::from_secs(4));
        let Outcome::Answer(Answer::Applied { tick, .. }) = answers(&table.seats[seat].said)[&seq]
        else {
            panic!("{:?}", table.seats[seat].said);
        };
        tick.0 - before
    };
    // One way for the command, and the delay after it. A frame is longer than a tick at times.
    assert!((2..=5).contains(&delay_with(1)));
    assert!((12..=17).contains(&delay_with(100)));
    // It never waits longer than the rules say.
    assert!((90..=94).contains(&delay_with(1000)));
}

#[test]
fn a_batch_that_is_full_leaves_the_rest_to_the_next_one() {
    let numbers = crate::Numbers {
        commands_waiting: 5000,
        ..crate::Numbers::default()
    };
    let setup = HostSetup {
        numbers,
        ..HostSetup::default()
    };
    let mut table = Table::new(7, Weather::FINE, game(Vec::new()), setup);
    let seat = table.add(game(Vec::new()));
    table.run(Duration::from_secs(1));
    for number in 0..2500_u16 {
        table
            .host()
            .send(&moved(reference(0), [f32::from(number), 0.0, 0.0]))
            .unwrap();
    }
    table.run(Duration::from_secs(2));
    let mut ticks = BTreeMap::new();
    for outcome in answers(&table.seats[0].said).values() {
        let Outcome::Answer(Answer::Applied { tick, .. }) = outcome else {
            panic!("{outcome:?}");
        };
        *ticks.entry(*tick).or_insert(0) += 1;
    }
    assert_eq!(ticks.into_values().collect::<Vec<_>>(), [1024, 1024, 452]);
    let states = table.states();
    assert_eq!(states[0], states[1]);
    assert_eq!(
        at(table.peer(seat).simulation(), reference(0)),
        Some([2499.0, 0.0, 0.0])
    );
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
