// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3, joining every reader of `nvdata` with every file of the player (`docs/testing.md`, "The game-data
//! lane").
//!
//! Every file, loose or in an archive, is counted by its kind and by who reads it, and those with a reader in `nvdata`
//! are read: whole, in part or not at all. `cargo xtask game-data` makes the report from the numbers. It is a measure
//! and no gate: a file that is refused is a number in the report. The test fails when a reader panics, when a folder
//! has more files than are looked at, and when there is nothing to look at.

#[path = "every_file/mod.rs"]
mod every_file;

use std::time::Instant;

use every_file::Files;
use nvdata_testkit::game_data::{self, Progress, Table};

#[test]
fn game_data_table_of_every_file() {
    let name = "game_data_table_of_every_file";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let started = Instant::now();
    let files = Files::find(&roots);
    let bytes = files.bytes();
    let progress = Progress::new(name, bytes);
    let sofar = |table: &Table| table.write(name);
    let (findings, mut table) = files.read(|bytes| progress.add(bytes), sofar);
    every_file::add_time(&mut table, "every file was read", started.elapsed(), bytes);
    table.write(name);
    findings.finish(name, &roots, 1);
}
