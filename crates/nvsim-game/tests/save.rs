// SPDX-License-Identifier: GPL-3.0-only

//! A game that is saved and loaded in the middle is the game that was never saved.

use nvsim_game::Simulation;
use nvsim_save::SaveFile;
use nvsim_testkit::Replay;
use proptest::prelude::*;

/// The file of a save of this moment.
fn file(simulation: &Simulation) -> Vec<u8> {
    simulation.save().unwrap().to_bytes().unwrap()
}

proptest! {
    #[test]
    fn a_saved_and_loaded_game_has_the_same_hash(
        seed in any::<u64>(),
        saved_at in 0..=Replay::TICKS,
        played in 0..=Replay::TICKS,
    ) {
        let replay = Replay::from_seed(seed);
        let mut whole = replay.start(Vec::new());
        replay.run(&mut whole, saved_at);
        let saved = file(&whole);
        // One program has just started, and one is somewhere else in the game.
        let mut fresh = replay.start(Vec::new());
        let mut used = replay.start(Vec::new());
        replay.run(&mut used, played);
        for simulation in [&mut fresh, &mut used] {
            simulation.load(SaveFile::read(&saved).unwrap()).unwrap();
        }
        prop_assert_eq!(&file(&fresh), &saved);

        let rest = Replay::TICKS + 4 - saved_at;
        let hashes = replay.run(&mut whole, rest);
        prop_assert_eq!(&replay.run(&mut fresh, rest), &hashes);
        prop_assert_eq!(&replay.run(&mut used, rest), &hashes);
        prop_assert_eq!(file(&fresh), file(&whole));
    }
}
