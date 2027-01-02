// SPDX-License-Identifier: GPL-3.0-only

//! The screen without an ownership check in a picture: the reason, the commands and the way out are seen, in the colour of
//! the game that the plan names.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test, whose name says that
//! everything is left out.

use std::process::ExitCode;

use bevy::app::App;
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ui::IsDefaultUiCamera;
use nvengine::screen;
use nvengine_render_wgpu::{Picture, Target, adapter};
use nvengine_ui::{DisplayColour, GameLook, Theme};
use nvengine_ui_bevy::{Menus, Playing};
use nvplay_contract::game::Game;
use nvplay_contract::plan::LaunchPlan;
use nvplay_ownership::{Invalid, Refused};
#[cfg(target_os = "linux")]
use {
    nvdata_testkit::TempDir,
    nvplay_contract::events::{Event, parse_line},
    nvplay_contract::invoke::Invocation,
    nvplay_contract::protocol::ExitCode as Code,
};

type Test = (&'static str, fn());

const DRAWN: Test = (
    "drawn::the_reason_is_in_the_picture_in_both_looks",
    all_steps,
);
const LEFT_OUT: Test = ("all_left_out_because_there_is_no_graphics_driver", say_why);

fn say_why() {
    println!("no graphics driver was found, so nothing was drawn and nothing was checked");
}

/// The part of the interface of Rust's test programs that a test runner uses.
fn main() -> ExitCode {
    let (name, test) = adapter().map_or(LEFT_OUT, |_| DRAWN);
    let words: Vec<String> = std::env::args().skip(1).collect();
    let has = |word: &str| words.iter().any(|one| one == word);
    if has("--list") {
        // It is not one that has to be asked for.
        if !has("--ignored") {
            println!("{name}: test");
        }
        return ExitCode::SUCCESS;
    }
    let mut names = words
        .iter()
        .filter(|word| !word.starts_with('-'))
        .peekable();
    if names.peek().is_none() || names.any(|one| name.contains(one.as_str())) {
        test();
    }
    ExitCode::SUCCESS
}

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

fn all_steps() {
    println!("drawing with {}", adapter().unwrap());
    for game in [Game::NewVegas, Game::Fallout3] {
        println!("{game:?}");
        let plan = LaunchPlan {
            games: vec![game],
            ..LaunchPlan::default()
        };
        let refused = Refused::Invalid(Invalid::NoRecord);
        let (width, height) = (WIDTH, HEIGHT);
        let mut app = screen::app(&plan, &refused, Some(Target::Memory { width, height }));
        let picture = drawn(&mut app);
        for part in ["head", "commands", "foot", "leave"] {
            let (place, theme) = place_of(&app, part);
            let colour = if part == "leave" {
                theme.bright
            } else {
                theme.letters
            };
            let letters = picture.pixels().filter(|(at, pixel)| {
                let near = |(one, other): (u8, u8)| one.abs_diff(other) <= 3;
                is_in(*at, place) && pixel.iter().copied().zip(colour.0).take(3).all(near)
            });
            let letters = letters.count();
            assert!(letters > 30, "{letters} of `{part}`");
        }
        // What is behind the words has the colour of the look too.
        let mut pixels = picture.pixels();
        let at = [WIDTH - 40, HEIGHT / 3];
        let [red, green, blue, _] = pixels.find(|(place, _)| *place == at).unwrap().1;
        assert!(red.max(green) > blue, "{red} {green} {blue}");
        assert_eq!(red > green, game == Game::NewVegas, "{red} {green} {blue}");
    }
    #[cfg(target_os = "linux")]
    a_window_that_cannot_open_changes_no_answer();
}

/// There is a driver here, so only the display is missing, and Bevy stops at that.
#[cfg(target_os = "linux")]
fn a_window_that_cannot_open_changes_no_answer() {
    println!("a display that is not there");
    let folder = TempDir::new("engine-no-display");
    let path = |name: &str| folder.path().join(name).to_str().unwrap().to_owned();
    std::fs::create_dir(path("Data")).unwrap();
    let document = LaunchPlan {
        data_folders: vec![path("Data")],
        saves_folder: path("Saves"),
        overwrite_folder: path("Overwrite"),
        ownership_record: path("record.json"),
        ..LaunchPlan::default()
    };
    std::fs::write(path("plan.json"), document.sealed().to_json()).unwrap();
    let play = Invocation::Play {
        plan: path("plan.json").into(),
        stop_file: None,
    };
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_nvengine"))
        .args(play.args())
        .env("NVMOD_STATE_DIR", folder.path())
        .env_remove(screen::NO_WINDOW)
        .env("DISPLAY", ":4242")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .unwrap();
    let exit_code = Code::NotOwned.code();
    let said = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit_code.into()), "{said}");
    let last = parse_line(said.lines().last().unwrap()).unwrap();
    assert_eq!(last, Some(Event::Finished { exit_code }));
    let log = String::from_utf8(output.stderr).unwrap();
    assert!(
        log.contains("the window with the reason could not be shown"),
        "{log}"
    );
}

/// The picture, when every part has come to its place.
fn drawn(app: &mut App) -> Picture {
    app.finish();
    app.cleanup();
    app.update();
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras.single(app.world()).unwrap();
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
    for _ in 0..4 {
        app.update();
    }
    Picture::of(app)
}

/// Where a part stands in the picture, as the arrangement says: the left, upper, right and lower end. And its colours.
fn place_of(app: &App, part: &str) -> ([u32; 4], Theme) {
    let menus = &app.world().resource::<Menus>().0;
    let arrangement = menus.shown().unwrap().arrangement;
    let arrangement = arrangement.expect("the look has places");
    let placed = &arrangement.placed[&part.into()];
    let game = app.world().resource::<Playing>().game;
    let theme = GameLook::from(game).theme(DisplayColour::OfTheLook, false);
    let theme = theme.written(&placed.letters.expect("it has letters of its own"));
    let unit = f32::from(u16::try_from(HEIGHT).unwrap()) / arrangement.units[1];
    let rect = placed.rect;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is a place in the picture"
    )]
    let ends =
        [rect.left, rect.top, rect.right(), rect.bottom()].map(|end| (end * unit).round() as u32);
    (ends, theme)
}

fn is_in([x, y]: [u32; 2], [left, top, right, bottom]: [u32; 4]) -> bool {
    (left..=right).contains(&x) && (top..=bottom).contains(&y)
}
