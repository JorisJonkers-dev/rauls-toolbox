// SPDX-License-Identifier: GPL-3.0-only

//! What the far land looks like, looked at in memory.
//!
//! Joins this crate with the renderer of Bevy, because no function says what a shader draws. Each test is a program run of its
//! own, because most of its time goes to the shaders.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test, whose name says that
//! everything is left out.

#[path = "drawn/land.rs"]
mod land;
#[path = "drawn/plain.rs"]
mod plain;
#[path = "drawn/things.rs"]
mod things;
#[path = "drawn/trees.rs"]
mod trees;

use std::process::ExitCode;

use nvengine_render_wgpu::adapter;

const TESTS: &[(&str, fn())] = &[
    (
        "drawn::land_lies_where_its_file_says",
        land::where_its_file_says,
    ),
    (
        "drawn::land_is_not_drawn_in_the_near_cells_and_everywhere_else",
        land::without_the_near_cells,
    ),
    (
        "drawn::land_stays_until_the_near_ground_has_its_pictures",
        land::until_the_near_ground_is_drawn,
    ),
    (
        "drawn::nobody_looks_below_an_edge_of_the_land",
        land::with_walls_below_its_edges,
    ),
    (
        "drawn::things_of_a_near_cell_are_not_drawn",
        things::by_their_cells,
    ),
    (
        "drawn::things_stay_until_the_near_ones_are_drawn",
        things::until_the_near_ones_are_drawn,
    ),
    (
        "drawn::trees_are_cut_by_their_pictures",
        trees::cut_by_their_pictures,
    ),
];

const LEFT_OUT: &str = "all_left_out_because_there_is_no_graphics_driver";

fn main() -> ExitCode {
    let nothing: &[(&str, fn())] = &[(LEFT_OUT, || {
        println!("no graphics driver was found, so nothing was drawn");
    })];
    let tests = if adapter().is_some() { TESTS } else { nothing };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let has = |word: &str| words.iter().any(|one| one == word);
    if has("--list") {
        // None is one that has to be asked for.
        for (name, _) in tests.iter().filter(|_| !has("--ignored")) {
            println!("{name}: test");
        }
        return ExitCode::SUCCESS;
    }
    let names: Vec<_> = words.iter().filter(|word| !word.starts_with('-')).collect();
    let is_meant = |test: &str| {
        let fits = |name: &&String| {
            if has("--exact") {
                test == **name
            } else {
                test.contains(name.as_str())
            }
        };
        names.is_empty() || names.iter().any(fits)
    };
    for (name, test) in tests.iter().filter(|(name, _)| is_meant(name)) {
        println!("{name}");
        test();
    }
    ExitCode::SUCCESS
}
