// SPDX-License-Identifier: GPL-3.0-only

//! A made-up world goes the whole way: from a model and a texture in an archive and the plugin that
//! places them to the numbers of what was drawn.
//!
//! Joins `nvdata-nif`, `nvdata-vfs`, `nvsim-world` and `nvsim-game` with every plugin group of the
//! engine and with Bevy's renderer. No test of one of them can show that something is seen, and
//! where.
//!
//! Drivers round differently, so nothing here compares one pixel with a number: a thing is known by
//! its colour, and its edges have room for a pixel or two.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has one test, whose
//! name says that the others are left out.

#[path = "../examples/first_picture/world.rs"]
mod world;

use std::process::ExitCode;
use std::time::Duration;

use bevy::app::App;
use bevy::image::Image;
use bevy::math::{Vec2, Vec3};
use bevy::render::renderer::RenderAdapterInfo;
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_assets::{AssetReport, Loads, Model};
use nvengine_loop::RunningGame;
use nvengine_render::{CameraState, RenderBackend, RenderCaps, Renderer, SceneFrame};
use nvengine_render_wgpu::{Picture, Target, adapter};
use nvsim_core::CommandSource;
use nvsim_testkit::id;
use nvsim_world::WorldCommand;
use nvsim_world::commands::place;
use world::{BOARD, BOX, LOST, POST};

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "each_thing_is_where_the_plugin_puts_it",
        each_thing_is_where_the_plugin_puts_it,
    ),
    (
        "a_thing_that_moved_is_somewhere_else",
        a_thing_that_moved_is_somewhere_else,
    ),
    (
        "the_picture_is_seen_from_the_camera",
        the_picture_is_seen_from_the_camera,
    ),
    (
        "a_model_that_is_missing_is_a_magenta_cube",
        a_model_that_is_missing_is_a_magenta_cube,
    ),
    (
        "another_backend_leaves_nothing_in_the_picture",
        another_backend_leaves_nothing_in_the_picture,
    ),
];

const LEFT_OUT: &[Test] = &[("all_left_out_because_there_is_no_graphics_driver", say_why)];

fn say_why() {
    println!("no graphics driver was found, so nothing was drawn and nothing was checked");
}

/// The part of the interface of Rust's test programs that a test runner uses.
fn main() -> ExitCode {
    let tests = if adapter().is_some() { TESTS } else { LEFT_OUT };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let has = |word: &str| words.iter().any(|one| one == word);
    if has("--list") {
        // No test here is one that has to be asked for.
        for (name, _) in tests.iter().filter(|_| !has("--ignored")) {
            println!("{name}: test");
        }
        return ExitCode::SUCCESS;
    }
    let names: Vec<&String> = words.iter().filter(|word| !word.starts_with('-')).collect();
    let asked =
        |name: &str| names.is_empty() || names.iter().any(|one| name.contains(one.as_str()));
    for (name, test) in tests.iter().filter(|(name, _)| asked(name)) {
        println!("{name}");
        test();
    }
    ExitCode::SUCCESS
}

const WIDTH: u32 = 256;
const HEIGHT: u32 = 192;
/// The room for the edges of a thing, in pixels.
const ROOM: f32 = 2.0;

struct Shown {
    app: App,
    _folder: TempDir,
}

impl Shown {
    fn new() -> Self {
        let mut app = App::new();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        let target = Target::Memory {
            width: WIDTH,
            height: HEIGHT,
        };
        let folder = world::show(&mut app, target);
        // What `App::run` does before the first frame.
        app.finish();
        app.cleanup();
        let info = app.world().resource::<RenderAdapterInfo>();
        println!("drawn with {} ({})", info.name, info.backend);
        Self {
            app,
            _folder: folder,
        }
    }

