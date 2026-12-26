// SPDX-License-Identifier: GPL-3.0-only

//! What the water looks like, looked at in memory.
//!
//! Joins this crate with the renderer of Bevy, because no function says what a shader draws. Each test is a program run of its own,
//! because most of its time goes to the shaders.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test, whose name says that
//! everything is left out.

#[path = "drawn/colours.rs"]
mod colours;
#[path = "drawn/lake.rs"]
mod lake;
#[path = "drawn/mirror.rs"]
mod mirror;
#[path = "drawn/waves.rs"]
mod waves;

use std::process::ExitCode;

use nvengine_render_wgpu::adapter;

const TESTS: &[(&str, fn())] = &[
    (
        "drawn::the_colour_goes_from_shallow_to_deep_by_the_water_below",
        colours::by_depth,
    ),
    ("drawn::the_shore_has_no_edge", colours::at_the_shore),
    (
        "drawn::the_waves_go_by_the_time_of_the_scene_alone",
        waves::by_the_time_alone,
    ),
    (
        "drawn::still_water_mirrors_the_sky_and_the_sun",
        waves::the_sky_and_the_sun,
    ),
    (
        "drawn::a_picture_of_waves_comes_from_the_files",
        waves::from_a_file,
    ),
    (
        "drawn::a_post_is_mirrored_where_it_has_to_be",
        mirror::of_a_post,
    ),
    (
        "drawn::the_largest_water_has_the_mirror_image",
        mirror::of_the_largest_water,
    ),
    (
        "drawn::people_are_mirrored_when_everything_is",
        mirror::of_people,
    ),
    ("drawn::waves_bend_the_mirror_image", mirror::in_waves),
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
