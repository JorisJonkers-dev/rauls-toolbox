// SPDX-License-Identifier: GPL-3.0-only
//! The synthetic world of `cargo xtask bench`: its mods overlap, its files are written, and the whole thing runs
//! through the two commands it times (in the small shape).

#[path = "../examples/bench/world.rs"]
mod world;

use std::collections::BTreeSet;

use nvdata_testkit::TempDir;
use nvmod_testkit::BaseBuilder;
use world::{Shape, paths_of_mod};

const SMALL: Shape = Shape {
    mods: 6,
    files_per_mod: 40,
    paths: 120,
};

fn nvmod(args: &[&str]) -> (u8, String) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = nvmod_cli::run(&args, &mut out, &mut err);
    (code, String::from_utf8_lossy(&out).into_owned())
}

#[test]
fn every_mod_has_its_files_and_neighbours_overlap() {
    let first: BTreeSet<String> = paths_of_mod(SMALL, 0).into_iter().collect();
    let second: BTreeSet<String> = paths_of_mod(SMALL, 1).into_iter().collect();
    assert_eq!(first.len(), SMALL.files_per_mod);
    assert!(
        first.intersection(&second).count() > 0,
        "neighbours overlap"
    );
    assert_ne!(first, second);
}

#[test]
fn the_world_is_written_and_both_timed_commands_succeed() {
    let work = TempDir::new("bench-world-test");
    let game = work.path().join("base");
    BaseBuilder::steam().write(&game);
    let root = work.path().join("fnv");
    let (game_arg, root_arg) = (
        game.to_string_lossy().into_owned(),
        root.to_string_lossy().into_owned(),
    );
    assert_eq!(
        nvmod(&["init", "--base", &game_arg, "--instance", &root_arg]).0,
        0
    );
    world::write(&root, SMALL);
    let (code, out) = nvmod(&["conflicts", "--json", "--instance", &root_arg]);
    assert_eq!(code, 0);
    assert!(out.contains("\"conflicts\""), "{out}");
    assert_eq!(nvmod(&["stage", "--full", "--instance", &root_arg]).0, 0);
}

#[test]
fn the_shapes_of_the_benchmark_are_large_and_the_quick_one_is_smaller() {
    const {
        assert!(Shape::QUICK.mods < Shape::FULL.mods);
        assert!(
            Shape::QUICK.files_per_mod * Shape::QUICK.mods
                < Shape::FULL.files_per_mod * Shape::FULL.mods
        );
        // More files than paths, so that the mods overlap and a winner has to be chosen.
        assert!(Shape::FULL.files_per_mod * Shape::FULL.mods > Shape::FULL.paths);
    }
}