    /// One frame that takes this long. All others take no time, so the game stands still in them.
    fn pass(&mut self, time: Duration) {
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(time));
        self.app.update();
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    }

    fn send(&mut self, command: WorldCommand) {
        let mut game = self.app.world_mut().resource_mut::<RunningGame>();
        game.send(CommandSource::Lab, command).unwrap();
    }

    /// The picture of the game as it is now, with everything that it needs loaded.
    fn picture(&mut self) -> Picture {
        let number = |app: &App| app.world().resource::<Picture>().number();
        // The first frame asks for the models.
        self.app.update();
        let loading = |app: &App| {
            let models = app.world().resource::<Loads<Model>>().pending();
            models + app.world().resource::<Loads<Image>>().pending()
        };
        while loading(&self.app) > 0 {
            self.app.update();
        }
        // A picture comes some frames after it was drawn, and what was loaded last goes to the
        // graphics card in the frame after that.
        let enough = number(&self.app) + 6;
        while number(&self.app) < enough {
            self.app.update();
        }
        self.app.world().resource::<Picture>().clone()
    }
}

/// The smallest rectangle around some pixels, and how many there are.
#[derive(Debug)]
struct Area {
    from: Vec2,
    to: Vec2,
    pixels: usize,
}

impl Area {
    fn middle(&self) -> Vec2 {
        self.from.midpoint(self.to)
    }

    /// How much of the rectangle is full, from 0 to 1.
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    fn full(&self) -> f32 {
        self.pixels as f32 / ((self.to.x - self.from.x) * (self.to.y - self.from.y))
    }
}

/// Where the pixels of one colour are.
fn area(picture: &Picture, colour: fn([f32; 3]) -> bool) -> Option<Area> {
    let mut area: Option<Area> = None;
    for ([x, y], [r, g, b, _]) in picture.pixels() {
        if colour([r, g, b].map(f32::from)) {
            #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
            let from = Vec2::new(x as f32, y as f32);
            let to = from + Vec2::ONE;
            let area = area.get_or_insert(Area {
                from,
                to,
                pixels: 0,
            });
            area.from = area.from.min(from);
            area.to = area.to.max(to);
            area.pixels += 1;
        }
    }
    area
}

fn red([r, g, b]: [f32; 3]) -> bool {
    r > 2.0 * g && r > 2.0 * b
}
fn blue([r, g, b]: [f32; 3]) -> bool {
    b > 1.5 * r && b > 1.5 * g
}
fn yellow([r, g, b]: [f32; 3]) -> bool {
    r > 2.0 * b && g > 2.0 * b
}
fn green([r, g, b]: [f32; 3]) -> bool {
    g > 1.2 * r && g > 1.2 * b
}
fn magenta([r, g, b]: [f32; 3]) -> bool {
    r > 2.0 * g && b > 2.0 * g
}
fn white([r, g, b]: [f32; 3]) -> bool {
    r.min(g).min(b) > 1.1 * r.max(g).max(b) - 30.0 && r > 100.0
}

/// Where a place is in the picture of this camera.
fn seen(camera: &CameraState, place: Vec3) -> Vec2 {
    let ahead = camera.rotation.inverse() * (place - camera.place);
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    let size = Vec2::new(WIDTH as f32, HEIGHT as f32);
    let scale = size.y / 2.0 / (camera.field_of_view / 2.0).tan();
    size / 2.0 + Vec2::new(ahead.x, -ahead.y) / -ahead.z * scale
}

/// Whether the edges of the area are those of a block of this size around this place.
fn is_block(area: &Area, camera: &CameraState, middle: Vec3, sides: Vec3) -> bool {
    let corners = (0..8_u8).map(|number| {
        let side = |bit: u8| if number & bit == 0 { -0.5 } else { 0.5 };
        seen(
            camera,
            middle + sides * Vec3::new(side(1), side(2), side(4)),
        )
    });
    let corners: Vec<Vec2> = corners.collect();
    let from = corners.iter().copied().reduce(Vec2::min).unwrap();
    let to = corners.iter().copied().reduce(Vec2::max).unwrap();
    area.from.distance(from) < ROOM && area.to.distance(to) < ROOM
}

