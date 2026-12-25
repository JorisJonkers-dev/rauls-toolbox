// SPDX-License-Identifier: GPL-3.0-only

//! The host is gone, and each player can go on.

use std::collections::BTreeMap;
use std::time::Duration;

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_core::Tick;
use nvsim_game::Simulation;
use nvsim_net::{Batch, Message, WhyOver};
use nvsim_testkit::Weather;

use crate::testing::{
    CHARACTER, Figures, Pair, REFERENCES, Table, Wrong, busy_game, game, moved, reference, state,
    tick,
};
use crate::{HostSetup, JoinSetup, Numbers, Outcome, Repaired, SessionEvent};

fn setup(numbers: Numbers) -> HostSetup {
    HostSetup {
        numbers,
        ..HostSetup::default()
    }
}

/// The state of the host after each of its ticks.
type Truth = BTreeMap<Tick, Sha256>;

fn note(table: &mut Table, truth: &mut Truth) {
    let host = table.host().simulation();
    truth.entry(tick(host)).or_insert_with(|| state(host));
}

/// Lets time pass while the players send commands, and notes every state of the host.
fn play(table: &mut Table, truth: &mut Truth, time: Duration) {
    let all: Vec<_> = (0..REFERENCES).map(reference).collect();
    play_with(table, truth, time, &all);
}

fn play_with(table: &mut Table, truth: &mut Truth, time: Duration, references: &[FormId]) {
    // A frame shorter than a tick, so that the host makes one at a time.
    table.seats[0].frame = Duration::from_millis(5);
    let end = table.net.now() + time;
    while table.net.now() < end {
        table.play(Duration::from_millis(1), references);
        note(table, truth);
    }
}

/// The host is cut off after so many messages more. Returns the simulations with which the players can go on, when
/// everybody has noticed.
fn cut_off(mut table: Table, truth: &mut Truth, messages: usize) -> Vec<Simulation> {
    table.net.silence_after(&table.seats[0].link, messages);
    // These are in flight when the host goes, or have nobody any more who would take them.
    let sent: Vec<_> = (1..table.seats.len())
        .map(|seat| {
            let command = moved(reference(1), [9.0; 3]);
            table.peer(seat).send(&command).unwrap()
        })
        .collect();
    play(&mut table, truth, Duration::from_millis(500));
    table.run(Duration::from_secs(11));
    let mut simulations = Vec::new();
    for (seat, seq) in table.seats.into_iter().skip(1).zip(sent) {
        let over = SessionEvent::Over(WhyOver::Silent);
        assert_eq!(seat.said.last(), Some(&over));
        let of_it = |event: &&SessionEvent| matches!(event, SessionEvent::Answered { seq: it, .. } if *it == seq);
        let answers: Vec<_> = seat.said.iter().filter(of_it).collect();
        let outcome = Outcome::Lost;
        assert_eq!(answers, [&SessionEvent::Answered { seq, outcome }]);
        let crate::Session::Peer(peer) = seat.session else {
            panic!("it plays");
        };
        let (confirmed, made) = (peer.confirmed().unwrap(), tick(peer.simulation()));
        assert!(
            confirmed <= made && confirmed.0 + 45 > made.0,
            "{confirmed} of {made}"
        );
        let simulation = peer.into_confirmed().unwrap();
        assert_eq!(tick(&simulation), confirmed);
        assert_eq!(state(&simulation), truth[&confirmed], "after {confirmed}");
        simulations.push(simulation);
    }
    simulations
}

/// The host goes away after each message of a tick after which all machines compare: before it, in the middle of its
/// batches, and in the middle of its hashes. Every player can host what they have, and the others join that.
#[test]
fn whenever_the_host_goes_each_player_can_host_the_game() {
    for messages in 0..=6 {
        let setup = HostSetup {
            characters: Box::new(Figures),
            ..HostSetup::default()
        };
        let mut table = Table::new(51, Weather::STORM, busy_game(), setup);
        for _ in 0..3 {
            table.add(busy_game());
        }
        let mut truth = Truth::new();
        play(&mut table, &mut truth, Duration::from_secs(2));
        while tick(table.host().simulation()).0 % 15 != 14 {
            play(&mut table, &mut truth, Duration::from_millis(1));
        }
        let mut simulations = cut_off(table, &mut truth, messages);

        let hosts = simulations.remove(messages % 3);
        let save = hosts.save().unwrap();
        // The program can have ended since.
        let mut loaded = busy_game();
        loaded.load(save).unwrap();
        let at = tick(&loaded);
        let mut again = Table::new(52, Weather::STORM, loaded, HostSetup::default());
        for simulation in simulations {
            again.add(simulation);
        }
        let all: Vec<_> = (0..REFERENCES).map(reference).collect();
        again.play(Duration::from_secs(1), &all);
        let states = again.states();
        assert!(states[0].0 > Tick(at.0 + 60));
        assert_eq!(states, [states[0]; 3]);
    }
}

/// One player has made a wrong tick and got a shard for it, and the save to which it goes back is older than that.
#[test]
fn a_machine_that_was_repaired_goes_back_to_what_is_right() {
    let mut table = Table::new(53, Weather::STORM, game(Vec::new()), HostSetup::default());
    let wrong = Wrong {
        first: Tick(150),
        every: 0,
        references: vec![reference(23)],
        by: 5.0,
    };
    let bad = table.add(game(vec![Box::new(wrong)]));
    let mut truth = Truth::new();
    // Nobody else moves the reference that is wrong, so only the repair can have put it right.
    let others: Vec<_> = (0..20).map(reference).collect();
    play_with(&mut table, &mut truth, Duration::from_secs(6), &others);
    let shards = |event: &SessionEvent| matches!(event, SessionEvent::Repaired(repair) if repair.what != Repaired::Whole);
    assert!(table.seats[bad].said.iter().any(shards));
    cut_off(table, &mut truth, 0);
}

