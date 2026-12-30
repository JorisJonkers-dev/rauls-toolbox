// SPDX-License-Identifier: GPL-3.0-only

//! The preview, looked at in memory: that each option changes it, that it is the picture of the game, that nothing of it stays, and
//! how many pictures of the world it takes.
//!
//! Joins the whole engine, the backend that draws, the menus and this crate. No test of one of them has the picture that a page
//! shows. Each test is a program run of its own, because most of its time goes to the shaders.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test, whose name says that
//! everything is left out.

#[path = "../examples/previews/on_the_page.rs"]
mod on_the_page;

use std::process::ExitCode;
use std::time::Duration;

use bevy::camera::{Camera, Camera3d};
use bevy::ecs::query::With;
use nvengine_loop::RunningGame;
use nvengine_render::place::{Place, SourceId};
use nvengine_render::{CameraState, SceneStage, Sky};
use nvengine_render_wgpu::{Picture, adapter};
use nvengine_settings::{SettingValue, Settings};
use nvengine_testkit::MadeUpWorld;
use nvengine_ui::screens::settings::WHOLE;
use nvengine_ui_bevy::{Menus, OptionPreview};
use nvengine_wgpu_preview::views;
use on_the_page::{OnThePage, size};

const TESTS: &[(&str, fn())] = &[
    ("drawn::every_option_of_the_picture_has_a_view", have_views),
    ("drawn::the_first_options_change_their_previews", || {
        changes(0);
    }),
    ("drawn::the_next_options_change_their_previews", || {
        changes(1);
    }),
    ("drawn::the_last_options_change_their_previews", || {
        changes(2);
    }),
    ("drawn::the_preview_is_the_picture_of_the_game", same),
    ("drawn::nothing_stays_after_the_page_is_left", leaves),
    ("drawn::off_nothing", few),
    ("drawn::off_build", few),
    ("drawn::off_woods", few),
    ("drawn::off_full", few),
    ("drawn::off_cards", same),
    ("drawn::off_cards_build", same),
    (
        "drawn::one_picture_of_the_world_in_a_frame_and_none_without_an_option",
        one,
    ),
];

const LEFT_OUT: &str = "all_left_out_because_there_is_no_graphics_driver";

/// The screen of the tests that compare pixels. As small as the comparisons allow: a driver without a graphics card draws every
/// frame, and a quarter of the pixels of a screen is four times less to draw. What the comparisons count is a share of the
/// pixels, so they say the same at this size.
const SCREEN: [u32; 2] = [640, 360];

/// The screen of the tests that compare no pixels, only what is drawn and what is left. What they prove does not depend on the
/// size of the picture, so this is as small as a page that still has a place for the preview.
const SMALL: [u32; 2] = [320, 180];

/// In so many tests all options are tried.
const PARTS: usize = 3;

/// By how many steps of 255 a pixel has to differ until one sees it. Drivers round, and that is one or two.
const SEEN: u8 = 8;

/// How many pixels differ by so many steps.
fn differ(one: &Picture, other: &Picture, by: u8) -> usize {
    let is_other = |one: [u8; 4], other: [u8; 4]| {
        let steps = one
            .iter()
            .zip(other)
            .map(|(one, other)| one.abs_diff(other));
        steps.max().unwrap_or(0) >= by
    };
    let both = one.pixels().zip(other.pixels());
    both.filter(|((_, one), (_, other))| is_other(*one, *other))
        .count()
}

fn is_drawn(picture: &Picture) -> bool {
    let first = picture.pixels().next().map(|(_, colour)| colour);
    picture.pixels().any(|(_, colour)| Some(colour) != first)
}

