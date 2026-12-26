// SPDX-License-Identifier: GPL-3.0-only

//! A machine comes into a session that runs, or stays out of it.

use std::collections::BTreeMap;
use std::time::Duration;

use nvsim_core::{CommandEnvelope, CommandSource, Grants, PeerId, Tick};
use nvsim_game::{Setup, Simulation};
use nvsim_net::{
    Arrived, Batch, Channel, Commands, Copied, Hello, Incoming, Loopback, Message, ModPin, Piece,
    Refusal, RepairRequest, Transport as _, Wanted, WhyOver, loopback,
};
use nvsim_testkit::{Plugins, Weather, schema};

use crate::testing::{
    CHARACTER, Figures, Pair, REFERENCES, Table, Wrong, at, busy_game, game, hosts, id, joins,
    made, moved, order, placed_at, played, reference, state, tell, tick,
};
use crate::{Host, HostSetup, JoinSetup, NotSent, Numbers, Session, SessionEvent};

fn setup(numbers: Numbers) -> HostSetup {
    HostSetup { numbers, ..hosts() }
}

fn all_equal(table: &mut Table) {
    let states = table.states();
    assert!(states.iter().all(|state| *state == states[0]), "{states:?}");
}

/// Two who play already, a third who comes in the middle of it, and everything that the machines said.
fn a_party_with_a_late_guest(seed: u64) -> (Table, usize) {
    let setup = HostSetup {
        characters: Box::new(Figures),
        ..hosts()
    };
    let mut table = Table::new(seed, Weather::STORM, busy_game(), setup);
    table.add(busy_game());
    let all: Vec<_> = (0..REFERENCES).map(reference).collect();
    table.play(Duration::from_secs(4), &all);
    // It ran on its own before, so its state is another one and of a later tick than that of the host.
    let mut old = busy_game();
    old.sim_mut().run(5000, |_| ());
    let late = table.knock(old);
    table.play(Duration::from_secs(4), &all);
    (table, late)
}

#[test]
fn a_player_joins_in_the_middle_of_a_game_over_a_bad_link() {
    let (mut table, late) = a_party_with_a_late_guest(21);
    let said = &table.seats[late].said;
    let digest = hosts().played.digest();
    assert!(matches!(&said[0], SessionEvent::Offered(offer) if offer.played == digest));
    assert_eq!(said[1], SessionEvent::Joined(PeerId(2)));
    // It plays like everybody else.
    let answered = |event: &&SessionEvent| matches!(event, SessionEvent::Answered { .. });
    assert!(said.iter().filter(answered).count() > 5);
    assert_eq!(table.peer(late).me(), Some(PeerId(2)));
    let joined = SessionEvent::Joined(PeerId(2));
    let times = table.seats[0]
        .said
        .iter()
        .filter(|event| **event == joined)
        .count();
    assert_eq!(times, 1);
    assert_eq!(
        table.host().copies(),
        [(PeerId(1), 1), (PeerId(2), 1)].into()
    );
    // Its character came with a command, so the machine that was there first has it too.
    all_equal(&mut table);
    for seat in &table.seats {
        assert!(at(seat.session.simulation(), made(1)).is_some());
    }
}

#[test]
fn a_seed_gives_the_same_joining_again() {
    let run = |seed| {
        let (mut table, _) = a_party_with_a_late_guest(seed);
        let states = table.states();
        let said: Vec<_> = table.seats.into_iter().map(|seat| seat.said).collect();
        (states, said)
    };
    assert_eq!(run(22), run(22));
    assert_ne!(run(22), run(23));
}

