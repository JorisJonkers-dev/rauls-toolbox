// SPDX-License-Identifier: GPL-3.0-only

//! What grass and trees look like, looked at in memory.
//!
//! Joins this crate with the renderer of Bevy, because no function says what a shader draws. Each test is a program run of its own,
//! because most of its time goes to the shaders.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test, whose name says that
//! everything is left out.

#[path = "drawn/grass.rs"]
mod grass;
#[path = "drawn/meadow.rs"]
mod meadow;
#[path = "drawn/shade.rs"]
mod shade;
#[path = "drawn/trees.rs"]
mod trees;
#[path = "drawn/wind.rs"]
mod wind;

use std::process::ExitCode;

use nvengine_render_wgpu::adapter;

const TESTS: &[(&str, fn())] = &[
    (
        "drawn::a_tuft_stands_where_the_scene_says",
        grass::where_it_is,
    ),
    (
        "drawn::nothing_is_drawn_in_the_holes_of_a_picture",
        grass::with_holes,
    ),
    (
        "drawn::the_edges_of_blades_are_smooth_with_msaa",
        grass::with_samples,
    ),
    ("drawn::cells_of_grass_come_and_go", grass::by_cells),
    (
        "drawn::grass_gets_thinner_and_ends_at_its_distance",
        grass::from_afar,
    ),
    (
        "drawn::a_missing_model_is_not_drawn",
        grass::without_a_model,
    ),
    ("drawn::the_wind_bends_grass_from_its_root", wind::bends),
    ("drawn::without_wind_grass_stands_still", wind::is_still),
    (
        "drawn::a_part_that_wants_movements_changes_nothing",
        wind::with_movements,
    ),
    (
        "drawn::a_tree_shows_its_part_of_the_picture",
        trees::with_its_part,
    ),
    (
        "drawn::nothing_of_a_tree_is_above_its_crown",
        trees::with_nothing_in_the_air,
    ),
    (
        "drawn::a_picture_that_goes_has_no_straight_side",
        trees::without_a_straight_side,
    ),
    (
        "drawn::a_crown_near_the_player_has_no_stairs",
        trees::without_stairs,
    ),
    (
        "drawn::a_tree_is_as_bright_as_the_scene_says",
        trees::as_bright_as_its_leaves,
    ),
    (
        "drawn::a_lamp_makes_grass_and_trees_brighter",
        trees::in_the_light_of_a_lamp,
    ),
    (
        "drawn::a_tree_has_a_shadow_from_every_side",
        trees::with_its_shadow,
    ),
    (
        "drawn::light_from_clouds_is_on_grass_in_the_open",
        trees::under_clouds,
    ),
    (
        "drawn::light_comes_through_leaves_when_it_is_wanted",
        trees::against_the_sun,
    ),
    (
        "drawn::grass_takes_the_shade_of_a_corner_and_not_of_a_lamp",
        shade::in_a_corner_and_not_under_a_lamp,
    ),
    (
        "drawn::open_ground_is_no_darker_than_the_flat_ground",
        shade::open_ground,
    ),
    (
        "drawn::nothing_crawls_when_the_camera_moves_or_the_wind_blows",
        shade::nothing_crawls,
    ),
    (
        "drawn::a_card_whose_file_says_up_is_no_darker_on_open_ground",
        shade::a_card_whose_file_says_up,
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
