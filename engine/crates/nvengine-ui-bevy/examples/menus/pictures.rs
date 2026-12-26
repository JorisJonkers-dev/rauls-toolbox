// SPDX-License-Identifier: GPL-3.0-only

//! Pictures of the menus in files, for whoever has no screen.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use bevy::app::App;
use bevy::asset::{Assets, RenderAssetUsages};
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::image::Image;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::IsDefaultUiCamera;
use nvengine_render_wgpu::{Picture, Target};
use nvengine_ui::screens::MOMENT;
use nvengine_ui::screens::loading::Loading;
use nvengine_ui::screens::loading::spinner::Spinner;
use nvengine_ui::{Device, Direction, NodeId, UiRequest};

use nvengine_ui_bevy::{Menus, Pictures, Playing, open_pause, open_start, show_loading};

use crate::bells::{self, Bells};
use crate::saves::PICTURES;
use crate::{From, Look, Shown};

/// The shapes of the screens, and what the names of their files end with. The first one gets a picture of every menu, and the
/// others of the first screen, the pause and the settings.
const SHAPES: [(&str, [u32; 2]); 3] = [
    ("16x9", [1600, 900]),
    ("21x9", [2520, 1080]),
    ("4x3", [1440, 1080]),
];
/// Where the other saves were made: to the east and to the north, how high the eyes are above the ground, and how far the view is
/// turned to the left.
const PLACES: [([f32; 2], f32, f32); 4] = [
    ([0.0, -6.0], 1.7, 0.0),
    ([26.0, -30.0], 2.4, 0.7),
    ([-60.0, 40.0], 9.0, -1.9),
    ([70.0, 60.0], 14.0, 2.2),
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
    step(open_start, "go-on", Some("start")),
    step(alone, "", None),
    step(open_pause, "go-on", Some("pause")),
    step(nothing, "settings", None),
    step(uses, "page display", None),
    step(uses, "sky.moon-size", None),
    step(more, "", Some("settings")),
    step(alone, "", None),
    step(loads, "", Some("load")),
    step(alone, "", None),
    step(open_pause, "load", None),
    step(uses, "character ada", Some("characters")),
    step(uses, "save ada/ByHand(11)", Some("saves")),
];

/// Only in one shape: more pages, the question before leaving, a menu of a mod with the keyboard on the screen, and the first
/// screen and the settings with a controller in the hand.
const MORE: &[Step] = &[
    step(alone, "", None),
    step(open_pause, "settings", None),
    step(uses, "game.difficulty", Some("play")),
    step(alone, "", None),
    step(open_pause, "load", None),
    step(uses, "character ada", None),
    step(uses, "save ada/ByHand(11)", None),
    step(uses, "load", Some("save")),
    step(waits, "rename", None),
    step(uses, "keep", Some("name")),
    step(back, "save ada/ByHand(12)", Some("saves-together")),
    step(back, "character ben", Some("character")),
    step(uses, "delete-character", None),
    step(uses, "back", Some("delete")),
    step(back, "save ben/damaged", Some("damaged")),
    step(alone, "", None),
    step(open_start, "new-game", None),
    step(uses, "begin", Some("new-character")),
    step(alone, "", None),
    step(open_pause, "settings", None),
    step(uses, "game.difficulty", None),
    step(back, "page controls", None),
    step(uses, "input.bind.menu.confirm", Some("controls")),
    step(alone, "", None),
    step(open_pause, "first-screen", None),
    step(uses, "", Some("question")),
    step(bells_alone, "loud", Some("mod")),
    step(with_a_controller, "ringer", None),
    step(uses, "", Some("keyboard")),
    step(alone, "", None),
    step(open_start, "go-on", Some("start-controller")),
    step(nothing, "settings", None),
    step(uses, "page display", None),
    step(uses, "sky.moon-size", Some("settings-controller")),
];