#[test]
fn two_who_join_at_once_both_play_and_a_third_has_no_place() {
    let numbers = Numbers {
        max_peers: 3,
        ..Numbers::default()
    };
    let mut table = Table::new(24, Weather::STORM, busy_game(), setup(numbers));
    let all: Vec<_> = (0..REFERENCES).map(reference).collect();
    table.play(Duration::from_secs(1), &all);
    // All three read the rules at the same time, and then they agree at the same time.
    let seats = [(); 3].map(|()| table.knock(busy_game()));
    for seat in seats {
        table.seats[seat].agrees = false;
    }
    table.run(Duration::from_secs(1));
    for seat in seats {
        let seat = &mut table.seats[seat];
        assert!(matches!(seat.said[..], [SessionEvent::Offered(_)]));
        seat.session.accept(&mut seat.link);
    }
    table.play(Duration::from_secs(4), &all);
    let plays = seats.map(|seat| table.seats[seat].plays());
    assert_eq!(plays.iter().filter(|plays| **plays).count(), 2);
    let out = seats[plays.iter().position(|plays| !plays).unwrap()];
    let full = || SessionEvent::Refused(vec![Refusal::Full]);
    assert_eq!(table.seats[out].said[1..], [full()]);
    table.seats[out].gone = true;
    // The next one is told at once.
    let next = table.knock(busy_game());
    table.run(Duration::from_secs(1));
    assert_eq!(table.seats[next].said, [full()]);
    table.seats[next].gone = true;
    all_equal(&mut table);
}

/// The host has so much that a copy is many pieces.
fn a_large_game(mut numbers: Numbers) -> Table {
    numbers.commands_waiting = 5000;
    numbers.copy_ahead = 1;
    let mut table = Table::new(25, Weather::FINE, game(Vec::new()), setup(numbers));
    for number in 0..3000_u16 {
        let place = placed_at(id(0, 1), [f32::from(number), 0.0, 0.0]);
        table.host().send(&place).unwrap();
    }
    table.run(Duration::from_secs(1));
    table
}

const SLOW: Weather = Weather {
    bulk_per_second: 20_000,
    ..Weather::FINE
};

#[test]
fn a_copy_that_is_too_old_gives_way_to_a_newer_one() {
    let numbers = Numbers {
        copy_too_old: 60,
        ..Numbers::default()
    };
    let mut table = a_large_game(numbers);
    table.net.set_weather(SLOW);
    let late = table.knock(game(Vec::new()));
    table.play(Duration::from_millis(1500), &[reference(0)]);
    assert!(!table.seats[late].plays());
    table.net.set_weather(Weather::FINE);
    table.play(Duration::from_secs(3), &[reference(0)]);
    assert!(table.seats[late].plays());
    assert_eq!(table.host().copies(), [(PeerId(1), 2)].into());
    all_equal(&mut table);
}

#[test]
fn a_link_that_is_too_slow_for_every_copy_ends_the_joining() {
    let numbers = Numbers {
        copy_too_old: 60,
        copies_at_most: 2,
        ..Numbers::default()
    };
    let mut table = a_large_game(numbers);
    table.net.set_weather(SLOW);
    let late = table.knock(game(Vec::new()));
    table.run(Duration::from_secs(6));
    let over = SessionEvent::Over(WhyOver::TooSlow);
    assert_eq!(table.seats[late].said[1..], [over]);
    // The host tells its player only of those who played.
    let answers = |event: &&SessionEvent| !matches!(event, SessionEvent::Answered { .. });
    assert_eq!(table.seats[0].said.iter().find(answers), None);
}

/// A copy can take longer than a machine that plays may be behind or silent.
#[test]
fn a_newcomer_has_a_time_of_its_own() {
    for (arriving_at_most, plays) in [(60, true), (13, false)] {
        let numbers = Numbers {
            arriving_at_most: Duration::from_secs(arriving_at_most),
            ..Numbers::default()
        };
        let mut table = a_large_game(numbers);
        let slow = Weather {
            bulk_per_second: 8000,
            ..Weather::FINE
        };
        table.net.set_weather(slow);
        let late = table.knock(game(Vec::new()));
        table.run(Duration::from_millis(12_500));
        assert!(matches!(
            table.seats[late].said[..],
            [SessionEvent::Offered(_)]
        ));
        table.net.set_weather(Weather::FINE);
        table.run(Duration::from_secs(20));
        let said = &table.seats[late].said[1..];
        if plays {
            assert_eq!(said, [SessionEvent::Joined(PeerId(1))]);
            assert_eq!(table.host().copies(), [(PeerId(1), 1)].into());
        } else {
            assert_eq!(said, [SessionEvent::Over(WhyOver::TooSlow)]);
        }
    }
}

