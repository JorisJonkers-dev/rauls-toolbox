// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3, joining the readers of plugins and scripts with the files of the player (`docs/testing.md`, "The
//! game-data lane").
//!
//! It counts which script functions the game and the mods call, and writes the count beside the report. It is a measure
//! and no gate: the test fails when a reader panics, when a folder has more files than are looked at, and when there is
//! nothing to look at.

#[path = "every_file/called.rs"]
mod called;

#[test]
fn game_data_called_functions() {
    called::count_the_calls();
}
