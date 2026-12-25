// SPDX-License-Identifier: GPL-3.0-only

//! The same commands give the same state after every tick, on every machine.

mod hashes;

use hashes::Hashes;
use nvsim_core::{SimSystem, Tick};
use nvsim_game::Event;
use nvsim_testkit::{Replay, systems};

const SEEDS: [u64; 3] = [1, 2, 3];

/// Plays a game to its end.
fn played(replay: &Replay, systems: Vec<Box<dyn SimSystem<Event>>>) -> Hashes {
    let mut game = replay.start(systems);
    let mut hashes = Hashes::default();
    for _ in 0..Replay::TICKS {
        replay.run(&mut game, 1);
        hashes.add(&game);
    }
    hashes
}

#[test]
fn a_replay_gives_the_committed_hashes() {
    for seed in SEEDS {
        let hashes = played(&Replay::from_seed(seed), systems(None));
        hashes.compare(&format!("replay-{seed}"));
    }
}

/// So the line that differs names the store in which something went wrong.
#[test]
fn a_changed_value_shows_in_the_line_of_its_store_and_in_no_other() {
    let replay = Replay::from_seed(1);
    let [good, bad] = [None, Some(Tick(20))].map(|slip| played(&replay, systems(slip)).text());
    let both = good.lines().zip(bad.lines());
    let differ: Vec<_> = both.filter(|(good, bad)| good != bad).collect();
    let [(good, bad)] = differ[..] else {
        panic!("{differ:?}")
    };
    let store = "world.positions: ";
    assert!(good.starts_with(store) && bad.starts_with(store), "{good}");
    let after_ten = store.len() + 16;
    assert_eq!(good[..after_ten], bad[..after_ten], "it slips in tick 20");
}

#[test]
fn a_replay_does_not_depend_on_the_order_in_which_things_are_added() {
    for seed in SEEDS {
        let (one, other) = (
            Replay::from_seed(seed),
            Replay::from_seed(seed).arriving_otherwise(),
        );
        let backwards = systems(None).into_iter().rev().collect();
        assert_eq!(
            one.run(&mut one.start(systems(None)), Replay::TICKS),
            other.run(&mut other.start(backwards), Replay::TICKS)
        );
    }
}

/// The proof that the tests above can fail: one number of one reference is enough.
#[test]
fn a_changed_value_shows_from_its_tick_on() {
    for seed in SEEDS {
        let replay = Replay::from_seed(seed);
        let good = replay.run(&mut replay.start(systems(None)), Replay::TICKS);
        let slipping = systems(Some(Tick(20)));
        let bad = replay.run(&mut replay.start(slipping), Replay::TICKS);
        for (tick, (good, bad)) in (1..).zip(good.iter().zip(&bad)) {
            assert_eq!(good == bad, tick < 20, "seed {seed}, tick {tick}");
        }
    }
}
