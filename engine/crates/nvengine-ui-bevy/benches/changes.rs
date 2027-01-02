// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of a menu that opens, changes and closes: `cargo bench -p nvengine-ui-bevy --bench changes` in `engine/`.
//!
//! Three menus that the player knows: the saves of a character, the page of the settings, and a made-up inventory with
//! 50, 200 and 800 things. Each one gives the frame in which the menu opens for the first time, the middle and the worst
//! of 50 frames in which a line comes in the middle of its list and of the 50 in which it goes again, and the frames in
//! which it closes and opens again. The program has no window: Bevy lays the boxes out without a graphics card, as in
//! `benches/arrangement.rs`. The numbers are of the machine that runs it, as an estimate; a slower one needs about
//! double. Not run in CI (`docs/testing.md`).

use std::time::{Duration, Instant};

use bevy::app::{App, TaskPoolPlugin};
use bevy::asset::AssetPlugin;
use bevy::camera::{Camera, Camera2d, CameraPlugin, ComputedCameraValues, RenderTargetInfo};
use bevy::image::ImagePlugin;
use bevy::math::UVec2;
use bevy::mesh::MeshPlugin;
use bevy::sprite::SpritePlugin;
use bevy::text::TextPlugin;
use bevy::time::TimeUpdateStrategy;
use bevy::transform::TransformPlugin;
use bevy::ui::{IsDefaultUiCamera, UiPlugin};
use bevy::window::{ExitCondition, WindowPlugin};
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_settings::{SettingValue, Settings, SettingsPlugins};
use nvengine_ui::looks::UNSAID;
use nvengine_ui::parts::{button, column, list};
use nvengine_ui::screens::load::{self, Character, Made, Save};
use nvengine_ui::screens::start::{LastSave, SavedAt};
use nvengine_ui::{MenuId, Owner, PlayerId, Texts, UiAction, UiModel, UiRequest, When};
use nvengine_ui_bevy::{
    CLEAR_COLOURS, DrawMenusPlugin, Menus, MenusPlugin, OptionPreview, settings_page,
};

const PLAYER: PlayerId = PlayerId(0);
/// How many frames of a change are measured.
const TRIES: usize = 50;
/// How many saves the character has.
const SAVES: usize = 200;

/// The engine with its menus and a screen, and nothing that draws the picture.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins))
        .add_plugins((
            TaskPoolPlugin::default(),
            TransformPlugin,
            WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..WindowPlugin::default()
            },
            AssetPlugin::default(),
            ImagePlugin::default(),
            MeshPlugin,
            CameraPlugin,
            SpritePlugin,
            TextPlugin,
            UiPlugin,
        ))
        .add_plugins((MenusPlugin { player: PLAYER }, DrawMenusPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            16,
        )));
    app.finish();
    app.cleanup();
    let computed = ComputedCameraValues {
        target_info: Some(RenderTargetInfo {
            physical_size: UVec2::new(1920, 1080),
            scale_factor: 1.0,
        }),
        ..ComputedCameraValues::default()
    };
    let camera = Camera {
        computed,
        ..Camera::default()
    };
    app.world_mut().spawn((Camera2d, camera, IsDefaultUiCamera));
    app.update();
    app
}

fn ask(app: &mut App, request: UiRequest) {
    let mut menus = app.world_mut().resource_mut::<Menus>();
    menus
        .0
        .handle(&Owner::Engine, request)
        .expect("it is a menu");
}

fn frame(app: &mut App) -> Duration {
    let start = Instant::now();
    app.update();
    start.elapsed()
}

/// Writes a frame that came once, and the middle and the worst of many.
fn report(what: &str, once: Option<Duration>, times: &[Duration]) {
    let mut sorted = times.to_owned();
    sorted.sort();
    let of = |time: Option<Duration>| {
        time.map_or_else(
            || "           -".to_owned(),
            |time| format!("{:9.2} ms", time.as_secs_f64() * 1e3),
        )
    };
    let middle = of(sorted.get(sorted.len() / 2).copied());
    let worst = of(sorted.last().copied());
    println!(
        "{what:<36} once {:>12} middle {:>12} worst {worst:>12} of {:>2}",
        of(once),
        middle,
        sorted.len()
    );
}

/// Measures a menu: the frame in which it opens, then [`TRIES`] times the frame in which `come` changes it and the one
/// in which `go` undoes it again, and the frames in which it closes and opens again. A change that makes a line come
/// and one that makes it go do not cost the same, so they are written apart.
fn measure(
    name: &str,
    id: &MenuId,
    comes: &str,
    mut come: impl FnMut(&mut App),
    goes: &str,
    mut go: impl FnMut(&mut App),
    mut open: impl FnMut(&mut App),
) {
    let mut app = app();
    println!("\n{name}");
    open(&mut app);
    report("it opens", Some(frame(&mut app)), &[]);
    let (mut frames_of_coming, mut frames_of_going) = (Vec::new(), Vec::new());
    for _ in 0..TRIES {
        come(&mut app);
        frames_of_coming.push(frame(&mut app));
        go(&mut app);
        frames_of_going.push(frame(&mut app));
    }
    report(comes, None, &frames_of_coming);
    report(goes, None, &frames_of_going);
    ask(&mut app, UiRequest::Close(id.clone()));
    let close = frame(&mut app);
    open(&mut app);
    report(
        "it closes, and opens again",
        Some(close),
        &[frame(&mut app)],
    );
}

