// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of a menu with places: `cargo bench -p nvengine-ui-bevy --bench arrangement` in `engine/`.
//!
//! Three menus: the pause of New Vegas as it is; the first screen of a made-up game out of a menu file with as many elements as
//! one can have, so that the screen is full of its pictures and words; and a made-up one that fills a screen of 2560 by 1440 like the largest ones of a
//! game could, with 1,000 entries that have a place each and beside them 3,000 fills, frames, pictures and words that are no
//! entry. Each line gives the middle, the worst of a hundred and the worst of all, for whole frames of the engine without its
//! picture: what the player did, the arrangement, the boxes, and where Bevy puts them. The aims: a menu that was open before
//! opens in a frame of 60 in a second, 16.7 ms, and one that was not in 50 ms (`docs/design/menus-like-the-original.md`, "A
//! damaged file, and limits"). Not run in CI (docs/testing.md); the numbers in the README come from here.

use std::sync::Arc;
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
use nvdata_testkit::TempDir;
use nvdata_testkit::menu::screens;
use nvengine_assets::{AssetSource, GameFiles, Layers};
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_settings::{SettingValue, Settings, SettingsPlugins};
use nvengine_ui::bindings::{Binding, Bindings};
use nvengine_ui::parts::{button, column};
use nvengine_ui::screens::{pause, start};
use nvengine_ui::{
    Arrangement, Asked, Cut, Decor, Direction, Drawn, Faces, Font, Letters, MenuId, Owner, Paint,
    Picture, Placed, PlayerId, Rect, Side, Source, StandIns, Tint, UiAction, UiModel, UiRequest,
};
use nvengine_ui_bevy::{
    BindingsOfMenus, DrawMenusPlugin, MENU_FILES, Menus, MenusPlugin, Playing, open_pause,
    open_start,
};

const ENTRIES: usize = 1_000;
/// How many there are of each of the four kinds of decoration.
const DECOR: usize = 750;
const ACROSS: usize = 25;
/// What `nvdata_menu::Limits` has for the elements of a menu.
const MOST_ELEMENTS: usize = 20_000;
const ROUNDS: usize = 100;

fn small(number: usize) -> f32 {
    f32::from(u16::try_from(number).expect("it is small"))
}

/// The places of a menu that is full to the edges.
#[derive(Debug)]
struct Full(Arrangement);

impl Full {
    fn new() -> Self {
        let place = |at: usize, of: usize| {
            let rows = of.div_ceil(ACROSS);
            let (width, height) = (2560.0 / small(ACROSS), 1440.0 / small(rows));
            Rect {
                left: small(at % ACROSS) * width,
                top: small(at / ACROSS) * height,
                width: width - 2.0,
                height: height - 2.0,
            }
        };
        let letters = Letters {
            font: Font::Display,
            size: 14.0,
            paint: Paint::new(Tint::Main, 74),
            set: Side::Start,
            lines: 1,
        };
        let mut all = Arrangement {
            units: [2560.0, 1440.0],
            ..Arrangement::default()
        };
        for at in 0..ENTRIES {
            let placed = Placed::at(place(at, ENTRIES)).with(letters);
            all.placed.insert(entry(at).as_str().into(), placed);
        }
        for at in 0..DECOR {
            let rect = place(at, DECOR);
            let picture = Picture {
                from: Source::Free("none".to_owned()),
                cut: Cut::Whole,
                tint: None,
                solid: 255,
            };
            all.decor.extend([
                Decor::below(rect, Drawn::Fill(Paint::new(Tint::Main, 10))),
                Decor::below(rect, Drawn::Frame(Paint::new(Tint::Main, 40), 1.0)),
                Decor::below(rect, Drawn::Picture(picture)),
                Decor::below(rect, Drawn::Words(format!("Words {at}"), letters)),
            ]);
        }
        Self(all)
    }
}

impl Faces for Full {
    fn arrange(&self, _: &Asked<'_>) -> Option<Arrangement> {
        Some(self.0.clone())
    }
}

fn entry(at: usize) -> String {
    format!("entry {at}")
}

fn menu() -> UiModel {
    let entries =
        (0..ENTRIES).map(|at| button(&entry(at), &format!("Entry {at}"), UiAction::new("use")));
    UiModel::new("full", column("all", entries))
}

