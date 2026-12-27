// SPDX-License-Identifier: GPL-3.0-only

//! What turns on the loading screen, in a picture: each of them is drawn in the look of both games, moves with the time of the
//! screen alone, and stands still with less motion.
//!
//! Joins `nvengine-ui`, the engine with its settings and `nvengine-render-wgpu`. How each one moves has unit tests; only a picture
//! shows that its shader is one, and that anything is seen of it.
//!
//! It is one test with steps on one app, because most of its time goes to the shaders. A machine without a graphics driver has
//! nothing to draw with. This program then has another test, whose name says that everything is left out.

use std::process::ExitCode;
use std::time::Duration;

use bevy::app::App;
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::IsDefaultUiCamera;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins, adapter};
use nvengine_settings::{SettingValue, Settings};
use nvengine_ui::screens::loading::Loading;
use nvengine_ui::screens::loading::spinner::Spinner;
use nvengine_ui::{Game, PlayerId};
use nvengine_ui_bevy::{LESS_MOTION, Menus, Playing, UiPlugins, show_loading};

type Test = (&'static str, fn());

const DRAWN: Test = ("every_spinner_is_drawn_and_turns", all_steps);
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
    let names = words.iter().filter(|word| !word.starts_with('-'));
    let mut names = names.peekable();
    if names.peek().is_none() || names.any(|one| name.contains(one.as_str())) {
        test();
    }
    ExitCode::SUCCESS
}

const WIDTH: u32 = 960;
const HEIGHT: u32 = 540;
/// Where it stands: at the right, over the end of the line.
const WITHIN: [u32; 4] = [WIDTH - 190, HEIGHT - 200, WIDTH - 20, HEIGHT - 45];

fn all_steps() {
    println!("drawing with {}", adapter().unwrap());
    let mut app = App::new();
    let (width, height) = (WIDTH, HEIGHT);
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
    for played in [Game::NewVegas, Game::Fallout3] {
        app.world_mut().resource_mut::<Playing>().game = played;
        time(&mut app, 0);
        load(&mut app, None);
        frames(&mut app, 3);
        let without = Picture::of(&mut app);
        for (word, spinner) in Spinner::ALL {
            println!("the {word} while a place of {played:?} is loaded");
            it_turns(&mut app, spinner, &without);
        }
    }
    println!("without a time nothing moves");
    time(&mut app, 0);
    frames(&mut app, 2);
    let before = Picture::of(&mut app);
    frames(&mut app, 2);
    assert_eq!(others(&before, &Picture::of(&mut app), 0), 0);

    println!("with less motion the wheel stands still");
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let less = SettingValue::Bool(true);
    settings.set(LESS_MOTION.name(), less).unwrap();
    load(&mut app, Some(Spinner::Wheel));
    time(&mut app, 40);
    frames(&mut app, 4);
    let before = Picture::of(&mut app);
    frames(&mut app, 4);
    let moved = others(&before, &Picture::of(&mut app), 60);
    assert!(moved < 60, "{moved} moved");
}

fn it_turns(app: &mut App, spinner: Spinner, without: &Picture) {
    time(app, 0);
    load(app, Some(spinner));
    // Its shader is made beside the frames.
    let is_there = |picture: &Picture| others(without, picture, 8) > 900;
    let mut there = Picture::of(app);
    for _ in 0..600 {
        if is_there(&there) {
            break;
        }
        std::thread::sleep(Duration::from_millis(3));
        frames(app, 1);
        there = Picture::of(app);
    }
    assert!(is_there(&there), "nothing of it is seen");
    time(app, 40);
    frames(app, 2);
    let moved = others(&there, &Picture::of(app), 8);
    assert!(moved > 15, "{moved} moved");
}

/// The loading screen is on the screen, with this one.
fn load(app: &mut App, spinner: Option<Spinner>) {
    let loading = Loading {
        place: "The dry road".to_owned(),
        spinner,
        share: 0.5,
        ..Loading::default()
    };
    show_loading(&mut app.world_mut().resource_mut::<Menus>(), &loading);
}

/// Each frame takes so many milliseconds from now on, however long it takes.
fn time(app: &mut App, millis: u64) {
    let step = Duration::from_millis(millis);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
}

fn frames(app: &mut App, so_many: usize) {
    (0..so_many).for_each(|_| app.update());
}

/// How many pixels where it stands are further from each other than that.
fn others(one: &Picture, two: &Picture, far: u8) -> usize {
    let [left, top, right, bottom] = WITHIN;
    let is_in = |[x, y]: [u32; 2]| (left..right).contains(&x) && (top..bottom).contains(&y);
    let pairs = one.pixels().zip(two.pixels());
    let pairs = pairs.filter(|((at, one), (_, two))| {
        is_in(*at)
            && one
                .iter()
                .zip(two)
                .any(|(one, two)| one.abs_diff(*two) > far)
    });
    pairs.count()
}