/// A message is at most as late as a silent machine may be, so no older state is compared with.
#[test]
fn a_host_forgets_the_digests_that_no_newcomer_can_answer_any_more() {
    let mut table = a_large_game(Numbers {
        arriving_at_most: Duration::from_secs(60),
        ..Numbers::default()
    });
    table.net.set_weather(Weather {
        bulk_per_second: 8000,
        ..Weather::FINE
    });
    table.knock(game(Vec::new()));
    table.run(Duration::from_millis(12_500));
    let held = table.host().digest_span().expect("a newcomer is arriving");
    // `drop_after` is 10 s of 60 ticks, and every 15th tick is compared.
    assert_eq!(held, 600);
}

#[test]
fn a_machine_that_makes_other_ticks_gets_new_copies_and_then_no_more() {
    let mut table = Table::new(26, Weather::FINE, game(Vec::new()), hosts());
    let wrong = |every| Wrong {
        first: Tick(1),
        every,
        references: vec![reference(3)],
        by: 5.0,
    };
    // Once in half a second is wrong now and then, and a copy between two of them is right.
    let at_times = table.knock(game(vec![Box::new(wrong(33))]));
    let always = table.knock(game(vec![Box::new(wrong(1))]));
    table.run(Duration::from_secs(12));
    assert!(table.seats[at_times].plays());
    let over = SessionEvent::Over(WhyOver::TooSlow);
    assert_eq!(table.seats[always].said[1..], [over]);
}

/// The versions differ, so neither machine can read the other. Each of them says it to its player all the same.
#[test]
fn who_has_another_version_is_told_so() {
    let mut pair = Pair::new(hosts(), joins());
    let mut old = 2_u32.to_le_bytes().to_vec();
    old.extend([9, 9, 9]);
    pair.there.send(Loopback::LINK, Channel::Ordered, old);
    assert_eq!(pair.host.poll(pair.now, &mut pair.here), []);
    let heard = pair.there.poll();
    let refuse = Message::Refuse(vec![Refusal::Version(4)])
        .to_bytes()
        .unwrap();
    assert!(
        matches!(&heard[..], [Incoming::Message { bytes, .. }, Incoming::Gone(_)] if *bytes == refuse)
    );

    let (mut here, mut there) = loopback();
    let mut newcomer = Session::join(game(vec![]), Loopback::LINK, joins());
    let mut new = 7_u32.to_le_bytes().to_vec();
    new.push(4);
    here.send(Loopback::LINK, Channel::Ordered, new);
    let said = newcomer.poll(Duration::ZERO, &mut there);
    let refused = SessionEvent::Refused(vec![Refusal::Version(7)]);
    assert_eq!(said, [refused]);
    let sent = here.poll();
    assert!(matches!(
        sent[..],
        [Incoming::Message { .. }, Incoming::Gone(_)]
    ));
}

#[test]
fn a_newcomer_with_other_mods_is_told_which() {
    let pin = |name: &str, program| ModPin {
        id: name.parse().unwrap(),
        program: [program; 32].into(),
    };
    let host = HostSetup {
        gameplay_mods: vec![pin("doors", 1)],
        display_mods_allowed: false,
        ..hosts()
    };
    let joins = JoinSetup {
        gameplay_mods: vec![pin("doors", 2)],
        display_mods: vec!["clock".parse().unwrap()],
        ..joins()
    };
    let mut pair = Pair::new(host, joins);
    pair.frame();
    // The host hears the hello in the second frame.
    let (_, said) = pair.frame();
    let reasons = vec![
        Refusal::ModDiffers("doors".parse().unwrap()),
        Refusal::DisplayMod("clock".parse().unwrap()),
    ];
    assert_eq!(said, [SessionEvent::Refused(reasons)]);
    // It is over: the player cannot agree any more, and nothing is sent.
    pair.other.accept(&mut pair.there);
    assert_eq!(pair.frame(), (vec![], vec![]));
    assert_eq!(pair.here.poll(), []);
}

