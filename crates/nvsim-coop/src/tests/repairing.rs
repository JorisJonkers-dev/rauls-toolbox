// SPDX-License-Identifier: GPL-3.0-only

//! A machine whose state differs is put right.

use std::collections::BTreeMap;
use std::time::Duration;

use nvdata_resolve::FormId;
use nvsim_core::{Place, ShardId, Tick};
use nvsim_net::{
    Channel, Copied, Hashes, Loopback, Message, Piece, RepairRequest, ShardName, Transport as _,
    Wanted, WhyOver, loopback,
};
use nvsim_testkit::{Weather, systems};
use nvsim_world::stores::positions::POSITIONS;

use crate::testing::{
    REFERENCES, Table, Wrong, at, busy_game, first_place, game, moved, reference, state,
};
use crate::{Host, HostSetup, Numbers, Outcome, Peer, Repair, Repaired, SessionEvent};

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
    let mut table = Table::new(11, Weather::STORM, game(Vec::new()), HostSetup::default());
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
    let mut table = Table::new(12, Weather::FINE, game(Vec::new()), HostSetup::default());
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
    let setup = HostSetup {
        numbers,
        ..HostSetup::default()
    };
    // The copy takes some seconds.
    let slow = Weather {
        bulk_per_second: 700,
        ..Weather::STORM
    };
    let mut table = Table::new(13, slow, game(Vec::new()), setup);
    let every: Vec<_> = (0..REFERENCES).map(reference).collect();
    let wrong = Wrong {
        first: Tick(100),
        every: 0,
        references: every.clone(),
        by: 3.0,
    };
    let bad = table.add(game(vec![Box::new(wrong)]));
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
    let setup = HostSetup {
        numbers,
        ..HostSetup::default()
    };
    let slow = Weather {
        bulk_per_second: 50,
        ..Weather::FINE
    };
    let mut table = Table::new(16, slow, game(Vec::new()), setup);
    let wrong = Wrong {
        first: Tick(50),
        every: 0,
        references: vec![reference(0)],
        by: 5.0,
    };
    let bad = table.add(game(vec![Box::new(wrong)]));
    table.run(Duration::from_secs(10));
    let over = SessionEvent::Over(WhyOver::TooSlow);
    assert_eq!(table.seats[bad].said, [over]);
}

/// One number in one tick is wrong, and every later tick carries it on to all the others.
#[test]
fn a_difference_that_spreads_is_repaired_while_the_game_goes_on() {
    let mut table = Table::new(14, Weather::STORM, busy_game(), HostSetup::default());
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
    let mut table = Table::new(15, Weather::FINE, game(Vec::new()), HostSetup::default());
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
    let good = || ask(20, Wanted::Whole);
    let cases = [
        vec![ask(20, shards("nobody"))],
        vec![ask(20, shards("core.forms"))],
        vec![ask(3, Wanted::Whole)],
        vec![good(), good()],
        vec![ask(u64::MAX, Wanted::Whole), ask(u64::MAX, Wanted::Whole)],
    ];
    for messages in cases {
        let (mut here, mut there) = loopback();
        let mut host = Host::new(game(Vec::new()), HostSetup::default());
        host.seat(Loopback::LINK);
        for message in &messages {
            there.send(
                Loopback::LINK,
                Channel::Ordered,
                message.to_bytes().unwrap(),
            );
        }
        let said = host.poll(Duration::ZERO, &mut here);
        let left = SessionEvent::Left(nvsim_core::PeerId(1), WhyOver::Broken);
        assert_eq!(said.last(), Some(&left), "{messages:?}");
    }
}

#[test]
fn a_host_that_sends_what_nobody_asked_for_ends_the_session_and_leaves_the_state() {
    let piece = Piece {
        copy: 1,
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
        let (mut here, mut there) = loopback();
        let host = Host::new(game(Vec::new()), HostSetup::default());
        let (rules, numbers) = (host.rules().clone(), host.numbers().clone());
        let me = nvsim_core::PeerId(1);
        let mut peer = Peer::seated(game(Vec::new()), Loopback::LINK, me, rules, numbers);
        let before = state(peer.simulation());
        here.send(
            Loopback::LINK,
            Channel::Ordered,
            message.to_bytes().unwrap(),
        );
        let said = peer.poll(Duration::ZERO, &mut there);
        assert_eq!(said, [SessionEvent::Over(WhyOver::Broken)]);
        assert_eq!(state(peer.simulation()), before);
        assert!(
            peer.send(&moved(
                FormId::run_time(nvdata_resolve::LocalId::new(1).unwrap()),
                [0.0; 3]
            ))
            .is_err()
        );
    }
}
