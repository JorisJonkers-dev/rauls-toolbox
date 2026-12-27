// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of the pictures that are drawn before the scene for the parts that ask for them:
//! `cargo bench -p nvengine-render-wgpu --bench before` in `engine/`.
//!
//! The made-up village and the made-up hills are drawn with none of the pictures, with each of them and with all, while the camera
//! turns a little from picture to picture. They take turns, so what else the machine does falls on all of them. The times are those
//! of the graphics card, as Bevy measures its passes. Not run in CI (docs/testing.md); the numbers in the README of
//! `nvengine-wgpu-seam` come from here. The words after `--` can be `3840x2160` for another size of the picture, and `msaa-4x` for four
//! samples in each pixel.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::app::App;
use bevy::core_pipeline::prepass::{DepthPrepass, MotionVectorPrepass, NormalPrepass};
use bevy::diagnostic::{DiagnosticsPlugin, DiagnosticsStore};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::math::Quat;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::view::Msaa;
use nvengine_render::CameraState;
use nvengine_render_wgpu::{Picture, Target, adapter};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{Hills, Place, Size, Village};
use nvengine_wgpu_seam::{CameraNeeds, SceneCamera};

#[expect(dead_code, reason = "no plugin adds a thing here")]
#[path = "../examples/first_picture/world.rs"]
mod world;

/// What is asked for: the depths, the normals and the movement.
const ASKS: [(&str, [bool; 3]); 6] = [
    ("none of them", [false, false, false]),
    ("the depths", [true, false, false]),
    ("the normals", [false, true, false]),
    ("the movement", [false, false, true]),
    ("the normals and the movement", [false, true, true]),
    ("all three", [true, true, true]),
];
/// Bevy keeps so many times of each pass, and gives their average.
const FRAMES: u16 = 120;
/// So many come before those. The times of a picture come some pictures later.
const BEFORE: u16 = 40;
/// So many times each of them has its turn.
const TURNS: u32 = 4;

struct Bench {
    app: App,
    camera: CameraState,
}

impl Bench {
    /// The camera turns to and fro by a tenth of a degree from picture to picture.
    fn draw(&mut self, frames: u16) {
        for frame in 0..frames {
            let step = f32::from((frame % 40).abs_diff(20));
            let mut camera = self.camera;
            camera.rotation = Quat::from_rotation_y((step * 0.1).to_radians()) * camera.rotation;
            self.app.insert_resource(camera);
            let _ = Picture::at_once(&mut self.app);
        }
    }

    fn ask(&mut self, [depths, normals, movement]: [bool; 3]) {
        let world = self.app.world_mut();
        let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
        let camera = cameras.single(world).expect("there is one");
        let mut camera = world.entity_mut(camera);
        camera.remove::<(DepthPrepass, NormalPrepass, MotionVectorPrepass)>();
        self.app.insert_resource(CameraNeeds {
            depths,
            normals,
            movement,
            ..CameraNeeds::default()
        });
    }

    /// The time of each pass in milliseconds.
    fn turn(&mut self, ask: [bool; 3]) -> BTreeMap<String, f64> {
        self.ask(ask);
        // The shaders come in the first turn.
        let _ = Picture::of(&mut self.app);
        self.draw(BEFORE);
        // A pass that is not drawn any more would keep its last times.
        self.app.insert_resource(DiagnosticsStore::default());
        self.draw(FRAMES);
        let store = self.app.world().resource::<DiagnosticsStore>();
        let passes = store.iter().filter_map(|pass| {
            let name = pass.path().as_str().strip_prefix("render/")?;
            let name = name.strip_suffix("/elapsed_gpu")?;
            Some((name.to_owned(), pass.average()?))
        });
        passes.collect()
    }

    fn compare(&mut self) {
        let mut all = ASKS.map(|_| BTreeMap::<String, f64>::new());
        for _ in 0..TURNS {
            for ((_, ask), sums) in ASKS.iter().zip(&mut all) {
                for (pass, time) in self.turn(*ask) {
                    *sums.entry(pass).or_default() += time / f64::from(TURNS);
                }
            }
        }
        // Everything else is the same work for all of them.
        let sum = |passes: &BTreeMap<String, f64>, name: &str| {
            let passes = passes.iter().filter(|(pass, _)| pass.contains(name));
            passes.map(|(_, time)| time).sum::<f64>()
        };
        for ((name, _), passes) in ASKS.iter().zip(&all) {
            let [before, scene, whole] =
                ["prepass", "main_opaque_pass_3d", ""].map(|name| sum(passes, name));
            let more = before + scene - sum(&all[0], "main_opaque_pass_3d");
            println!(
                "  {name}: {before:.3} ms before the scene and {scene:.3} for it, {more:+.3}, of {whole:.3} in all"
            );
        }
        println!("  the passes: {:?}", all[5]);
    }
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let size = words.iter().find_map(|word| {
        let (width, height) = word.split_once('x')?;
        Some([width.parse().ok()?, height.parse().ok()?])
    });
    let [width, height] = size.unwrap_or([1920, 1080]);
    let Some(name) = adapter() else {
        println!("no graphics driver was found, so nothing was drawn and nothing was measured");
        return;
    };
    let shown: [(&str, &dyn Place, &[&dyn Place]); 2] = [
        ("village", &Village, &[&Hills, &Village]),
        ("hills", &Hills, &[&Hills]),
    ];
    for (place_name, place, places) in shown {
        let size = Size {
            cells_around: 2,
            pixels: 512,
        };
        let mut app = App::new();
        let target = Target::Memory { width, height };
        let _folder = world::show(&mut app, target, &MadeUpWorld::of(places).size(size), place);
        app.add_plugins((DiagnosticsPlugin, RenderDiagnosticsPlugin));
        app.finish();
        app.cleanup();
        // What is loaded comes in the first pictures.
        for _ in 0..200 {
            app.update();
            std::thread::sleep(Duration::from_millis(5));
        }
        let camera = place.stands()[0].camera();
        let mut bench = Bench { app, camera };
        let _ = Picture::of(&mut bench.app);
        let world = bench.app.world_mut();
        let driver = world.resource::<RenderAdapterInfo>().driver_info.clone();
        let mut cameras = world.query_filtered::<&mut Msaa, With<SceneCamera>>();
        let mut msaa = cameras.single_mut(world).expect("there is one");
        if words.iter().any(|word| word == "msaa-4x") {
            *msaa = Msaa::Sample4;
        }
        let samples = msaa.samples();
        println!("{name}, driver {driver}, {width} by {height}, {samples} samples, {place_name}:");
        bench.compare();
    }
}
