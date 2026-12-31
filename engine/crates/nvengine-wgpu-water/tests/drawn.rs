// SPDX-License-Identifier: GPL-3.0-only

//! What the water looks like, looked at in memory.
//!
//! Joins this crate with the renderer of Bevy, because no function says what a shader draws. Each test is a program run of its own,
//! because most of its time goes to the shaders.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test, whose name says that
//! everything is left out.

#[path = "drawn/below.rs"]
mod below;
#[path = "drawn/cameras.rs"]
mod cameras;
#[path = "drawn/colours.rs"]
mod colours;
#[path = "drawn/lake.rs"]
mod lake;
#[path = "drawn/mirror.rs"]
mod mirror;
#[path = "drawn/village.rs"]
mod village;
#[path = "drawn/waves.rs"]
mod waves;

use std::process::ExitCode;

use nvengine_render_wgpu::adapter;

const TESTS: &[(&str, fn())] = &[
    (
        "drawn::the_colour_goes_from_shallow_to_deep_by_the_water_below",
        colours::by_depth,
    ),
    (
        "drawn::a_colour_of_its_own_is_mixed_with_the_mirror_image",
        colours::of_the_mirror,
    ),
    ("drawn::the_shore_has_no_edge", colours::at_the_shore),
    ("drawn::water_bends_what_lies_in_it", colours::bent),
    (
        "drawn::the_waves_go_by_the_time_of_the_scene_alone",
        waves::by_the_time_alone,
    ),
    (
        "drawn::still_water_mirrors_the_sky_and_the_sun",
        waves::the_sky_and_the_sun,
    ),
    (
        "drawn::the_sun_shines_on_water_that_hides_nothing",
        waves::the_sun_on_clear_water,
    ),
    (
        "drawn::the_path_of_the_moon_is_darker_than_the_moon",
        waves::the_path_of_the_moon,
    ),
    (
        "drawn::water_beside_the_sun_in_it_is_not_white",
        waves::a_sun_that_is_far_brighter_than_white,
    ),
    (
        "drawn::the_sun_of_a_weather_has_its_own_number_in_the_water",
        waves::the_sun_of_a_weather,
    ),
    (
        "drawn::a_picture_of_waves_comes_from_the_files",
        waves::from_a_file,
    ),
    (
        "drawn::waves_far_away_do_not_repeat",
        waves::that_do_not_repeat_far_away,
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
    ("drawn::shadows_are_mirrored", mirror::of_a_shadow),
    ("drawn::waves_bend_the_mirror_image", mirror::in_waves),
    (
        "drawn::water_behind_a_wall_has_no_mirror_image",
        mirror::behind_a_wall,
    ),
    (
        "drawn::after_a_quick_turn_the_mirror_image_is_there_at_once",
        mirror::after_a_quick_turn,
    ),
    (
        "drawn::many_things_in_one_pixel_of_the_mirror_image_are_mixed",
        mirror::of_a_fence_in_steep_waves,
    ),
    (
        "drawn::a_fire_on_the_shore_makes_no_white_field_in_the_water",
        mirror::of_a_fire_in_steep_waves,
    ),
    (
        "drawn::a_hill_takes_the_sun_out_of_the_water",
        mirror::of_a_hill_before_the_sun,
    ),
    (
        "drawn::on_the_way_into_the_water_no_frame_is_without_it",
        below::on_the_way_in,
    ),
    (
        "drawn::water_hides_what_is_far_away_in_it",
        below::through_the_fog,
    ),
    (
        "drawn::from_in_the_water_one_sees_out_straight_above",
        below::from_below,
    ),
    (
        "drawn::light_from_clouds_is_light_around_for_water",
        below::under_clouds,
    ),
    (
        "drawn::far_water_is_seen_only_where_a_near_one_goes_on",
        below::far_away,
    ),
    (
        "drawn::water_is_the_same_with_several_samples_for_a_pixel",
        cameras::with_samples,
    ),
    (
        "drawn::water_is_the_same_in_a_smaller_picture",
        cameras::in_half_the_size,
    ),
    (
        "drawn::the_mirror_image_has_no_depths_no_normals_and_no_movement",
        cameras::with_all_that_a_part_needs,
    ),
    (
        "drawn::without_water_the_picture_is_the_same",
        village::without_water,
    ),
    (
        "drawn::the_card_gets_all_sheets_of_water_ready_in_one_go",
        village::in_one_go,
    ),
    (
        "drawn::sheets_of_one_look_are_one_call_and_lie_over_each_other_as_before",
        village::over_each_other,
    ),
    (
        "drawn::the_mirror_image_has_the_shadows_of_the_picture",
        village::the_shadows_of_the_picture,
    ),
    (
        "drawn::the_mirror_image_takes_time_only_when_it_is_wanted",
        mirror::timed,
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