/// Two machines with the same plugins by name, over a bad link. The files are what the test says.
#[test]
fn who_has_another_version_of_a_plugin_is_refused_with_its_name() {
    let mut table = Table::new(31, Weather::STORM, busy_game(), hosts());
    for (file, told) in [
        (&b"base.esm"[..], None),
        (
            b"a newer one",
            Some("the host has another version of the plugin Base.esm"),
        ),
    ] {
        let (_, back, link) = table.connect();
        let mut setup = joins();
        setup.played.plugins[0].file = nvbase_digest::Sha256::of(file);
        let seat = table.sit(Session::join(busy_game(), back, setup), link);
        table.run(Duration::from_secs(5));
        let seat = &mut table.seats[seat];
        seat.gone = true;
        assert_eq!(seat.plays(), told.is_none(), "{:?}", seat.said);
        let reasons = seat.said.iter().find_map(|event| match event {
            SessionEvent::Refused(reasons) => Some(reasons.as_slice()),
            _ => None,
        });
        let said: Vec<_> = reasons.unwrap_or_default().iter().collect();
        let said: Vec<_> = said.iter().map(ToString::to_string).collect();
        assert_eq!(said, told.into_iter().collect::<Vec<_>>());
    }
}

/// More plugins than a message holds. The digest decides, so who has the same comes in, and who has not stays out
/// without the names.
#[test]
fn a_list_that_is_too_long_for_a_message_keeps_nobody_out() {
    let names: Vec<_> = (0..3000)
        .map(|number| format!("{number:0>60}.esp"))
        .collect();
    let files: Vec<_> = names
        .iter()
        .map(|name| (name.as_str(), &[][..], &[][..]))
        .collect();
    let plugins = Plugins::new(&files);
    let start = || {
        let setup = Setup {
            order: plugins.order().clone(),
            records: plugins.records(),
            schema: schema(),
            plan_digest: [7; 32].into(),
            mods: Vec::new(),
            grants: Grants::new(),
            systems: Vec::new(),
        };
        let started = Simulation::start(setup, |plugin| plugins.open(plugin));
        started.unwrap().0
    };
    let same = played(plugins.order());
    let mut other = same.clone();
    other.plugins[2999].file = [9; 32].into();
    for (theirs, comes_in) in [(same.clone(), true), (other, false)] {
        let (mut here, mut there) = loopback();
        let mut host = Host::new(start(), HostSetup::new(same.clone()));
        let setup = JoinSetup::new(CHARACTER, theirs);
        let mut newcomer = Session::join(start(), Loopback::LINK, setup);
        let mut said = Vec::new();
        for frame in 0..3 {
            let now = Duration::from_millis(20) * frame;
            said.extend(newcomer.poll(now, &mut there));
            host.poll(now, &mut here);
        }
        if comes_in {
            assert!(matches!(said[..], [SessionEvent::Offered(_)]), "{said:?}");
        } else {
            assert_eq!(said, [SessionEvent::Refused(vec![Refusal::Plugins])]);
        }
    }
}

#[test]
#[should_panic(expected = "the session has other plugins than the simulation")]
fn a_host_that_says_something_else_than_it_plays_does_not_start() {
    let other = played(&order(&["Base.esm", "Lamps.esp"]));
    let _ = Host::new(game(vec![]), HostSetup::new(other));
}

#[test]
#[should_panic(expected = "the session has other plugins than the simulation")]
fn a_newcomer_that_says_something_else_than_it_plays_does_not_ask() {
    let other = played(&order(&["Other.esm"]));
    let setup = JoinSetup::new(CHARACTER, other);
    let _ = Session::join(game(vec![]), Loopback::LINK, setup);
}

fn hello() -> Message {
    Message::Hello(Hello {
        played: hosts().played.digest(),
        game: hosts().played,
        gameplay_mods: vec![],
        display_mods: vec![],
    })
}

/// A host and a stranger, whose messages the test makes up. The host has answered these.
fn a_stranger(messages: &[Message]) -> Pair {
    let mut pair = Pair::new(hosts(), joins());
    for message in messages {
        let said = pair.tell_host(message);
        assert_eq!(said, [], "nobody plays yet");
    }
    pair
}

