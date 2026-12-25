// SPDX-License-Identifier: GPL-3.0-only

//! A small made-up game on two machines, which have to stay the same.

use std::collections::BTreeSet;

use nvsim_core::{CommandSource, PeerId, Place, ShardMap, Sharding as _};

use crate::commands::change_value;
use crate::stores::values::{VALUES, ValueChange};
use crate::testing::{ANN, BOB, CID, Command, Game, Rest, joins, leaves, made, puts, wants};
use crate::values::testing::{PLACED, changes, enters, game, id};
use crate::{ActorCommand, ActorValue, People, Players, Values, Walk, Wishes};

const AHEAD: Walk = Walk {
    direction: 0,
    share: 255,
};

/// Two machines that get the same commands.
struct Session([Game; 2]);

impl Session {
    fn new() -> Self {
        Self([game(), game()])
    }

    fn send(&mut self, source: &CommandSource, command: &Command) {
        for game in &mut self.0 {
            game.send(source.clone(), command.clone());
        }
    }

    /// Makes a tick on both machines, which answer the same and are the same after it. Gives how many commands were
    /// refused.
    fn tick(&mut self) -> usize {
        let [one, other] = &mut self.0;
        let answers = one.tick();
        assert_eq!(answers, other.tick());
        assert_eq!(one.hash(), other.hash(), "{:?}", one.sim.world().tick());
        let refused =
            |answer: &&nvsim_core::Answer| matches!(answer, nvsim_core::Answer::Refused(_));
        answers.iter().filter(refused).count()
    }

    fn does(&mut self, player: PeerId, command: impl Into<Command>) {
        self.send(&CommandSource::Peer(player), &command.into());
        assert_eq!(self.tick(), 0);
    }

    /// The second machine stops, and another one goes on from a save of the first.
    fn restart(&mut self) {
        let [one, other] = &mut self.0;
        *other = game();
        other.load(&one.save());
        assert_eq!(one.hash(), other.hash());
    }
}

#[test]
fn two_players_join_steer_leave_and_come_back() {
    let mut session = Session::new();
    session.does(ANN, joins(ANN, 70, [0.0; 3]));
    session.does(ANN, joins(BOB, 71, [10.0, 0.0, 0.0]));
    session.does(BOB, ActorCommand::from(wants(AHEAD, 0, false)));
    session.does(ANN, ActorCommand::from(wants(AHEAD, 16_384, false)));
    session.restart();
    session.does(ANN, leaves(BOB));
    session.restart();
    session.does(ANN, joins(CID, 71, [0.0; 3]));
    for game in &session.0 {
        // ANN went right in three ticks, and BOB ahead in two.
        assert_eq!(game.at(made(0)), Some([6.0, 0.0, 0.0]));
        assert_eq!(game.at(made(1)), Some([10.0, 4.0, 0.0]));
        assert_eq!((game.body(CID), game.body(BOB)), (Some(made(1)), None));
    }
}

/// Everything that can happen, in an order that a seed decides, with a new second machine from time to time. Commands
/// wait in the save then.
#[test]
fn a_long_game_of_anything_is_the_same_on_two_machines() {
    for seed in 1..=4_u64 {
        let mut session = Session::new();
        let mut state = seed;
        let mut any = |below: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % below
        };
        let (mut refused, mut ticks, mut hurt) = (0, 0, 0);
        while ticks < 400 {
            for _ in 0..any(4) {
                let player = PeerId(u16::try_from(any(3)).unwrap());
                let peer = CommandSource::Peer(player);
                let host = CommandSource::Peer(ANN);
                let small = |number: u64| u8::try_from(number).unwrap();
                let (source, command) = match any(28) {
                    0..3 => {
                        let mut enters = enters(player, any(5));
                        enters.at[0] = f32::from(small(any(9)));
                        (host, ActorCommand::from(enters).into())
                    }
                    // A player, somebody whom a plugin has put there, or nobody. Most of it is about a few values.
                    20.. => {
                        let person = match small(any(8)) {
                            at @ 0..2 => id(PLACED[usize::from(at)]),
                            at => made(u32::from(at) - 2),
                        };
                        let number = f32::from(small(any(256))) / 7.0;
                        let what = match any(6) {
                            0 | 1 => ValueChange::Damage(number),
                            2 => ValueChange::Restore(number),
                            3 => ValueChange::Add(number - 18.0),
                            4 => ValueChange::Force(number),
                            _ => ValueChange::SetBase(number),
                        };
                        let value = [ActorValue::HEALTH.code(), ActorValue::GUNS.code(), 80];
                        let command = change_value::Command {
                            person,
                            value: value[usize::from(small(any(20))) / 9],
                            what,
                            by: (any(2) == 0).then(|| id(PLACED[0])),
                        };
                        // A player sends it now and then too, and is refused.
                        let source = if any(9) == 0 { peer } else { host };
                        (source, ActorCommand::from(command).into())
                    }
                    3 => (host, leaves(player).into()),
                    4 => (host, Rest(any(2) == 0).into()),
                    5 => {
                        let body = made(u32::try_from(any(5)).unwrap());
                        (
                            host,
                            puts(body, [1.0, 2.0, f32::from(small(any(30)))]).into(),
                        )
                    }
                    // Only the host may do that.
                    6 => (peer, leaves(ANN).into()),
                    _ => {
                        let walk = Walk {
                            direction: small(any(256)),
                            share: small(any(256)),
                        };
                        let around = u16::try_from(any(65_536)).unwrap();
                        let steer = wants(walk, around, any(4) == 0);
                        (peer, ActorCommand::from(steer).into())
                    }
                };
                session.send(&source, &command);
            }
            if any(20) == 0 {
                session.restart();
            }
            refused += session.tick();
            hurt = hurt.max(session.0[0].stores().get(VALUES).len());
            ticks += 1;
        }
        assert!(refused > 10 && hurt > 3, "seed {seed}: {refused}, {hurt}");
    }
}

