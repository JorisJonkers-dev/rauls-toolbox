// SPDX-License-Identifier: GPL-3.0-only

//! The same commands give the same state after every tick, on every machine.

use std::fmt::Write as _;
use std::path::Path;

use nvdata_testkit::golden::assert_golden;
use nvsim_core::Tick;
use nvsim_testkit::{Replay, systems};

const SEEDS: [u64; 3] = [1, 2, 3];

/// When these hashes change, every machine of a session and every replay needs the new program. The merge queue
/// compares them on Linux, macOS and Windows. After a change that is meant to change them, `UPDATE_GOLDEN=1` with this
/// test writes the file again.
#[test]
fn a_replay_gives_the_committed_hashes() {
    let mut text = String::new();
    for seed in SEEDS {
        let replay = Replay::from_seed(seed);
        let hashes = replay.run(&mut replay.start(systems(None)), Replay::TICKS);
        for (tick, hash) in (1..).zip(hashes) {
            writeln!(text, "seed {seed} tick {tick}: {hash}").unwrap();
        }
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/replay.txt");
    assert_golden(&file, &text);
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