/// What the stranger heard from the host.
fn heard(pair: &mut Pair) -> Vec<Message> {
    let read = |incoming| match incoming {
        Incoming::Message { bytes, .. } => Some(Message::read(&bytes).unwrap()),
        Incoming::Gone(_) => None,
    };
    pair.there.poll().into_iter().filter_map(read).collect()
}

#[test]
fn nonsense_at_the_door_costs_only_its_sender() {
    let arrived = |tick| {
        Message::Arrived(Arrived {
            tick: Tick(tick),
            state: [1; 32].into(),
        })
    };
    let (made, commands) = (Tick(0), vec![]);
    let commands = Message::Commands(Commands { made, commands });
    let (after, wanted) = (Tick(100), Wanted::Whole);
    let repair = Message::Repair(RepairRequest { after, wanted });
    let cases = [
        vec![Message::Accept(CHARACTER.0)],
        vec![commands.clone()],
        vec![arrived(15)],
        vec![hello(), hello()],
        vec![hello(), commands.clone()],
        // From here on it gets the state.
        vec![hello(), Message::Accept(CHARACTER.0), hello()],
        vec![
            hello(),
            Message::Accept(CHARACTER.0),
            Message::Accept(CHARACTER.0),
        ],
        vec![hello(), Message::Accept(CHARACTER.0), commands],
        vec![hello(), Message::Accept(CHARACTER.0), repair],
        vec![hello(), Message::Accept(CHARACTER.0), arrived(0)],
        vec![hello(), Message::Accept(CHARACTER.0), arrived(16)],
        vec![hello(), Message::Accept(CHARACTER.0), arrived(3000)],
    ];
    for messages in cases {
        let mut pair = a_stranger(&messages);
        let last = heard(&mut pair).pop();
        let broken = Message::Leave(WhyOver::Broken);
        assert_eq!(last, Some(broken), "{messages:?}");
        assert!(pair.host.copies().is_empty());
        // What it sent on the same link after that is not looked at.
        assert_eq!(pair.tell_host(&hello()), []);
        assert_eq!(heard(&mut pair), []);
    }
    // Everything in one call of the host.
    let mut pair = a_stranger(&[]);
    for message in [
        Message::Accept(CHARACTER.0),
        hello(),
        Message::Accept(CHARACTER.0),
    ] {
        tell(&mut pair.there, &message);
    }
    assert_eq!(pair.frame().0, []);
    assert!(pair.host.copies().is_empty());
}

#[test]
fn who_says_a_wrong_digest_again_and_again_is_out() {
    let mut pair = a_stranger(&[hello(), Message::Accept(CHARACTER.0)]);
    let mut copies = 0;
    let end = loop {
        pair.now += Duration::from_millis(20);
        assert_eq!(pair.host.poll(pair.now, &mut pair.here), []);
        let messages = heard(&mut pair);
        if let Some(Message::Leave(why)) = messages.last() {
            break *why;
        }
        for message in messages {
            // A copy is one piece in this game. The next tick that is compared is one that the host has made then.
            if let Message::Piece(piece) = message {
                copies += 1;
                assert_eq!((piece.copy, piece.of), (copies, Copied::Whole));
                for _ in 0..20 {
                    pair.now += Duration::from_millis(20);
                    pair.host.poll(pair.now, &mut pair.here);
                }
                let tick = Tick((piece.tick.0 / 15 + 1) * 15);
                let state = [3; 32].into();
                tell(&mut pair.there, &Message::Arrived(Arrived { tick, state }));
            }
        }
    };
    assert_eq!((end, copies), (WhyOver::TooSlow, 4));
}

