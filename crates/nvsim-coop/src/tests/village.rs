// SPDX-License-Identifier: GPL-3.0-only

//! The village of `nvsim-testkit` is played by several machines over a bad link, from the start to the reward.

use std::time::Duration;

use nvsim_actors::CharacterId;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_core::{CommandSource, Grants, PeerId};
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_game::{Setup, Simulation};
use nvsim_items::commands::add;
use nvsim_items::stores::held::HELD;
use nvsim_items::{ItemCommand, Thing};
use nvsim_quests::stores::progress::QUESTS;
use nvsim_testkit::village::{
    COIN, DONE, ERRAND, REWARD, RING, VISITOR, Visitor, functions, gate, space, village,
};
use nvsim_testkit::{Weather, schema};

use crate::testing::{Table, id, played, tick};
use crate::{Bodies, HOST, HostSetup, SessionEvent};

pub fn game() -> Simulation {
    let plugins = village();
    let players = nvsim_game::plays(Grants::new(), &CommandSource::Input);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: players.with_everything(CommandSource::Peer(HOST)),
        systems: Vec::new(),
    };
    let started = Simulation::start_with(functions(), setup, |plugin| plugins.open(plugin));
    let (game, problems) = started.unwrap();
    assert_eq!(problems, []);
    game
}

/// Everybody has a body and begins at the gate.
pub fn bodies() -> Bodies {
    Bodies {
        base: id(0, VISITOR),
        space: space(),
        at: gate(HOST),
        around: 0,
    }
}

/// How a host starts whose players have these bodies.
pub fn hosts() -> HostSetup {
    HostSetup {
        characters: Box::new(bodies()),
        ..HostSetup::new(played(game().keys().order()))
    }
}

#[test]
fn the_errand_is_done_over_a_bad_link_and_every_machine_has_the_same_game() {
    for guests in [1, 3] {
        let mut table = Table::new(40 + guests, Weather::STORM, game(), hosts());
        let joins = bodies().joins(HOST, CharacterId(70));
        table.host().send(&joins).unwrap();
        for guest in 1..=guests {
            table.add_as(game(), CharacterId(70 + guest));
        }

        // Each player looks at the game of their own machine, and says what they want there.
        let count = u16::try_from(table.seats.len()).unwrap();
        let mut visitors: Vec<_> = (0..count)
            .map(|player| (Visitor::new(PeerId(player)), None))
            .collect();
        let end = table.net.now() + Duration::from_secs(120);
        while !visitors.iter().all(|(visitor, _)| visitor.is_done()) {
            assert!(table.net.now() < end, "{visitors:?}");
            table.step();
            for ((visitor, seen), seat) in visitors.iter_mut().zip(&mut table.seats) {
                let simulation = seat.session.simulation();
                let now = tick(simulation);
                if seen.replace(now) == Some(now) {
                    continue;
                }
                if let Some(wants) = visitor.looks(simulation.sim().world().stores()) {
                    seat.session.send(&wants).unwrap();
                }
            }
        }
        table.run(Duration::from_secs(2));

        let states = table.states();
        assert_eq!(states, vec![states[0]; states.len()]);
        for seat in &table.seats {
            let stores = seat.session.simulation().sim().world().stores();
            assert_eq!(
                stores.get(QUESTS).get(id(0, ERRAND)).unwrap().stage(),
                Some(DONE)
            );
            assert!(stores.get(TALKS).is_empty());
            for player in 0..count {
                let body = body_of(stores.get(PLAYERS), PeerId(player)).unwrap();
                let held = stores.get(HELD).get(body).unwrap();
                let has = [RING, COIN].map(|thing| held.count_of(&id(0, thing)));
                assert_eq!(has, [0, REWARD]);
            }
            // No machine ever had another game than the host, so nothing had to be repaired.
            let repaired = |event: &&SessionEvent| matches!(event, SessionEvent::Repaired(_));
            assert_eq!(seat.said.iter().find(repaired), None);
        }
    }
}

/// Whoever joins starts from a copy of the host's game, which is made and read like a save.
#[test]
fn what_a_player_held_who_has_left_is_the_same_for_who_joins_later_and_waits_for_them() {
    let mut table = Table::new(48, Weather::STORM, game(), hosts());
    let joins = bodies().joins(HOST, CharacterId(70));
    table.host().send(&joins).unwrap();
    let leaves = table.add_as(game(), CharacterId(71));
    table.run(Duration::from_secs(1));
    let world = table.host().simulation().sim().world();
    let body = body_of(world.stores().get(PLAYERS), PeerId(1)).unwrap();
    for (thing, count) in [(RING, 1), (COIN, 3)] {
        let (holder, thing) = (body, Thing::plain(id(0, thing)));
        let gives = add::Command {
            holder,
            thing,
            count,
        };
        table.host().send(&ItemCommand::from(gives).into()).unwrap();
    }
    table.run(Duration::from_secs(1));
    let seat = &mut table.seats[leaves];
    seat.session.leave(&mut seat.link);
    seat.gone = true;
    table.run(Duration::from_secs(1));

    let mut seats = vec![0];
    // First somebody else joins, and then the one who has left comes back.
    for (character, is_back) in [(72, false), (71, true)] {
        seats.push(table.add_as(game(), CharacterId(character)));
        table.run(Duration::from_secs(2));
        let states = table.states();
        assert_eq!(states, vec![states[0]; states.len()]);
        for seat in &seats {
            let seat = &table.seats[*seat];
            let stores = seat.session.simulation().sim().world().stores();
            let state = stores.get(PLAYERS).get(body).unwrap();
            assert_eq!(state.player().is_some(), is_back);
            let held = stores.get(HELD).get(body).unwrap();
            let has = [RING, COIN].map(|thing| held.count_of(&id(0, thing)));
            assert_eq!(has, [1, 3]);
            let repaired = |event: &&SessionEvent| matches!(event, SessionEvent::Repaired(_));
            assert_eq!(seat.said.iter().find(repaired), None);
        }
    }
}
