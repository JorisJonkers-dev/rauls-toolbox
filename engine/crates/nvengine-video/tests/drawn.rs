// SPDX-License-Identifier: GPL-3.0-only

//! A film in a picture: it lies over everything, keeps its shape with black around it, has its words and the hint in letters that
//! are seen, and leaves nothing behind.
//!
//! Joins the engine with every plugin group, `nvengine-ui-bevy` and `nvengine-render-wgpu`. The unit tests say which picture is on
//! when; only a picture shows that anything is seen of it. It is one test with steps on one app, because most of its time goes to
//! the shaders.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test, whose name says that
//! everything is left out.

use std::process::ExitCode;
use std::time::Duration;

use bevy::app::App;
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::message::Messages;
use bevy::ecs::query::With;
use bevy::input::ButtonState;
use bevy::input::mouse::{MouseButton, MouseButtonInput};
use bevy::time::TimeUpdateStrategy;
use bevy::ui::IsDefaultUiCamera;
use nvdata_testkit::TempDir;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins, adapter};
use nvengine_ui::PlayerId;
use nvengine_ui_bevy::UiPlugins;
use nvengine_video::{
    ColourFilm, FIELDS, FilmFile, FilmReader, FilmRequest, FilmSource, Films, Folders, VideoPlugins,
};

type Test = (&'static str, fn());

const DRAWN: Test = ("a_film_is_in_the_picture", all_steps);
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

/// Shows the film of coloured fields in the shape of an old screen.
struct Colours;

impl FilmReader for Colours {
    fn ending(&self) -> &'static str {
        "colours"
    }

    fn open(&self, _: FilmFile) -> Result<Box<dyn FilmSource>, String> {
        Ok(Box::new(ColourFilm::new([64, 48], &FIELDS[..1])))
    }
}

fn all_steps() {
    println!("drawing with {}", adapter().unwrap());
    let folder = TempDir::new("films-drawn");
    std::fs::write(folder.path().join("a.colours"), b"").unwrap();
    let words = "[[slide]]\nseconds = 60.0\nfade = 0.0\nwords = \"MMMM MMMM\"";
    std::fs::write(folder.path().join("words.film"), words).unwrap();

    let mut app = App::new();
    let (width, height) = (WIDTH, HEIGHT);
    app.add_plugins((EnginePlugins, AssetPlugins))
        .add_plugins(WgpuPlugins(Target::Memory { width, height }))
        .add_plugins(UiPlugins {
            player: PlayerId(0),
        })
        .add_plugins(VideoPlugins)
        // The film stands still at its first picture as long as nothing says that time goes by.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(1)));
    let mut films = app.world_mut().resource_mut::<Films>();
    films.add_reader(Colours);
    films.use_files(Folders::default().with("video", folder.path()));
    app.finish();
    app.cleanup();
    app.update();
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras.single(app.world()).unwrap();
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
    let before = Picture::of(&mut app);

    println!("a film of an old shape is in the middle, with black on both sides");
    let films = &mut *app.world_mut().resource_mut::<Films>();
    let film = films.play(FilmRequest::new("video/a.colours"));
    until(&mut app, |films| films.now() > Some(Duration::ZERO));
    let seen = Picture::of(&mut app);
    let [red, green, blue] = FIELDS[0].colour;
    // It is 960 pixels wide, so it begins at 160.
    for place in [[640, 360], [170, 10], [1110, 710]] {
        near(colour(&seen, place), [red, green, blue]);
    }
    for place in [[150, 360], [5, 5], [1130, 710]] {
        near(colour(&seen, place), [0; 3]);
    }

    println!("after a press the hint is below, and a second press ends it and leaves nothing");
    assert_eq!(light(&seen), 0);
    press(&mut app);
    let hint = light(&Picture::of(&mut app));
    assert!(hint > 100, "{hint}");
    press(&mut app);
    let after = Picture::of(&mut app);
    for place in [[640, 360], [5, 5]] {
        near(colour(&after, place), colour(&before, place));
    }

    println!("the words of a slide are in the lower part");
    let films = &mut *app.world_mut().resource_mut::<Films>();
    films.end(film);
    films.play(FilmRequest::new("video/words.film"));
    until(&mut app, |films| films.now() > Some(Duration::ZERO));
    let words = Picture::of(&mut app);
    near(colour(&words, [640, 200]), [0; 3]);
    let count = light(&words);
    assert!(count > 100, "{count}");
}

/// Shows frames until the film is so far. How fast its thread is does not matter.
fn until(app: &mut App, is_there: impl Fn(&Films) -> bool) {
    for _ in 0..20_000 {
        app.update();
        if is_there(app.world().resource::<Films>()) {
            // The boxes are there in the next frame, and the letters in the one after it.
            (0..3).for_each(|_| app.update());
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("the film does not begin");
}

fn press(app: &mut App) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        let mut presses = app.world_mut().resource_mut::<Messages<MouseButtonInput>>();
        presses.write(MouseButtonInput {
            button: MouseButton::Left,
            state,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
    app.update();
}

fn colour(picture: &Picture, place: [u32; 2]) -> [u8; 3] {
    let mut pixels = picture.pixels();
    let (_, [red, green, blue, _]) = pixels.find(|(at, _)| *at == place).unwrap();
    [red, green, blue]
}

/// With room for how a driver rounds.
fn near(one: [u8; 3], other: [u8; 3]) {
    let is_near = one
        .iter()
        .zip(other)
        .all(|(one, other)| one.abs_diff(other) <= 3);
    assert!(is_near, "{one:?} is not {other:?}");
}

/// How many pixels in the lower part are as light as letters.
fn light(picture: &Picture) -> usize {
    let low = picture.pixels().filter(|([_, y], _)| *y > HEIGHT * 3 / 4);
    low.filter(|(_, [red, green, blue, _])| [red, green, blue].iter().all(|part| **part > 150))
        .count()
}
