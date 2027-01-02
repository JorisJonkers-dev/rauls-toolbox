// SPDX-License-Identifier: GPL-3.0-only

//! Somebody plays the made-up village, and it is in the picture: the first screen, the people, the conversation, the open house,
//! the land to the horizon, a fire in a dark room, and glass over water.
//!
//! `tests/walk.rs` plays the whole quest without a picture. Only these tests show that what [`nvengine_app::play`] wires for a
//! picture is seen. A driver rounds in its own way, so nothing here compares one pixel with a number.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test, whose name says that
//! all of them are left out.

#[path = "drawn/far.rs"]
mod far;
#[path = "drawn/glass.rs"]
mod glass;
#[path = "../examples/first_walk/hands.rs"]
#[expect(dead_code, reason = "this test does only a part of what hands can do")]
mod hands;
#[path = "drawn/lamp.rs"]
mod lamp;
#[path = "drawn/looks.rs"]
mod looks;
#[path = "drawn/materials.rs"]
mod materials;
#[path = "../examples/first_walk/saltwell.rs"]
mod saltwell;
#[path = "../examples/first_walk/walk.rs"]
#[expect(dead_code, reason = "this test walks only a part of the way")]
mod walk;

use std::process::ExitCode;

use bevy::math::Vec3;
use nvdata_testkit::TempDir;
use nvengine_render_wgpu::{Picture, Target, adapter};
use nvengine_testkit::places::village::{ILSE, TESSA};
use nvengine_testkit::places::{Size, Village};

use hands::{Hands, shows_the_menus};
use saltwell::saltwell;

type Test = (&'static str, fn());

/// The first name stands in `.config/nextest.toml`. `drawn::` puts the others among the tests that draw there, which take turns:
/// beside all others one of them ran into its limit on a slow machine.
const DRAWN: &[Test] = &[
    ("the_made_up_world_is_in_the_picture", all_steps),
    (
        "drawn::the_mountain_stands_behind_the_last_near_cell_unless_coarser_land_is_wanted",
        far::the_mountain_behind_the_last_near_cell,
    ),
    (
        "drawn::in_no_frame_of_the_walk_is_there_a_hole_or_land_twice",
        far::no_hole_or_land_twice_in_any_frame,
    ),
    (
        "drawn::a_fire_lights_the_floor_from_where_its_model_says",
        lamp::over_its_foot,
    ),
    (
        "drawn::a_pane_is_seen_from_its_front_alone_and_in_the_water_too",
        glass::over_water,
    ),
    (
        "drawn::the_original_look_is_the_picture_without_the_looks",
        looks::the_original_look_is_the_picture_without_the_looks,
    ),
    (
        "drawn::the_key_shows_the_other_look_and_changes_no_setting",
        looks::the_key_shows_the_other_look_and_changes_no_setting,
    ),
];
const LEFT_OUT: &[Test] = &[("all_left_out_because_there_is_no_graphics_driver", say_why)];
const SIZE: [u32; 2] = [480, 270];

fn say_why() {
    println!("no graphics driver was found, so nothing was drawn and nothing was checked");
}

/// The mean colour of a part of the picture, whose sides are in parts of the whole.
fn colour(hands: &mut Hands, [left, top]: [f32; 2], [right, bottom]: [f32; 2]) -> Vec3 {
    let share = |at: u32, size: u32| {
        let whole = |number| f32::from(u16::try_from(number).expect("a small picture"));
        whole(at) / whole(size)
    };
    let picture = Picture::of(&mut hands.app);
    let inside = picture.pixels().filter(|([x, y], _)| {
        let (x, y) = (share(*x, SIZE[0]), share(*y, SIZE[1]));
        (left..right).contains(&x) && (top..bottom).contains(&y)
    });
    let (sum, count) = inside.fold((Vec3::ZERO, 0.0), |(sum, count), (_, [r, g, b, _])| {
        (sum + Vec3::from([r, g, b].map(f32::from)), count + 1.0)
    });
    sum / count
}

/// The colour of what is in the middle.
fn middle(hands: &mut Hands) -> Vec3 {
    // Beside the point that shows where the middle is.
    colour(hands, [0.505, 0.51], [0.515, 0.54])
}

fn all_steps() {
    let home = TempDir::new("walk-drawn");
    let size = Size {
        cells_around: 1,
        pixels: 64,
    };
    let village = saltwell(size, Village::MORNING, home.path());
    let [width, height] = SIZE;
    let target = Target::Memory { width, height };
    let mut hands = Hands::on(village.play.clone(), Some(target));
    shows_the_menus(&mut hands.app);
    hands.waits(10);
    let whole = |hands: &mut Hands| colour(hands, [0.0; 2], [1.0; 2]);

    println!("the first screen is there, and then the village");
    let first = whole(&mut hands);
    walk::begins(&mut hands, "new-game");
    hands.waits_for_files();
    let gate = whole(&mut hands);
    assert!(first.distance(gate) > 10.0, "{first} {gate}");

    println!("the sky is over the village, and somebody in red clothes stands before the bell");
    hands.walks_to(TESSA.feet + Vec3::new(0.3, 0.0, 1.8));
    hands.looks_at(hands.feet() + Vec3::new(0.0, 40.0, 30.0));
    let sky = middle(&mut hands);
    assert!(sky.z > sky.x, "{sky}");
    hands.looks_at(TESSA.feet + Vec3::Y * 1.3);
    let shirt = middle(&mut hands);
    assert!(shirt.x > 1.4 * shirt.z, "{shirt}");

    println!("a conversation is over the picture");
    let below = |hands: &mut Hands| colour(hands, [0.2, 0.6], [0.8, 1.0]);
    let world = below(&mut hands);
    walk::speaks_to(&mut hands, TESSA);
    walk::listens(&mut hands);
    let menu = below(&mut hands);
    assert!(world.distance(menu) > 5.0, "{world} {menu}");
    walk::leaves(&mut hands);

    println!("under the roof of the open house it is darker than outside");
    let outside = whole(&mut hands);
    walk::goes_into_the_house(&mut hands);
    hands.looks_at(ILSE.feet + Vec3::Y);
    let inside = whole(&mut hands);
    assert!(inside.length() < outside.length(), "{inside} {outside}");

    println!("every material is made after its textures");
    materials::come_after_their_textures(&mut hands.app);
}

/// The part of the interface of Rust's test programs that a test runner uses.
fn main() -> ExitCode {
    let tests = adapter().map_or(LEFT_OUT, |_| DRAWN);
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
    let is_wanted = |test: &str| names.is_empty() || names.iter().any(|one| test.contains(*one));
    for (_, test) in tests.iter().filter(|(name, _)| is_wanted(name)) {
        test();
    }
    ExitCode::SUCCESS
}
