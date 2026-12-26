// SPDX-License-Identifier: GPL-3.0-only

//! Test level T3, joining the start of the engine and its converters with every file of the player (`docs/testing.md`,
//! "The game-data lane").
//!
//! Each game is started from its own plugins, and the engine makes a picture, a skeleton, an animation, a texture or a
//! sound of every file that it has a converter for. `cargo xtask game-data` makes the report from the numbers. It is a
//! measure and no gate: what the engine refuses is a number in the report. The test fails when a converter or the start
//! panics, and when there is nothing to look at.

#[path = "every_asset/mod.rs"]
mod every_asset;

use std::time::Instant;

use every_asset::Part;
use nvdata_testkit::game_data::{self, Findings, Progress, RootKind};

#[test]
fn game_data_table_of_the_engine() {
    let name = "game_data_table_of_the_engine";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let started = Instant::now();
    let mut findings = Findings::new();
    let parts = Part::all(&roots, &mut findings);
    let files = every_asset::files(&parts);
    let progress = Progress::new(name, files);
    let sofar = |table: &game_data::Table| table.write(name);
    let mut seen = every_asset::everything(&parts, |files| progress.add(files), sofar);
    seen.findings.merge(findings);
    let row = [
        "time",
        "the engine started each game and made what it can of its files",
        "",
        "",
    ];
    let took = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    seen.table.add(RootKind::Game, row, "milliseconds", took);
    seen.table.add(RootKind::Game, row, "files", files);
    seen.table.write(name);
    seen.findings.finish(name, &roots, 1);
}