#[test]
fn a_machine_that_differs_is_repaired_shard_by_shard() {
    let shards = ShardMap::new().with::<Players>().with::<Wishes>();
    let Session([mut one, mut other]) = Session::new();
    // One machine has another player for the character, and somebody else's wish.
    for (game, player, around) in [(&mut one, BOB, 5), (&mut other, CID, 6)] {
        game.host(joins(ANN, 70, [0.0; 3])).unwrap();
        game.host(joins(CID, 72, [0.0; 3])).unwrap();
        game.host(leaves(CID)).unwrap();
        game.host(joins(player, 71, [0.0; 3])).unwrap();
        let looks = ActorCommand::from(wants(Walk::STAND, around, false));
        game.host(looks).unwrap();
    }
    let hashes = [&one, &other].map(|game| shards.hashes(game.stores()));
    let differing: BTreeSet<_> = hashes[0].differing(&hashes[1]);
    let places: Vec<_> = differing
        .iter()
        .map(|shard| (shard.store, shard.place))
        .collect();
    let (players, wishes) = (Players::STORE.id(), Wishes::STORE.id());
    let expected = [
        (players, Place::Player(BOB)),
        (players, Place::Player(CID)),
        (wishes, Place::Whole),
    ];
    assert_eq!(places, expected);

    let tick = one.sim.world().tick();
    let taken = shards
        .take(one.stores(), tick, &differing, &one.keys())
        .unwrap();
    let keys = one.keys();
    other.sim.repair(&shards, &taken, &keys).unwrap();
    assert_eq!(one.hash(), other.hash());
    assert_eq!(other.body(BOB), Some(made(2)));
}

/// Two commands of one tick change one value. They count in the order of the numbers of their senders, whatever the order in
/// which they came.
#[test]
fn two_changes_of_one_value_in_one_tick_are_the_same_on_two_machines() {
    let Session([mut one, mut other]) = Session::new();
    let person = id(PLACED[0]);
    let commands = [ValueChange::Damage(30.0), ValueChange::Restore(20.0)];
    let mut commands = commands.map(|what| changes(person, ActorValue::HEALTH, what));
    for (game, reversed) in [(&mut one, false), (&mut other, true)] {
        let mut sources = [CommandSource::Peer(ANN), CommandSource::Lab];
        if reversed {
            commands.reverse();
            sources.reverse();
        }
        for (source, command) in sources.into_iter().zip(&commands) {
            game.send(source, command.clone());
        }
        game.tick();
        // The player comes before the lab, so the damage is there when it is restored.
        let health = People::of(game.stores()).now(person, ActorValue::HEALTH);
        assert_eq!(health, Ok(40.0));
    }
    assert_eq!(one.hash(), other.hash());
}

/// The values of a player are in the shard of that player, and all others in one.
#[test]
fn a_player_whose_values_differ_is_repaired_alone() {
    let shards = ShardMap::new().with::<Players>().with::<Wishes>();
    let shards = shards.with::<Values>();
    let Session([mut one, mut other]) = Session::new();
    for (game, damage) in [(&mut one, 1.0), (&mut other, 2.0)] {
        for (player, character) in [(ANN, 70), (BOB, 71), (CID, 72)] {
            let enters = ActorCommand::from(enters(player, character));
            game.host(enters).unwrap();
        }
        let mut hurts = |person, damage| {
            let what = ValueChange::Damage(damage);
            game.host(changes(person, ActorValue::HEALTH, what))
                .unwrap();
        };
        hurts(made(0), 5.0);
        hurts(made(1), damage);
        hurts(made(2), damage);
        hurts(id(PLACED[0]), 5.0);
        game.host(leaves(CID)).unwrap();
    }
    let differing = |one: &Game, other: &Game| {
        let [one, other] = [one, other].map(|game| shards.hashes(game.stores()));
        one.differing(&other)
    };
    let found = differing(&one, &other);
    let places: Vec<_> = found
        .iter()
        .map(|shard| (shard.store, shard.place))
        .collect();
    let values = Values::STORE.id();
    // CID has left, so their values are among those of everybody else.
    let expected = [(values, Place::Whole), (values, Place::Player(BOB))];
    assert_eq!(places, expected);
    let tick = one.sim.world().tick();
    let taken = shards
        .take(one.stores(), tick, &found, &one.keys())
        .unwrap();
    other.sim.repair(&shards, &taken, &one.keys()).unwrap();
    assert_eq!(one.hash(), other.hash());
    assert!(differing(&one, &other).is_empty());
}
