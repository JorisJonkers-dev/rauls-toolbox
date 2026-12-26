// SPDX-License-Identifier: GPL-3.0-only

//! Players who have a body and steer it, over a bad link.

use std::time::Duration;

use nvsim_actors::commands::{leave, steer};
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::stores::wishes::WISHES;
use nvsim_actors::{ActorCommand, CharacterId, Look, Walk};
use nvsim_core::{Answer, CommandSource, Grants, PeerId, Refusal};
use nvsim_game::{Command, Setup, Simulation};
use nvsim_net::{Refusal as Refused, WhyOver};
use nvsim_testkit::{Plugins, Weather, cell, object, schema};
use nvsim_world::Space;

use crate::testing::{Table, hosts, id, made};
use crate::{Bodies, HOST, HostSetup, Outcome, Session, SessionEvent};

/// The room in which everybody comes into the world.
const ROOM: u32 = 0x80;

fn bodies() -> Bodies {
    Bodies {
        base: id(0, 1),
        space: Space::Inside(id(0, ROOM)),
        at: [1.0, 2.0, 3.0],
        around: 0,
    }
}

fn leaves(player: PeerId) -> Command {
    ActorCommand::from(leave::Command { player }).into()
}

/// A game in which a player steers, and only the host says who plays.
pub fn game() -> Simulation {
    let records = [object(1), cell(ROOM, None)];
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new()
            .with(CommandSource::Input, nvsim_actors::WRITE)
            .with_everything(CommandSource::Peer(HOST)),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    started.unwrap().0
}

/// The host and two players, each with a character of their own.
pub fn table() -> (Table, usize, usize) {
    let mut setup = HostSetup {
        characters: Box::new(bodies()),
        ..hosts()
    };
    // There is room for some more.
    setup.numbers.max_peers = 6;
    let mut table = Table::new(12, Weather::STORM, game(), setup);
    let joins = bodies().joins(HOST, CharacterId(70));
    table.host().send(&joins).unwrap();
    let first = table.add_as(game(), CharacterId(71));
    let second = table.add_as(game(), CharacterId(72));
    (table, first, second)
}

/// Everybody turns about for this long. Gives how each has turned last.
fn steer(table: &mut Table, time: Duration, seats: &[usize]) -> Vec<u16> {
    let mut last = vec![0; seats.len()];
    let end = table.net.now() + time;
    while table.net.now() < end {
        for (seat, last) in seats.iter().zip(&mut last) {
            *last = u16::try_from(table.rng.below(1 << 16)).unwrap();
            let ahead = Walk {
                direction: 0,
                share: 255,
            };
            let command = steer::Command {
                walk: ahead,
                around: *last,
                up: 0,
                jump: false,
            };
            let command = ActorCommand::from(command).into();
            table.seats[*seat].session.send(&command).unwrap();
        }
        table.run(Duration::from_millis(100));
    }
    last
}

/// Why this machine was refused what it sent with this number.
fn refused(table: &Table, seat: usize, seq: u64) -> Option<Refusal> {
    table.seats[seat].said.iter().find_map(|event| match event {
        SessionEvent::Answered {
            seq: of,
            outcome: Outcome::Answer(Answer::Refused(refusal)),
        } if *of == seq => Some(refusal.clone()),
        _ => None,
    })
}

#[test]
fn every_player_steers_their_own_body_and_comes_back_to_it() {
    let (mut table, first, second) = table();
    steer(&mut table, Duration::from_secs(4), &[0, first, second]);

    // A player cannot send somebody out of the world.
    let seq = table.peer(first).send(&leaves(PeerId(2))).unwrap();
    table.run(Duration::from_secs(1));
    let told = refused(&table, first, seq);
    assert!(matches!(told, Some(Refusal::NotAllowed { .. })), "{told:?}");

    let seat = &mut table.seats[second];
    let said = seat.session.leave(&mut seat.link);
    assert_eq!(said, [SessionEvent::Over(WhyOver::Left)]);
    seat.gone = true;
    let again = table.add_as(game(), CharacterId(72));
    let turned = steer(&mut table, Duration::from_secs(4), &[0, first, again]);

    let states = table.states();
    assert_eq!(states, [states[0]; 3]);
    for seat in [0, first, again] {
        let world = table.seats[seat].session.simulation().sim().world();
        let (players, wishes) = (world.stores().get(PLAYERS), world.stores().get(WISHES));
        assert_eq!((players.len(), wishes.len()), (3, 3));
        // The third player has another number than the second, and the body that this character had.
        for (number, player, around) in [(0, 0, turned[0]), (1, 1, turned[1]), (2, 3, turned[2])] {
            let body = made(number);
            assert_eq!(body_of(players, PeerId(player)), Some(body));
            let wish = wishes.get(body).unwrap().in_tick(world.tick());
            assert_eq!(wish.look, Look::level(around));
        }
    }
}

#[test]
fn a_character_that_somebody_plays_is_refused_and_one_whose_player_has_left_is_not() {
    let (mut table, first, second) = table();
    let taken = [SessionEvent::Refused(vec![Refused::Taken])];
    for character in [70, 71] {
        let third = table.knock_as(game(), CharacterId(character));
        table.run(Duration::from_secs(5));
        let said = &table.seats[third].said;
        assert!(said.ends_with(&taken), "{said:?}");
        table.seats[third].gone = true;
    }
    // Of two who come at once with the same one, the first gets it.
    let both = [73, 73].map(|character| table.knock_as(game(), CharacterId(character)));
    table.run(Duration::from_secs(5));
    let plays = both.map(|seat| table.seats[seat].plays());
    let refused = both.map(|seat| table.seats[seat].said.ends_with(&taken));
    assert!(plays[0] != plays[1], "{plays:?}");
    assert_eq!(refused, plays.map(|plays| !plays));
    let [one, other] = both;
    let (in_it, out) = if plays[0] { (one, other) } else { (other, one) };
    table.seats[out].gone = true;
    // Everybody kept what they had.
    let turned = steer(
        &mut table,
        Duration::from_secs(2),
        &[0, first, second, in_it],
    );
    let states = table.states();
    assert!(states.iter().all(|state| *state == states[0]));
    for (number, around) in (0..).zip(turned) {
        let world = table.host().simulation().sim().world();
        let wish = world.stores().get(WISHES).get(made(number)).unwrap();
        assert_eq!(wish.in_tick(world.tick()).look, Look::level(around));
    }

    // The host cannot know whose character it is, so it believes what a machine says when nobody plays it.
    let seat = &mut table.seats[first];
    seat.session.leave(&mut seat.link);
    seat.gone = true;
    let again = table.add_as(game(), CharacterId(71));
    table.run(Duration::from_secs(1));
    let Session::Peer(peer) = &table.seats[again].session else {
        panic!("a player");
    };
    let number = peer.me().unwrap();
    for seat in [0, second, in_it, again] {
        let world = table.seats[seat].session.simulation().sim().world();
        let players = world.stores().get(PLAYERS);
        assert_eq!(body_of(players, number), Some(made(1)));
        assert_eq!(players.len(), 4);
    }
}
