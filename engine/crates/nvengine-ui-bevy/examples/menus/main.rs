// SPDX-License-Identifier: GPL-3.0-only

//! Shows the menus: the pause menu and the settings page of the engine, and a menu of a made-up mod. No
//! game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-ui-bevy --example menus`. With
//! `-- --pictures <folder>` it opens no window and writes a picture of each menu.

mod bells;
mod pictures;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bevy::a11y::AccessibilityPlugin;
use bevy::app::{App, AppExit, Startup};
use bevy::ecs::system::ResMut;
use bevy::window::Window;
use bevy::winit::WinitPlugin;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_render_wgpu::{Target, WgpuPlugins, adapter};
use nvengine_settings::{SettingsFile, use_file};
use nvengine_ui::PlayerId;
use nvengine_ui_bevy::{Menus, UiPlugins, open_pause};

fn main() -> ExitCode {
    let Some(adapter) = adapter() else {
        eprintln!(
            "There is nothing to draw with: no graphics driver for Vulkan, DirectX 12 or Metal was found."
        );
        return ExitCode::FAILURE;
    };
    println!("Drawing with {adapter}.");
    let words: Vec<_> = std::env::args_os().skip(1).collect();
    match &words[..] {
        [] => window(),
        [word, folder] if word == "--pictures" => pictures::write(Path::new(folder)),
        _ => {
            eprintln!("It takes nothing, or `--pictures <folder>`.");
            ExitCode::FAILURE
        }
    }
}

/// An app with the engine, its menus and the mod, which keeps the settings in this folder.
fn app(target: Target, settings: &Path) -> App {
    let mut app = App::new();
    if matches!(target, Target::Window(_)) {
        app.add_plugins((AccessibilityPlugin, WinitPlugin::default()));
        #[cfg(feature = "controller")]
        app.add_plugins(bevy::gilrs::GilrsPlugin);
    }
    app.add_plugins((EnginePlugins, AssetPlugins, WgpuPlugins(target)))
        .add_plugins(UiPlugins {
            player: PlayerId(0),
        });
    use_file(&mut app, SettingsFile::new(settings));
    bells::add(&mut app);
    app
}

fn window() -> ExitCode {
    let folder: PathBuf = std::env::temp_dir().join("nvengine-menus-example");
    if let Err(error) = std::fs::create_dir_all(&folder) {
        eprintln!("The folder {} cannot be made: {error}", folder.display());
        return ExitCode::FAILURE;
    }
    println!(
        "Use the arrows, Enter and Escape, the mouse{}. What you choose is kept in {}.",
        if cfg!(feature = "controller") {
            ", or a controller"
        } else {
            ". For a controller, start it with `--features controller`"
        },
        folder.display()
    );
    let window = Window {
        title: "The menus of the engine".to_owned(),
        ..Window::default()
    };
    let mut app = app(Target::Window(Box::new(window)), &folder);
    app.add_systems(Startup, |mut menus: ResMut<'_, Menus>| {
        open_pause(&mut menus);
    });
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