fn each_thing_is_where_the_plugin_puts_it() {
    let mut shown = Shown::new();
    let picture = shown.picture();
    let camera = *shown.app.world().resource::<CameraState>();
    let there = |colour| area(&picture, colour).unwrap();
    for (area, middle, sides) in [
        (there(red), BOX.1, Vec3::ONE),
        (there(blue), POST.1, Vec3::new(0.4, 2.0, 0.4)),
        (there(yellow), BOARD.1, Vec3::new(1.0, 0.5, 0.05)),
    ] {
        assert!(is_block(&area, &camera, middle, sides), "{area:?}");
        assert!(area.full() > 0.85, "{area:?}");
    }
    // Half of the fence is holes, through which the ground is seen, and the box hides a part.
    let fence = there(white);
    assert!((0.3..0.6).contains(&fence.full()), "{fence:?}");
    // The ground ends below the middle of the picture, and nothing is above the board.
    let ground = there(green);
    assert!(ground.from.y > 96.0 && ground.to.y > 190.0, "{ground:?}");
    let sky = picture.pixels().filter(|([_, y], _)| *y < 60);
    let colours: std::collections::BTreeSet<_> = sky.map(|(_, colour)| colour).collect();
    assert_eq!(colours.len(), 1, "{colours:?}");
    let report = shown.app.world().resource::<AssetReport>();
    assert_eq!(report.problems().count(), 0);
}

fn a_thing_that_moved_is_somewhere_else() {
    let mut shown = Shown::new();
    let camera = *shown.app.world().resource::<CameraState>();
    let red_box = |shown: &mut Shown, at: Vec3| {
        let area = area(&shown.picture(), red).unwrap();
        assert!(is_block(&area, &camera, at, Vec3::ONE), "{area:?} {at}");
        area.middle()
    };
    let to = BOX.1 + Vec3::new(1.0, 1.0, 0.0);
    let first = red_box(&mut shown, BOX.1);
    shown.send(BOX.moved_to(to));
    // A tick and a half: the box is on its way, half between its two places.
    shown.pass(Duration::from_millis(25));
    let between = red_box(&mut shown, BOX.1.midpoint(to));
    shown.pass(Duration::from_millis(25));
    let last = red_box(&mut shown, to);
    assert!(first.x + 10.0 < between.x && between.x + 10.0 < last.x);
    assert!(first.y > between.y + 10.0 && between.y > last.y + 10.0);
    // Nothing else moved.
    let post = area(&shown.picture(), blue).unwrap();
    assert!(is_block(&post, &camera, POST.1, Vec3::new(0.4, 2.0, 0.4)));
}

fn the_picture_is_seen_from_the_camera() {
    let mut shown = Shown::new();
    let camera = CameraState {
        place: Vec3::new(4.5, 1.0, 0.0),
        rotation: bevy::math::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        field_of_view: 1.0,
    };
    shown.app.insert_resource(camera);
    let post = area(&shown.picture(), blue).unwrap();
    let sides = Vec3::new(0.4, 2.0, 0.4);
    assert!(is_block(&post, &camera, POST.1, sides), "{post:?}");
}

fn a_model_that_is_missing_is_a_magenta_cube() {
    let mut shown = Shown::new();
    assert!(area(&shown.picture(), magenta).is_none());
    let place = Vec3::new(0.0, 0.5, 1.0);
    let (base, at) = (id(0, LOST), nvengine_world::axes::to_plugin(place));
    shown.send(place::Command { base, at }.into());
    shown.pass(Duration::from_millis(50));
    let camera = *shown.app.world().resource::<CameraState>();
    let cube = area(&shown.picture(), magenta).unwrap();
    assert!(is_block(&cube, &camera, place, Vec3::ONE), "{cube:?}");
    let report = shown.app.world().resource::<AssetReport>();
    let paths: Vec<_> = report.problems().map(|problem| &problem.path).collect();
    assert_eq!(paths, ["meshes/made/lost.nif"]);
}

/// Takes frames and draws nothing.
struct Blind;

impl RenderBackend for Blind {
    fn capabilities(&self) -> RenderCaps {
        RenderCaps::default()
    }
    fn submit(&mut self, _: &SceneFrame) {}
}

fn another_backend_leaves_nothing_in_the_picture() {
    let mut shown = Shown::new();
    assert!(area(&shown.picture(), green).is_some());
    let mut renderer = shown.app.world_mut().resource_mut::<Renderer>();
    renderer.switch_to(Blind);
    let picture = shown.picture();
    let colours: std::collections::BTreeSet<_> =
        picture.pixels().map(|(_, colour)| colour).collect();
    assert_eq!(colours.len(), 1, "{colours:?}");
}