#[test]
fn who_reads_the_rules_has_time_but_not_without_end() {
    let numbers = Numbers {
        links_without_a_player: 2,
        ..Numbers::default()
    };
    let mut table = Table::new(27, Weather::FINE, game(Vec::new()), setup(numbers));
    let seats = [(); 3].map(|()| {
        let seat = table.knock(game(Vec::new()));
        table.seats[seat].agrees = false;
        table.run(Duration::from_millis(100));
        seat
    });
    let full = SessionEvent::Refused(vec![Refusal::Full]);
    assert_eq!(table.seats[seats[2]].said, [full]);
    // Longer than a machine that plays may be silent.
    table.run(Duration::from_secs(60));
    let seat = &mut table.seats[seats[0]];
    let session = &mut seat.session;
    let command = moved(reference(0), [0.0; 3]);
    assert_eq!(session.send(&command), Err(NotSent::NotPlaying));
    session.accept(&mut seat.link);
    assert_eq!(session.send(&command), Err(NotSent::NotPlaying));
    table.run(Duration::from_secs(130));
    assert!(table.seats[seats[0]].plays());
    let over = SessionEvent::Over(WhyOver::Silent);
    assert_eq!(table.seats[seats[1]].said[1..], [over]);
}

#[test]
fn a_host_that_says_nothing_or_nonsense_to_a_newcomer_ends_the_joining() {
    let rules = Host::new(game(vec![]), hosts()).rules().clone();
    let offer = || Message::Offer(rules.clone());
    let mut other_game = rules.clone();
    other_game.played = [9; 32].into();
    let batch = |tick| {
        Message::Batch(Batch {
            tick: Tick(tick),
            delay: 1,
            commands: vec![],
            dropped: vec![],
        })
    };
    let mut host = game(vec![]);
    host.sim_mut().run(15, |_| ());
    let copy = |copy, tick, bytes: Vec<u8>| {
        Message::Piece(Piece {
            copy,
            of: Copied::Whole,
            tick: Tick(tick),
            index: 0,
            count: 1,
            bytes,
        })
    };
    let mut other = host.save().unwrap();
    other.header.plugins = order(&["Other.esm"]).iter().cloned().collect();
    let other = other.to_bytes().unwrap();
    let save = host.save().unwrap().to_bytes().unwrap();
    let admit = || Message::Admit(PeerId(1));
    let state = [0; 32].into();
    let arrived = Message::Arrived(Arrived {
        tick: Tick(15),
        state,
    });
    let cases = [
        vec![Message::Offer(other_game)],
        vec![admit()],
        vec![offer(), offer()],
        // From here on the player agreed.
        vec![offer(), admit(), admit()],
        vec![offer(), admit(), Message::Refuse(vec![])],
        vec![offer(), admit(), arrived.clone()],
        vec![offer(), admit(), copy(1, 15, vec![1, 2, 3])],
        vec![offer(), admit(), copy(1, 15, other)],
        vec![offer(), admit(), copy(1, 16, save.clone())],
        vec![offer(), admit(), batch(17), copy(1, 15, save.clone())],
        vec![offer(), admit(), batch(16), batch(18)],
        vec![offer(), admit(), copy(1, 15, save.clone()), arrived],
        vec![
            offer(),
            admit(),
            copy(1, 15, save.clone()),
            copy(2, 15, save),
        ],
    ];
    for messages in cases {
        let mut pair = Pair::new(hosts(), joins());
        let mut said = Vec::new();
        for message in &messages {
            pair.now += Duration::from_millis(100);
            said = pair.tell_other(message);
            pair.other.accept(&mut pair.there);
        }
        let broken = [SessionEvent::Over(WhyOver::Broken)];
        assert_eq!(said, broken, "{messages:?}");
    }

    // Nobody is at the other end.
    let (_here, mut there) = loopback();
    let mut newcomer = Session::join(game(vec![]), Loopback::LINK, joins());
    let mut poll = |seconds| newcomer.poll(Duration::from_secs(seconds), &mut there);
    let silent = (0..=11).flat_map(&mut poll).collect::<Vec<_>>();
    assert_eq!(silent, [SessionEvent::Over(WhyOver::Silent)]);
}