/// Much differs, so the player waits for a copy of the whole state when the host goes, or has just got it.
#[test]
fn a_copy_of_the_whole_state_does_not_hinder_going_back() {
    for (seconds, repaired) in [(3, false), (12, true)] {
        let numbers = Numbers {
            shards_at_once: 0,
            ..Numbers::default()
        };
        let mut table = Table::new(54, Weather::FINE, game(Vec::new()), setup(numbers));
        let wrong = Wrong {
            first: Tick(100),
            every: 0,
            references: vec![reference(23)],
            by: 5.0,
        };
        let bad = table.add(game(vec![Box::new(wrong)]));
        let slow = Weather {
            bulk_per_second: 400,
            ..Weather::FINE
        };
        table.net.set_weather(slow);
        let mut truth = Truth::new();
        play(&mut table, &mut truth, Duration::from_secs(seconds));
        let whole = |event: &SessionEvent| matches!(event, SessionEvent::Repaired(repair) if repair.what == Repaired::Whole);
        assert_eq!(table.seats[bad].said.iter().any(whole), repaired);
        if repaired {
            cut_off(table, &mut truth, 0);
        } else {
            // It is known to be right only up to the moment in which it went wrong.
            let crate::Session::Peer(peer) = table.seats.remove(bad).session else {
                panic!("it plays");
            };
            let confirmed = peer.confirmed().unwrap();
            assert_eq!(confirmed, Tick(90));
            let simulation = peer.into_confirmed().unwrap();
            assert_eq!(state(&simulation), truth[&confirmed]);
        }
    }
}

#[test]
fn a_newcomer_has_nothing_before_the_copy_and_can_go_on_with_it_after() {
    let mut table = Table::new(55, Weather::FINE, busy_game(), HostSetup::default());
    let mut truth = Truth::new();
    play(&mut table, &mut truth, Duration::from_secs(1));
    let asks = table.knock(busy_game());
    table.seats[asks].agrees = false;
    let slow = Weather {
        bulk_per_second: 1,
        ..Weather::FINE
    };
    let copies = table.knock(busy_game());
    table.net.set_weather(slow);
    play(&mut table, &mut truth, Duration::from_millis(300));
    table.net.set_weather(Weather::FINE);
    // Its first copy is here, and nothing is compared yet.
    let has = table.knock(busy_game());
    while !matches!(&table.seats[has].session, crate::Session::Peer(peer) if peer.confirmed().is_some())
    {
        play(&mut table, &mut truth, Duration::from_millis(1));
    }
    assert!(!table.seats[has].plays());
    assert_eq!(table.peer(copies).confirmed(), None);
    let mut last = [has, copies, asks].map(|seat| {
        let seat = table.seats.remove(seat);
        seat.session.into_simulation()
    });
    let simulation = last[0].take().unwrap();
    assert_eq!(state(&simulation), truth[&tick(&simulation)]);
    assert!(last.iter().all(Option::is_none));
    let host = table.seats.remove(0).session;
    let before = tick(host.simulation());
    assert_eq!(tick(&host.into_simulation().unwrap()), before);
}

#[test]
fn a_machine_keeps_only_what_it_needs_to_go_back() {
    let numbers = Numbers {
        checkpoint_every: 60,
        ..Numbers::default()
    };
    let mut table = Table::new(56, Weather::STORM, busy_game(), setup(numbers));
    let seat = table.add(busy_game());
    let mut truth = Truth::new();
    let mut most = 0;
    for _ in 0..40 {
        play(&mut table, &mut truth, Duration::from_millis(500));
        most = most.max(table.peer(seat).batches());
    }
    // A save after every 60 ticks, up to 15 until all machines compare, and some until the hashes of the host are here.
    // Now and then those are lost, and the next save has to do.
    assert!((75..180).contains(&most), "{most}");
    cut_off(table, &mut truth, 0);
}

/// The batches come and the hashes do not. Nobody knows after a while whether this machine still has the same game.
#[test]
fn a_machine_that_is_not_compared_any_more_ends_the_session_and_can_go_back() {
    let joins = JoinSetup {
        numbers: Numbers {
            batches_kept: 100,
            ..Numbers::default()
        },
        ..JoinSetup::new(CHARACTER)
    };
    let mut pair = Pair::playing(HostSetup::default(), joins);
    let crate::Session::Peer(peer) = &pair.other else {
        panic!("it plays");
    };
    let confirmed = peer.confirmed().unwrap();
    let mut next = tick(pair.host.simulation()).next();
    let mut frames = 0;
    let mut most = 0;
    let said = loop {
        let batch = Message::Batch(Batch {
            tick: Tick(next.0 + 1),
            delay: 1,
            commands: vec![],
            dropped: vec![],
        });
        next = next.next();
        pair.now += Duration::from_nanos(16_666_667);
        let said = pair.tell_other(&batch);
        if !said.is_empty() {
            break said;
        }
        frames += 1;
        if let crate::Session::Peer(peer) = &pair.other {
            most = most.max(peer.batches());
        }
    };
    assert_eq!(said, [SessionEvent::Over(WhyOver::Unconfirmed)]);
    assert_eq!(most, 100, "it goes on while it holds as many as it may");
    assert!((70..=100).contains(&frames), "{frames}");
    let simulation = pair.other.into_simulation().unwrap();
    assert_eq!(tick(&simulation), confirmed);
}
