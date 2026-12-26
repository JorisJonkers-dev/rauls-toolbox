// SPDX-License-Identifier: GPL-3.0-only

//! Pictures of the menus in files, for whoever has no screen.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use bevy::app::App;
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ui::IsDefaultUiCamera;
use nvengine_render_wgpu::{Picture, Target};
use nvengine_ui::{Device, Direction, NodeId, UiRequest};
use nvengine_ui_bevy::{Menus, Playing, open_pause, open_start};

use crate::bells::{self, Bells};
use crate::{Look, Shown};

/// The shapes of the screens, and what the names of their files end with. The first one gets a picture of every menu, and the
/// others of the first screen, the pause and the settings.
const SHAPES: [(&str, [u32; 2]); 3] = [
    ("16x9", [1920, 1080]),
    ("21x9", [2520, 1080]),
    ("4x3", [1440, 1080]),
];
/// How many frames the world gets until it is there.
const FRAMES: usize = 400;

/// Something that a player does, and the name of the picture that is taken then.
struct Step {
    does: fn(&mut Menus, &Playing),
    /// Goes there afterwards.
    to: &'static str,
    picture: Option<&'static str>,
}

const fn step(
    does: fn(&mut Menus, &Playing),
    to: &'static str,
    picture: Option<&'static str>,
) -> Step {
    Step { does, to, picture }
}

const STEPS: &[Step] = &[
    step(open_start, "new-game", Some("start")),
    step(alone, "", None),
    step(open_pause, "go-on", Some("pause")),
    step(nothing, "settings", None),
    step(uses, "page display", None),
    step(uses, "ui.colour.display", Some("settings")),
];

/// Only in one shape: more pages, the question before leaving, and a menu of a mod with the keyboard on the screen.
const MORE: &[Step] = &[
    step(back, "page play", None),
    step(uses, "game.difficulty", Some("play")),
    step(back, "page controls", None),
    step(uses, "input.bind.menu.confirm", Some("controls")),
    step(alone, "", None),
    step(open_pause, "first-screen", None),
    step(uses, "", Some("question")),
    step(bells_alone, "loud", Some("mod")),
    step(with_a_controller, "ringer", None),
    step(uses, "", Some("keyboard")),
];

/// Writes the pictures into this folder.
pub fn write(folder: &Path, looks: &[Look], files: bool) -> ExitCode {
    let settings = std::env::temp_dir().join("nvengine-menus-pictures");
    if let Err(error) = std::fs::create_dir_all(folder) {
        eprintln!("The folder {} cannot be made: {error}", folder.display());
        return ExitCode::FAILURE;
    }
    for look in looks {
        for (number, (shape, [width, height])) in SHAPES.into_iter().enumerate() {
            let target = Target::Memory { width, height };
            let mut shown = crate::show(target, &settings, Some(*look), files);
            begin(&mut shown.app);
            let more = if number == 0 { MORE } else { &[] };
            for step in STEPS.iter().chain(more) {
                let is_there = take(&mut shown, step);
                let Some(name) = step.picture else { continue };
                if files {
                    wait_for_the_pictures(&mut shown.app);
                }
                let file = folder.join(format!("{}-{name}-{shape}.ppm", look.0));
                let saved = save(&mut shown.app, [width, height], &file);
                if let Err(error) = saved {
                    eprintln!("A picture was not written: {error}");
                    return ExitCode::FAILURE;
                }
                if !is_there {
                    eprintln!("Nothing leads to {} there.", step.to);
                    return ExitCode::FAILURE;
                }
            }
        }
    }
    ExitCode::SUCCESS
}

/// The first frames, with the camera of the engine as the one that shows the menus. It draws into memory and to no window, so
/// Bevy has to be told.
fn begin(app: &mut App) {
    app.finish();
    app.cleanup();
    app.update();
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras
        .single(app.world())
        .expect("the engine has one camera");
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
    for _ in 0..FRAMES {
        app.update();
    }
}

/// The pictures of a menu are read beside the frames.
fn wait_for_the_pictures(app: &mut App) {
    for _ in 0..60 {
        std::thread::sleep(Duration::from_millis(5));
        app.update();
    }
}

/// Does a step, goes to the part that it names with the directions, and says whether that is there.
fn take(shown: &mut Shown, step: &Step) -> bool {
    let app = &mut shown.app;
    let playing = app.world().resource::<Playing>().clone();
    (step.does)(&mut app.world_mut().resource_mut::<Menus>(), &playing);
    // The first frame puts the parts in their places, and what follows from those is in the later ones.
    let settle = |app: &mut App| (0..4).for_each(|_| app.update());
    settle(app);
    if step.to.is_empty() {
        return true;
    }
    let wanted = NodeId::from(step.to);
    for way in [Direction::Down, Direction::Up] {
        for _ in 0..60 {
            let menus = &mut app.world_mut().resource_mut::<Menus>().0;
            if menus.focus() == Some(&wanted) {
                settle(app);
                return true;
            }
            menus.navigate(way);
            app.update();
        }
    }
    false
}

fn nothing(_: &mut Menus, _: &Playing) {}

fn uses(menus: &mut Menus, _: &Playing) {
    menus.0.activate();
}

fn back(menus: &mut Menus, _: &Playing) {
    menus.0.back();
}

/// Closes everything.
fn alone(menus: &mut Menus, _: &Playing) {
    while let Some((owner, menu)) = menus.0.top() {
        let (owner, close) = (owner.clone(), UiRequest::Close(menu.clone()));
        menus.0.handle(&owner, close).expect("the menu is open");
    }
}

/// Closes everything, and opens the menu of the mod.
fn bells_alone(menus: &mut Menus, playing: &Playing) {
    alone(menus, playing);
    let open = UiRequest::Open(menus.0.player(), Bells::default().menu());
    let opened = menus.0.handle(&bells::owner(), open);
    opened.expect("the menu is one");
}

/// With a controller a keyboard comes up on the screen when the player writes.
fn with_a_controller(menus: &mut Menus, _: &Playing) {
    menus.0.use_device(Device::Pad);
}

/// Draws what the app shows and writes it as a file that every viewer of pictures reads, or can turn into
/// another kind.
fn save(app: &mut App, [width, height]: [u32; 2], path: &Path) -> std::io::Result<()> {
    let picture = Picture::of(app);
    let mut file = format!("P6 {width} {height} 255\n").into_bytes();
    for (_, [red, green, blue, _]) in picture.pixels() {
        file.extend([red, green, blue]);
    }
    std::fs::File::create(path)?.write_all(&file)?;
    println!("{}", path.display());
    Ok(())
}