/// What the menus say, in the language of the player.
fn texts(app: &App) -> &Texts {
    app.world().resource::<Menus>().0.texts()
}

/// A character with this many saves, with one more in the middle of the list when it changed.
fn character(count: usize, changed: bool) -> Character {
    let mut saves = (0..count).map(save).collect::<Vec<_>>();
    if changed {
        saves.insert(count / 2, save(count));
    }
    Character {
        key: "one".to_owned(),
        name: "One".to_owned(),
        saves,
        ..Character::default()
    }
}

fn save(at: usize) -> Save {
    Save {
        key: format!("save {at}"),
        title: format!("Save {at}"),
        made: Made::ByHand(u32::try_from(at).expect("it is small") + 1),
        about: LastSave {
            name: String::new(),
            picture: None,
            place: "A place".to_owned(),
            when: Some(When {
                year: 2281,
                month: 6,
                day: 1,
                weekday: None,
                hour: 12,
                minute: 0,
            }),
            moon: None,
            level: Some(u32::try_from(at % 30).expect("it is small") + 1),
            played: Some(Duration::from_secs(3600)),
            saved: Some(SavedAt {
                days_ago: u32::try_from(at % 30).expect("it is small"),
                clock: [12, 0],
            }),
        },
        ..Save::default()
    }
}

/// The saves of the character, with one more in the middle of the list when it changed.
fn saves_menu(app: &App, changed: bool) -> UiModel {
    let character = character(SAVES, changed);
    load::saves(texts(app), &character)
}

/// A made-up inventory with this many things, with one more in the middle of the list when it changed.
fn inventory(count: usize, changed: bool) -> UiModel {
    let mut things = (0..count)
        .map(|at| {
            let name = format!("Thing {at}");
            button(&format!("thing {at}"), &name, UiAction::new("take"))
        })
        .collect::<Vec<_>>();
    if changed {
        things.insert(count / 2, button("added", "Added", UiAction::new("take")));
    }
    UiModel::new("inventory", column("all", [list("things", things)]))
}

/// The page of the settings as it is now. The game is not running, so every setting is there to be changed.
fn settings_menu(app: &mut App) -> UiModel {
    let world = app.world_mut();
    let texts = world.resource::<Menus>().0.texts();
    let (settings, preview) = (
        world.resource::<Settings>(),
        world.resource::<OptionPreview>(),
    );
    settings_page::menu(settings, texts, UNSAID, None, false, None, preview)
}

/// Turns the switch of the colours. This page has no list: what changes is a switch and the colours with it, and the
/// rows say what such a change costs.
fn switch_colours(app: &mut App, on: bool) {
    let mut settings = app.world_mut().resource_mut::<Settings>();
    settings
        .set(CLEAR_COLOURS.name(), SettingValue::Bool(on))
        .expect("it is one of the values");
}

fn main() {
    measure(
        &format!("The saves of a character ({SAVES} of them)"),
        &load::id_of_saves(),
        "a save comes in the middle",
        |app| {
            let menu = saves_menu(app, true);
            ask(app, UiRequest::Open(PLAYER, menu));
        },
        "the save goes again",
        |app| {
            let menu = saves_menu(app, false);
            ask(app, UiRequest::Open(PLAYER, menu));
        },
        |app| {
            let menu = saves_menu(app, false);
            ask(app, UiRequest::Open(PLAYER, menu));
        },
    );
    measure(
        "The settings (a switch changes, and the colours with it; no list changes)",
        &nvengine_ui::screens::settings::id(),
        "the switch is on",
        |app| switch_colours(app, true),
        "the switch is off",
        |app| switch_colours(app, false),
        |app| {
            let menu = settings_menu(app);
            ask(app, UiRequest::Open(PLAYER, menu));
        },
    );
    for things in [50, 200, 800] {
        measure(
            &format!("An inventory of {things} things"),
            &"inventory".into(),
            "a line comes in the middle",
            |app| {
                let menu = inventory(things, true);
                ask(app, UiRequest::Open(PLAYER, menu));
            },
            "the line goes again",
            |app| {
                let menu = inventory(things, false);
                ask(app, UiRequest::Open(PLAYER, menu));
            },
            |app| {
                let menu = inventory(things, false);
                ask(app, UiRequest::Open(PLAYER, menu));
            },
        );
    }
}