/// A link can hold up what is in order and let everything else through, so the copy is there before the newcomer has
/// its number.
#[test]
fn a_copy_that_overtakes_the_admission_is_kept() {
    let mut host = Host::new(game(vec![]), hosts());
    let mut newcomer = Session::join(game(vec![]), Loopback::LINK, joins());
    let ((mut here, mut near), (mut far, mut there)) = (loopback(), loopback());
    let (mut said, mut held, mut states) = (Vec::new(), Vec::new(), BTreeMap::new());
    for frame in 0..400_u32 {
        let now = Duration::from_millis(10) * frame;
        host.poll(now, &mut here);
        states.insert(tick(host.simulation()), state(host.simulation()));
        for incoming in near.poll() {
            let Incoming::Message { channel, bytes, .. } = incoming else {
                panic!("the host closed the link");
            };
            // The offer passes. Everything in order after it waits for two seconds.
            if channel == Channel::Ordered && !said.is_empty() && frame < 200 {
                held.push(bytes);
            } else {
                for bytes in held.drain(..) {
                    far.send(Loopback::LINK, Channel::Ordered, bytes);
                }
                far.send(Loopback::LINK, channel, bytes);
            }
        }
        let events = newcomer.poll(now, &mut there);
        if matches!(events[..], [SessionEvent::Offered(_)]) {
            newcomer.accept(&mut there);
        }
        said.extend(events);
        for incoming in far.poll() {
            let Incoming::Message { channel, bytes, .. } = incoming else {
                panic!("{said:?}");
            };
            near.send(Loopback::LINK, channel, bytes);
        }
    }
    assert_eq!(said[1..], [SessionEvent::Joined(PeerId(1))]);
    assert_eq!(host.copies(), [(PeerId(1), 1)].into());
    let newcomer = newcomer.simulation();
    assert!(tick(newcomer).0 + 5 > tick(host.simulation()).0);
    // It can be a tick ahead of the host, because the batches are there before their time.
    for frame in 400..420 {
        host.poll(Duration::from_millis(10) * frame, &mut here);
        states.insert(tick(host.simulation()), state(host.simulation()));
    }
    assert_eq!(states[&tick(newcomer)], state(newcomer));
}

#[test]
fn a_session_whose_numbers_are_used_up_is_full() {
    let mut simulation = game(vec![]);
    let last = CommandEnvelope {
        source: CommandSource::Peer(PeerId(u16::MAX)),
        seq: 1,
        tick: Tick(1),
        command: moved(reference(0), [1.0; 3]),
    };
    simulation.sim_mut().queue(last).unwrap();
    let mut table = Table::new(28, Weather::FINE, simulation, hosts());
    let late = table.knock(game(vec![]));
    table.run(Duration::from_secs(1));
    let full = SessionEvent::Refused(vec![Refusal::Full]);
    assert_eq!(table.seats[late].said, [full]);
}

/// A machine that sleeps finds minutes gone at its next call. That is no time in which another one was silent or
/// behind, and it does not make the ticks of all that time.
#[test]
fn who_slept_goes_on_where_it_was() {
    let mut table = Table::new(29, Weather::FINE, busy_game(), hosts());
    let player = table.add(busy_game());
    let reads = table.knock(busy_game());
    table.seats[reads].agrees = false;
    let sleep = |table: &mut Table, seats: &[usize], seconds| {
        for seat in seats {
            table.seats[*seat].gone = true;
        }
        table.run(Duration::from_secs(seconds));
        for seat in seats {
            table.seats[*seat].gone = false;
        }
    };
    table.run(Duration::from_secs(1));
    // The host alone, for less than the others wait for it.
    let before = tick(table.host().simulation());
    sleep(&mut table, &[0], 9);
    assert_eq!(tick(table.host().simulation()), before);
    let now = table.net.now();
    let most = table.host().simulation().sim().clock().most_at_once().get();
    table.seats[0].poll(now);
    let after = tick(table.host().simulation());
    assert_eq!(after.0 - before.0, u64::from(most));
    table.run(Duration::from_secs(1));
    // All of them, for much longer than that.
    sleep(&mut table, &[0, player, reads], 600);
    table.run(Duration::from_secs(1));
    for seat in &table.seats {
        let over =
            |event: &&SessionEvent| matches!(event, SessionEvent::Over(_) | SessionEvent::Left(..));
        assert_eq!(seat.said.iter().find(over), None);
    }
    let seat = &mut table.seats[reads];
    seat.session.accept(&mut seat.link);
    table.run(Duration::from_secs(1));
    assert!(table.seats[reads].plays());
    all_equal(&mut table);
}