/// Writes the pictures into this folder.
pub fn write(folder: &Path, looks: &[Look], from: &From) -> ExitCode {
    let settings = std::env::temp_dir().join("nvengine-menus-pictures");
    if let Err(error) = std::fs::create_dir_all(folder) {
        eprintln!("The folder {} cannot be made: {error}", folder.display());
        return ExitCode::FAILURE;
    }
    for look in looks {
        for (number, (shape, [width, height])) in SHAPES.into_iter().enumerate() {
            let target = Target::Memory { width, height };
            let mut shown = crate::show(target, &settings, Some(*look), from);
            begin(&mut shown.app);
            let more = if number == 0 { MORE } else { &[] };
            for step in STEPS.iter().chain(more) {
                let is_there = take(&mut shown, step);
                let Some(name) = step.picture else { continue };
                wait_for_the_pictures(&mut shown.app, *from != From::Nowhere);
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
    // Each save has a picture from somewhere else, and the last one is from where the player stays.
    let roles = PICTURES[1..].iter().chain([&PICTURES[0]]);
    for (number, role) in roles.enumerate() {
        match PLACES.get(number) {
            Some((from, high, turned)) => {
                app.insert_resource(crate::looks(*from, *high, *turned));
            }
            None => {
                app.insert_resource(crate::looks_at_the_village());
            }
        }
        for _ in 0..FRAMES {
            app.update();
        }
        save_here(app, role);
    }
    let mut playing = app.world_mut().resource_mut::<Playing>();
    if let Some(save) = &mut playing.last_save {
        save.picture = Some(PICTURES[0].to_owned());
    }
}

/// This role gets a picture of the village as it is now.
fn save_here(app: &mut App, role: &str) {
    let picture = Picture::of(app);
    let mut wide = 0;
    let mut pixels = Vec::new();
    for ([across, _], pixel) in picture.pixels() {
        wide = wide.max(across + 1);
        pixels.extend(pixel);
    }
    let size = Extent3d {
        width: wide,
        height: u32::try_from(pixels.len()).expect("it is small") / 4 / wide,
        depth_or_array_layers: 1,
    };
    let picture = Image::new(
        size,
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    let picture = app.world_mut().resource_mut::<Assets<Image>>().add(picture);
    let mut pictures = app.world_mut().resource_mut::<Pictures>();
    pictures.put(role, picture, [0.5, 0.55]);
}

/// The pictures of a menu are read beside the frames, and each comes up softly.
fn wait_for_the_pictures(app: &mut App, files: bool) {
    let mut left_over = 60;
    let mut left = 2_000;
    while left_over > 0 && left > 0 {
        std::thread::sleep(Duration::from_millis(5));
        app.update();
        left -= 1;
        // Nobody says when those of a file are there.
        if files || !app.world().resource::<Pictures>().is_reading() {
            left_over -= 1;
        }
    }
}

/// Does a step, goes to the part that it names with the directions, and says whether that is there.
fn take(shown: &mut Shown, step: &Step) -> bool {
    use Direction::{Down, Left, Right, Up};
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
    // The names of the pages are above the list or beside it.
    let ways = [Down, Up, Right, Left, Up, Down];
    for way in ways {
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

/// The answers of a question count only after a moment.
fn waits(_: &mut Menus, _: &Playing) {
    std::thread::sleep(MOMENT);
}

/// The loading screen, a while after it began.
fn loads(menus: &mut Menus, playing: &Playing) {
    let loading = Loading {
        place: "The dry road".to_owned(),
        tip: "Nobody has noticed you? Then your first hit is a critical one.".to_owned(),
        has_next: true,
        when: playing.here.when,
        moon: playing.here.moon,
        spinner: Some(Spinner::of(playing.game)),
        share: 0.64,
        ..Loading::default()
    };
    show_loading(menus, &loading);
}

fn uses(menus: &mut Menus, _: &Playing) {
    menus.0.activate();
}

/// The next value of the option with the focus.
fn more(menus: &mut Menus, _: &Playing) {
    menus.0.navigate(Direction::Right);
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
