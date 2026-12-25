// SPDX-License-Identifier: GPL-3.0-only

//! The menus of the engine in a picture: a menu lies over the world, the part with the focus is seen as
//! that, and letters are there.
//!
//! Joins `nvengine-ui`, the engine with every plugin group, and `nvengine-render-wgpu`. The unit tests
//! compare where the parts are; only a picture shows that anything is seen of them.
//!
//! It is one test with steps on one app, because most of its time goes to the shaders. A colour is
//! known by what the theme says, with room for how a driver rounds, and no test asks for one pixel.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test,
//! whose name says that everything is left out.

use std::process::ExitCode;

use bevy::app::App;
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ui::IsDefaultUiCamera;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins, adapter};
use nvengine_settings::{SettingValue, Settings};
use nvengine_ui::{Colour, Direction, PlayerId, Theme};
use nvengine_ui_bevy::{CLEAR_COLOURS, Menus, SIZE, UiPlugins, open_pause};

type Test = (&'static str, fn());

const DRAWN: Test = ("the_menus_are_in_the_picture", all_steps);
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

fn all_steps() {
    println!("drawing with {}", adapter().unwrap());
    let mut app = App::new();
    let (width, height) = (640, 480);
    app.add_plugins((EnginePlugins, AssetPlugins))
        .add_plugins(WgpuPlugins(Target::Memory { width, height }))
        .add_plugins(UiPlugins {
            player: PlayerId(0),
        });
    app.finish();
    app.cleanup();
    app.update();
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras.single(app.world()).unwrap();
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
    let theme = Theme::CALM;

    println!("without a menu there is only the world");
    let world = seen(&mut app);
    assert_eq!(colour_of(&world, [320, 5]), colour_of(&world, [320, 240]));
    assert_eq!(count(&world, theme.accent), 0);

    println!("the pause menu lies over it, with the focus on the first button");
    open_pause(&mut app.world_mut().resource_mut::<Menus>());
    let first = seen(&mut app);
    // The veil makes the world darker.
    let light = |picture: &Picture| {
        let [red, green, blue, _] = colour_of(picture, [5, 5]);
        u32::from(red) + u32::from(green) + u32::from(blue)
    };
    assert!(light(&first) < light(&world));
    let line = around(&first, theme.accent).expect("the focus has a line around it");
    let [left, top, right, bottom] = line;
    assert!(right - left > 150 && bottom - top > 20, "{line:?}");
    assert!(count(&first, theme.focus) > 2_000);
    let letters = count(&first, theme.letters);
    assert!(letters > 200, "{letters}");

    println!("the focus goes down");
    let mut menus = app.world_mut().resource_mut::<Menus>();
    menus.0.navigate(Direction::Down);
    let below = around(&seen(&mut app), theme.accent).unwrap();
    assert!(below[1] > bottom, "{below:?} under {line:?}");
    assert_eq!([below[0], below[2]], [left, right]);

    println!("the player makes the menus larger");
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let size = SettingValue::Integer(150);
    settings.set(SIZE.name(), size).unwrap();
    let large = seen(&mut app);
    let more = count(&large, theme.letters);
    assert!(more > letters * 3 / 2, "{more} letters after {letters}");

    println!("the player wants clear colours");
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let on = SettingValue::Bool(true);
    settings.set(CLEAR_COLOURS.name(), on).unwrap();
    let clear = seen(&mut app);
    assert_eq!(count(&clear, theme.accent), 0);
    assert!(count(&clear, Theme::CLEAR.accent) > 100);

    println!("the menu closes");
    app.world_mut().resource_mut::<Menus>().0.back();
    assert_eq!(seen(&mut app), world);
}

/// What the app shows when every part has come to its place.
fn seen(app: &mut App) -> Picture {
    for _ in 0..4 {
        app.update();
    }
    Picture::of(app)
}

fn colour_of(picture: &Picture, at: [u32; 2]) -> [u8; 4] {
    let mut pixels = picture.pixels();
    pixels.find(|(place, _)| *place == at).unwrap().1
}

/// The places with this colour.
fn places(picture: &Picture, colour: Colour) -> impl Iterator<Item = [u32; 2]> {
    let near = move |pixel: [u8; 4]| {
        let pairs = pixel.into_iter().zip(colour.0).take(3);
        pairs
            .into_iter()
            .all(|(one, other)| one.abs_diff(other) <= 3)
    };
    let pixels = picture.pixels().filter(move |(_, pixel)| near(*pixel));
    pixels.map(|(place, _)| place)
}

fn count(picture: &Picture, colour: Colour) -> usize {
    places(picture, colour).count()
}

/// The left, the upper, the right and the lower end of everything with this colour.
fn around(picture: &Picture, colour: Colour) -> Option<[u32; 4]> {
    places(picture, colour).fold(None, |around, [x, y]| {
        let [left, top, right, bottom] = around.unwrap_or([x, y, x, y]);
        Some([left.min(x), top.min(y), right.max(x), bottom.max(y)])
    })
}