/// The engine with its menus and a screen, and nothing that draws the picture.
fn app(prepare: impl FnOnce(&mut App)) -> App {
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
        .add_plugins((
            MenusPlugin {
                player: PlayerId(0),
            },
            DrawMenusPlugin,
        ));
    app.finish();
    app.cleanup();
    let computed = ComputedCameraValues {
        target_info: Some(RenderTargetInfo {
            physical_size: UVec2::new(2560, 1440),
            scale_factor: 1.0,
        }),
        ..ComputedCameraValues::default()
    };
    let camera = Camera {
        computed,
        ..Camera::default()
    };
    app.world_mut().spawn((Camera2d, camera, IsDefaultUiCamera));
    prepare(&mut app);
    app.update();
    app
}

fn use_faces(app: &mut App, faces: Arc<dyn Faces>) {
    let mut menus = app.world_mut().resource_mut::<Menus>();
    menus.0.use_faces(faces);
}

/// The largest menu file that is read, in a folder with the pictures that it names.
fn use_the_largest_file(app: &mut App, folder: &TempDir) {
    let menu = screens::full(MOST_ELEMENTS);
    let mut files = screens::pictures();
    files.push((menu.file, menu.part.bytes()));
    for (path, bytes) in files {
        let parts = path.split('/');
        let file = parts.fold(folder.path().to_owned(), |file, part| file.join(part));
        let around = file.parent().expect("it is in a folder");
        std::fs::create_dir_all(around).expect("the folder can be written");
        std::fs::write(file, bytes).expect("the folder can be written");
    }
    let layers = Layers {
        folders: vec![("Game".to_owned(), folder.path().to_owned())],
        ..Layers::default()
    };
    let binding = Binding::read(&menu.binding).expect("it is a binding");
    let bindings = Bindings::default().with(menu.menu.into(), binding);
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let files = SettingValue::Text("files".to_owned());
    let set = settings.set(MENU_FILES.name(), files);
    set.expect("it is one of the values");
    app.insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers))))
        .insert_resource(BindingsOfMenus(Some(bindings)));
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

fn report(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let millis = |share: usize| times[(times.len() - 1) * share / 100].as_secs_f64() * 1e3;
    let (middle, late, last) = (millis(50), millis(99), millis(100));
    println!("{what:<44} {middle:>9.2} ms {late:>9.2} ms {last:>9.2} ms");
}

/// How long a menu takes to open for the first time and again, to move the focus in, and to be there without anything to do.
fn measure(name: &str, menu: &MenuId, prepare: impl FnOnce(&mut App), opens: fn(&mut App)) {
    let mut app = app(prepare);
    println!(
        "{name:<44} {:>12} {:>12} {:>12}",
        "middle", "99 of 100", "worst"
    );
    let rest = |app: &mut App| (0..ROUNDS).map(|_| frame(app)).collect();
    report("no menu was open yet", rest(&mut app));
    let open = |app: &mut App| {
        opens(app);
        frame(app)
    };
    let close = |app: &mut App| {
        ask(app, UiRequest::Close(menu.clone()));
        app.update();
    };
    let first = open(&mut app);
    report("the first time that it opens", vec![first]);
    let mut again = Vec::new();
    for _ in 0..ROUNDS {
        close(&mut app);
        again.push(open(&mut app));
    }
    report("it opens again", again);
    for _ in 0..5 {
        app.update();
    }
    let steps = (0..ROUNDS).map(|_| {
        let mut menus = app.world_mut().resource_mut::<Menus>();
        menus.0.navigate(Direction::Down);
        frame(&mut app)
    });
    report("the focus goes one entry on", steps.collect());
    report("nothing happens", rest(&mut app));
    close(&mut app);
    report("it was closed", rest(&mut app));
    // More than the time for which its boxes stay.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(20)));
    report("its boxes go", (0..15).map(|_| frame(&mut app)).collect());
    report("they are gone", rest(&mut app));
}

fn main() {
    measure(
        "The pause of New Vegas",
        &pause::id(),
        |app| use_faces(app, Arc::new(StandIns::default())),
        |app| {
            let playing = Playing::default();
            open_pause(&mut app.world_mut().resource_mut::<Menus>(), &playing);
        },
    );
    let folder = TempDir::new("menus-largest");
    measure(
        "A menu file of 20,000 elements",
        &start::id(),
        |app| use_the_largest_file(app, &folder),
        |app| {
            let playing = Playing::default();
            open_start(&mut app.world_mut().resource_mut::<Menus>(), &playing);
        },
    );
    measure(
        "4,000 parts",
        &"full".into(),
        |app| use_faces(app, Arc::new(Full::new())),
        |app| {
            ask(app, UiRequest::Open(PlayerId(0), menu()));
        },
    );
}