/// Whoever adds an option of the picture reads here what to write.
fn have_views() {
    let page = OnThePage::new([64, 64], None);
    let options = page.options();
    assert!(options.len() > 15, "{options:?}");
    let missing = views::missing(options.iter().map(String::as_str));
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// Between its lowest and its highest value one sees what each option does: at least one of 100 pixels is clearly another one.
/// One part of [`PARTS`] in a test, because all together take long without a graphics card.
fn changes(part: usize) {
    tried(|options| {
        let of_a_part = options.len().div_ceil(PARTS);
        options
            .chunks(of_a_part)
            .nth(part)
            .unwrap_or_default()
            .into()
    });
}

/// Only for a trial: two of them, with their pictures.
fn few() {
    tried(|_| {
        vec![
            "graphics.grass-density".to_owned(),
            "sky.sun-size".to_owned(),
        ]
    });
}

fn tried(which: impl Fn(&[String]) -> Vec<String>) {
    let mut page = OnThePage::new(SCREEN, None);
    page.takes_no_times();
    page.uses("settings");
    let mut same = Vec::new();
    let options = page.options();
    let options = which(&options);
    for option in options {
        let [low, high] = page.ends(&option);
        page.makes_ready(&option);
        page.choose(&option, low);
        page.go_to(&option);
        page.tries(&option, high);
        page.settle();
        let [before, after] = page.both();
        assert!(
            is_drawn(&before) && is_drawn(&after),
            "{option} shows nothing"
        );
        let by = if views::view(&option).is_some_and(|view| view.is_faint) {
            1
        } else {
            SEEN
        };
        let (all, other) = (before.pixels().count(), differ(&before, &after, by));
        if std::env::args().any(|word| word.contains("off_")) {
            let (name, picture) = ("after", &after);
            let hex: String = picture
                .pixels()
                .flat_map(|(_, one)| [one[0], one[1], one[2]])
                .map(|n| format!("{n:02x}"))
                .collect();
            println!("TRIAL {option} {name} {}", picture.pixels().count());
            for line in hex.as_bytes().chunks(6000) {
                println!("PIXELS {}", std::str::from_utf8(line).unwrap());
            }
        }
        if other * 100 < all {
            same.push(format!("{option}: {other} of {all} pixels"));
        }
        page.puts_back(&option);
    }
    assert!(
        !std::env::args().any(|word| word.contains("off_")),
        "a trial shows its pictures, {same:?}"
    );
    assert!(
        same.is_empty(),
        "these change nothing that one sees: {same:?}"
    );
}

/// In a game the preview is what the player sees in the game with that value, to the last bit. On the whole screen it has as many
/// pixels too, so the two can be compared.
fn same() {
    let option = "graphics.sharpening";
    let mut page = OnThePage::in_a_game(SCREEN, None);
    page.choose(option, SettingValue::Integer(80));
    let strong = page.picture();
    page.choose(option, SettingValue::Integer(0));
    let none = page.picture();
    assert!(
        differ(&strong, &none, SEEN) * 900 > strong.pixels().count(),
        "the street has nothing to sharpen"
    );

    page.pauses();
    page.uses("settings");
    page.go_to(option);
    page.tries(option, SettingValue::Integer(80));
    page.presses(WHOLE);
    page.settle();
    let [before, after] = page.both();
    assert_eq!(size(&after), SCREEN);
    assert_eq!(differ_at_all(&before, &none), 0);
    assert_eq!(differ_at_all(&after, &strong), 0);

    // Beside the options it is a part of the same picture, and each of its pixels is one of the game.
    page.menus().0.back();
    page.settle();
    let [part, _] = page.both();
    let all: Vec<[u8; 4]> = none.pixels().map(|(_, colour)| colour).collect();
    let [wide, high] = size(&part);
    let first = [(SCREEN[0] - wide) / 2, (SCREEN[1] - high) / 2];
    // The middle of a picture with an odd number of pixels lies half a pixel beside that of the screen.
    let near = part.pixels().filter(|([x, y], colour)| {
        (0..3).any(|dy| {
            (0..3).any(|dx| {
                let at = [first[0] + x + dx, first[1] + y + dy].map(|side| side.saturating_sub(1));
                let there = all[(at[1] * SCREEN[0] + at[0]) as usize];
                there
                    .iter()
                    .zip(colour)
                    .all(|(one, other)| one.abs_diff(*other) <= 12)
            })
        })
    });
    let share = near.count() * 100 / (wide * high) as usize;
    assert!(
        share > 90,
        "{share} percent of the pixels are in the picture of the game"
    );
}

fn differ_at_all(one: &Picture, other: &Picture) -> usize {
    let both = one.pixels().zip(other.pixels());
    both.filter(|(one, other)| one != other).count()
}

/// Whoever tries a value and leaves has the game as it was: its picture, where it is seen from, and the value.
fn leaves() {
    let option = "graphics.style";
    let mut page = OnThePage::in_a_game(SMALL, None);
    page.takes_no_times();
    let before = page.picture();
    let seen_from = *page.app.world().resource::<CameraState>();
    page.pauses();
    page.uses("settings");
    page.go_to(option);
    page.tries(option, SettingValue::Text("enhanced".to_owned()));
    page.settle();
    let [_, tried] = page.both();
    assert!(is_drawn(&tried));
    let behind = page.behind().expect("the game stays behind the page");
    assert_eq!(differ_at_all(&before, &behind), 0);
    // The page is in a picture of the screen, so it would be seen below if it stayed.
    let without = Picture::of(&mut page.app);
    assert!(differ(&without, &page.picture(), SEEN) > 0);
    while page.app.world().resource::<Menus>().0.is_open() {
        page.menus().0.back();
        page.frame();
    }
    let world = page.app.world();
    assert!(!world.resource::<Settings>().is_chosen(option));
    assert_eq!(*world.resource::<CameraState>(), seen_from);
    let preview = world.resource::<OptionPreview>();
    assert!(!preview.is_open && preview.option.is_none());
    let after = page.picture();
    assert_eq!(differ_at_all(&before, &after), 0);
}

/// How many cameras draw the world now.
fn worlds(page: &mut OnThePage) -> usize {
    page.frame();
    let world = page.app.world_mut();
    let mut cameras = world.query_filtered::<&Camera, With<Camera3d>>();
    cameras
        .iter(world)
        .filter(|camera| camera.is_active)
        .count()
}

fn one() {
    let mut page = OnThePage::new(SMALL, None);
    let time = |page: &OnThePage| page.app.world().resource::<Place>().time;
    let time_before = time(&page);
    page.takes_no_times();
    page.uses("settings");
    page.go_to("graphics.style");
    for _ in 0..40 {
        assert!(worlds(&mut page) <= 1);
    }
    assert_eq!(worlds(&mut page), 1);
    // Back to the name of the page, which is no option, so nothing is drawn beside it.
    page.menus().0.back();
    for _ in 0..3 {
        page.frame();
    }
    let preview = page.app.world().resource::<OptionPreview>();
    assert!(preview.is_open && preview.option.is_none(), "{preview:?}");
    assert_eq!(worlds(&mut page), 0);

    // The light of a weather is there for the option that needs one. Then the sky is the one from before, or none without the real
    // one.
    let sky = |page: &OnThePage| page.app.world().resource::<Sky>().0.clone();
    page.go_to("graphics.natural-shading");
    page.settle();
    assert!(sky(&page).is_some_and(|sky| sky.is_of_weather));
    page.go_to("graphics.style");
    page.settle();
    assert!(sky(&page).is_some_and(|sky| !sky.is_of_weather));
    page.go_to("graphics.natural-shading");
    page.settle();
    page.choose("sky.real", SettingValue::Bool(false));
    for _ in 0..3 {
        page.frame();
    }
    assert!(sky(&page).is_none());
    page.puts_back("sky.real");
    page.menus().0.back();

    // The place that code made is there as long as the settings are, with its water, its lamps, its plants and its fire, and then it
    // is gone. It is gone too when a game begins while they are open, but not a lamp of that game, which writes each only when that
    // changes.
    let stands = |page: &OnThePage| {
        let world = page.app.world();
        let place = world.resource::<Place>();
        let is_there = world.contains_resource::<SceneStage>();
        let plants = [place.grasses.len(), place.trees.len()];
        let others = [place.waters.len(), place.emitters.len()];
        (is_there, plants, others, place.lamps.len())
    };
    for begins in [false, true] {
        page.go_to("graphics.bloom");
        page.settle();
        let (is_there, plants, others, lamps) = stands(&page);
        let is_all_there = plants
            .iter()
            .chain(&others)
            .chain([&lamps])
            .all(|all| *all > 0);
        assert!(is_there && is_all_there, "{plants:?}, {others:?}, {lamps}");
        assert_ne!(time(&page), time_before);
        if begins {
            let game = MadeUpWorld::with_all().start();
            page.app.insert_resource(RunningGame::new(game));
            let mut place = page.app.world_mut().resource_mut::<Place>();
            let (ours, lamp) = place.lamps.pop_first().unwrap();
            place.lamps.insert(SourceId { number: 99, ..ours }, lamp);
        }
        while !begins && page.app.world().resource::<OptionPreview>().is_open {
            page.menus().0.back();
            page.frame();
        }
        for _ in 0..3 {
            page.frame();
        }
        let left = (false, [0; 2], [0; 2], usize::from(begins));
        assert_eq!(stands(&page), left, "a game begins: {begins}");
        // The time of a game that began goes on from its own beginning.
        let time = time(&page);
        let is_its_own = begins && time < Duration::from_secs(5);
        assert!(
            time == time_before || is_its_own,
            "a game begins: {begins}, {time:?}"
        );
        if !begins {
            page.uses("settings");
        }
    }
}

/// The part of the interface of Rust's test programs that a test runner uses.
fn main() -> ExitCode {
    let tests = if adapter().is_some() { TESTS } else { &[] };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let has = |word: &str| words.iter().any(|one| one == word);
    if has("--list") {
        // None is one that has to be asked for.
        if !has("--ignored") {
            for (name, _) in tests {
                println!("{name}: test");
            }
            if tests.is_empty() {
                println!("{LEFT_OUT}: test");
            }
        }
        return ExitCode::SUCCESS;
    }
    let wanted = words.iter().find(|word| !word.starts_with('-'));
    let is_wanted = |name: &str| {
        wanted.is_none_or(|wanted| {
            if has("--exact") {
                name == wanted
            } else {
                name.contains(wanted.as_str())
            }
        })
    };
    for (name, test) in tests.iter().filter(|(name, _)| is_wanted(name)) {
        test();
        println!("test {name} ... ok");
    }
    ExitCode::SUCCESS
}
