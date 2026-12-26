// SPDX-License-Identifier: GPL-3.0-only

//! Shows a film: the opening of the engine, or a slide film of your own. No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-video --example films`. [`HELP`] has the words that can follow
//! after `--`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use bevy::a11y::AccessibilityPlugin;
use bevy::app::{App, AppExit, Update};
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::message::{MessageReader, MessageWriter, Messages};
use bevy::ecs::query::With;
use bevy::input::ButtonState;
use bevy::input::mouse::{MouseButton, MouseButtonInput};
use bevy::time::TimeUpdateStrategy;
use bevy::ui::IsDefaultUiCamera;
use bevy::window::Window;
use bevy::winit::WinitPlugin;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_audio::AudioPlugins;
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins, adapter};
use nvengine_ui::PlayerId;
use nvengine_ui_bevy::UiPlugins;
use nvengine_video::names::OPENING;
use nvengine_video::{FilmEnd, FilmOver, FilmRequest, Films, Folders, VideoPlugins};

const HELP: &str = "\
Without words: a window with the opening of the engine.
<file>                 a slide film of your own
--pictures <folder>    three pictures of the opening, 1600 by 900, instead of a window";

/// The moments of the opening that `--pictures` writes, in seconds. At the last one the player pressed once.
const MOMENTS: [f32; 3] = [4.0, 11.6, 25.0];

const SIZE: [u32; 2] = [1600, 900];

fn main() -> ExitCode {
    let words: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let Some(adapter) = adapter() else {
        eprintln!(
            "There is nothing to draw with: no graphics driver for Vulkan, DirectX 12 or Metal was found."
        );
        return ExitCode::FAILURE;
    };
    println!("Drawing with {adapter}.");
    match &*words {
        [] => window(None),
        [word, folder] if word == Path::new("--pictures") => match pictures(folder) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("A picture was not written: {error}");
                ExitCode::FAILURE
            }
        },
        [file] if !file.starts_with("--") => window(Some(file)),
        _ => {
            eprintln!("{HELP}");
            ExitCode::FAILURE
        }
    }
}

/// The engine with its films. A film of the player lies in the folder `mine`.
fn engine(target: Target, mine: Option<&Path>) -> App {
    let mut app = App::new();
    if matches!(target, Target::Window(_)) {
        app.add_plugins((AccessibilityPlugin, WinitPlugin::default()));
    }
    app.add_plugins((
        EnginePlugins,
        AssetPlugins,
        AudioPlugins,
        WgpuPlugins(target),
    ))
    .add_plugins(UiPlugins {
        player: PlayerId(0),
    })
    .add_plugins(VideoPlugins);
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let menus = here.with_file_name("nvengine-ui-bevy");
    let mut folders = Folders::default()
        .with("films", here.join("films"))
        .with("pictures", menus.join("assets").join("pictures"));
    let mut path = OPENING.to_owned();
    if let Some(file) = mine {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        path = format!("mine/{name}");
        folders = folders.with("mine", file.parent().unwrap_or(Path::new("")));
    }
    let mut films = app.world_mut().resource_mut::<Films>();
    films.use_files(folders);
    films.play(FilmRequest::new(path));
    app
}

fn window(mine: Option<&Path>) -> ExitCode {
    println!(
        "Two presses of Escape, Enter, the space bar or the left button of the mouse end the film."
    );
    if !cfg!(feature = "device") {
        println!("Nothing is heard. For the sound, start it with `--features device`.");
    }
    let window = Window {
        title: "A film of the engine".to_owned(),
        ..Window::default()
    };
    let mut app = engine(Target::Window(Box::new(window)), mine);
    app.add_systems(Update, closes);
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

/// Ends the program after the film.
fn closes(mut over: MessageReader<'_, '_, FilmOver>, mut exit: MessageWriter<'_, AppExit>) {
    for over in over.read() {
        let said = match &over.end {
            FilmEnd::Whole | FilmEnd::Ended => None,
            FilmEnd::Damaged(why) => Some(format!("Something of the film was left out: {why}")),
            FilmEnd::Refused(why) => Some(format!("The film cannot be shown: {why}")),
        };
        if let Some(said) = &said {
            eprintln!("{said}");
        }
        exit.write(said.map_or(AppExit::Success, |_| AppExit::error()));
    }
}

/// Writes pictures of the opening, for whoever has no screen.
fn pictures(folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let [width, height] = SIZE;
    let mut app = engine(Target::Memory { width, height }, None);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        40,
    )));
    app.finish();
    app.cleanup();
    app.update();
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras.single(app.world());
    let camera = camera.expect("the engine has one camera");
    // It draws into memory and to no window, so Bevy has to be told.
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
    for (moment, number) in MOMENTS.into_iter().zip(1..) {
        let moment = Duration::from_secs_f32(moment);
        while app
            .world()
            .resource::<Films>()
            .now()
            .is_some_and(|now| now < moment)
        {
            app.update();
            std::thread::sleep(Duration::from_millis(1));
        }
        if number == MOMENTS.len() {
            press(&mut app);
        }
        let picture = Picture::of(&mut app);
        let mut file = format!("P6 {width} {height} 255\n").into_bytes();
        for (_, [red, green, blue, _]) in picture.pixels() {
            file.extend([red, green, blue]);
        }
        let path = folder.join(format!("{number}.ppm"));
        std::fs::write(&path, file)?;
        println!("{}", path.display());
    }
    Ok(())
}

/// Presses the mouse, and gives the hint the time to be drawn.
fn press(app: &mut App) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        let mut presses = app.world_mut().resource_mut::<Messages<MouseButtonInput>>();
        presses.write(MouseButtonInput {
            button: MouseButton::Left,
            state,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        app.update();
    }
}
