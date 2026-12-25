// SPDX-License-Identifier: GPL-3.0-only

//! Pictures of the menus in files, for whoever has no screen.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use bevy::app::App;
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ui::IsDefaultUiCamera;
use nvengine_render_wgpu::{Picture, Target};
use nvengine_ui::{Device, Direction, UiRequest};
use nvengine_ui_bevy::{Menus, open_pause};

use crate::bells::{self, Bells};

const WIDTH: u32 = 1600;
const HEIGHT: u32 = 900;

/// Something that a player does, and the name of the picture that is taken then.
type Step = (fn(&mut Menus), Option<&'static str>);

/// Writes a picture of each menu into this folder.
pub fn write(folder: &Path) -> ExitCode {
    let settings = std::env::temp_dir().join("nvengine-menus-pictures");
    let (width, height) = (WIDTH, HEIGHT);
    let mut app = crate::app(Target::Memory { width, height }, &settings);
    app.finish();
    app.cleanup();
    app.update();
    // The camera draws into memory and to no window, so Bevy has to be told that it is the one.
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras
        .single(app.world())
        .expect("the engine has one camera");
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);

    // What a step opens is there from the next frame on. So the way to a picture can be longer than one.
    let steps: [Step; 7] = [
        (open_pause, Some("pause.ppm")),
        (choose_settings, None),
        (down, Some("settings.ppm")),
        (last_page, Some("keys.ppm")),
        (bells_alone, None),
        (down, Some("bells.ppm")),
        (write_a_name, Some("keyboard.ppm")),
    ];
    for (step, name) in steps {
        step(&mut app.world_mut().resource_mut::<Menus>());
        // The first frame puts the parts in their places, and what follows from those is in the later ones.
        for _ in 0..4 {
            app.update();
        }
        let Some(name) = name else { continue };
        if let Err(error) = save(&mut app, &folder.join(name)) {
            eprintln!("A picture was not written: {error}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn down(menus: &mut Menus) {
    menus.0.navigate(Direction::Down);
}

/// Opens the settings page from the pause menu.
fn choose_settings(menus: &mut Menus) {
    down(menus);
    menus.0.activate();
}

/// Turns to the last page, and goes some way down on it.
fn last_page(menus: &mut Menus) {
    for _ in 0..9 {
        menus.0.turn(true);
    }
    for _ in 0..7 {
        down(menus);
    }
}

/// Closes everything, and opens the menu of the mod.
fn bells_alone(menus: &mut Menus) {
    while menus.0.is_open() {
        menus.0.back();
    }
    menus.0.answers();
    let open = UiRequest::Open(menus.0.player(), Bells::default().menu());
    let opened = menus.0.handle(&bells::owner(), open);
    opened.expect("the menu is one");
}

/// Goes to the field with a controller, so a keyboard comes up on the screen.
fn write_a_name(menus: &mut Menus) {
    menus.0.use_device(Device::Pad);
    down(menus);
    down(menus);
    menus.0.activate();
}

/// Draws what the app shows and writes it as a file that every viewer of pictures reads, or can turn into
/// another kind.
fn save(app: &mut App, path: &Path) -> std::io::Result<()> {
    let picture = Picture::of(app);
    let mut file = format!("P6 {WIDTH} {HEIGHT} 255\n").into_bytes();
    for (_, [red, green, blue, _]) in picture.pixels() {
        file.extend([red, green, blue]);
    }
    std::fs::File::create(path)?.write_all(&file)?;
    println!("{}", path.display());
    Ok(())
}
