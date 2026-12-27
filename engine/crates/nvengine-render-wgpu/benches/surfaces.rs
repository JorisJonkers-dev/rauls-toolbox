// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of 2,000 parts with every texture: `cargo bench -p nvengine-render-wgpu --bench surfaces` in `engine/`.
//!
//! Two halls have the same 2,000 boxes in two walls that fill the picture, in the same light: that from all sides, one from one
//! side, and twelve lamps. There are 100 models, each with textures of its own. In the first hall they have the colours alone,
//! which is what was drawn before there was more. In the second they have the directions with the gloss and a glow too.
//!
//! What the surfaces cost is the difference between the halls on the graphics card, as Bevy times its passes. The halls take
//! turns, so what else the machine does falls on both. Each time is the middle one of all turns. It prints how often the card
//! was told to draw too, because what is alike shall be drawn at once. Not run in CI (docs/testing.md); the numbers in the
//! README come from here. The words after `--` can be `3840x2160` for another size of the picture.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use bevy::app::App;
use bevy::core_pipeline::core_3d::Opaque3d;
use bevy::core_pipeline::prepass::{MotionVectorPrepass, NormalPrepass};
use bevy::diagnostic::{DiagnosticsPlugin, DiagnosticsStore};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::image::Image;
use bevy::math::Vec3;
use bevy::render::RenderApp;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::render_phase::ViewBinnedRenderPhases;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::time::TimeUpdateStrategy;
use nvdata_nif::model::{Model as File, ModelPart, Tangents};
use nvdata_nif::surface::{Material, Shader, ShaderFlag, ShaderFlags, Surface};
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_assets::{Loads, Model};
use nvengine_render::CameraState;
use nvengine_render_wgpu::{Picture, Target, adapter};
use nvengine_settings::{SettingValue, Settings};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::Room;
use nvengine_wgpu_seam::{CameraNeeds, SceneCamera};
use nvengine_world::CameraSpace;
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

#[path = "../examples/first_picture/world.rs"]
mod world;

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 1;
const PLAIN: u32 = 1;
const WHOLE: u32 = 2;
const LAMP: u32 = 3;
/// The first record of the models with the colours alone, and of those with every texture.
const MODELS: [u32; 2] = [0x100, 0x200];

/// How many models there are, and how many boxes across, up and behind each other.
const KINDS: u32 = 100;
const BOXES: [u16; 3] = [40, 25, 2];
/// How far it is from the middle of one box to the next, and half of its side, in metres.
const APART: f32 = 1.0;
const HALF: f32 = 0.46;
/// The side of a texture in pixels, with all of its smaller sizes, and how often it goes on along a side.
const PIXELS: u32 = 256;
const LEVELS: u32 = 9;
const TIMES: f32 = 2.0;

/// So many frames of each turn are left out before Bevy has its times from those of this turn alone.
const FRAMES: usize = 200;
const TURNS: usize = 8;
const TICK: Duration = Duration::from_micros(8_333);

/// A box with a texture on each side.
fn cube(textures: Vec<String>, surface: Surface) -> ModelPart {
    let mut part = ModelPart {
        normals: Some(Vec::new()),
        uv: Some(Vec::new()),
        tangents: Some(Tangents {
            across: Vec::new(),
            down: Vec::new(),
        }),
        textures,
        surface: Some(surface),
        ..ModelPart::default()
    };
    let sides = [Vec3::X, Vec3::Y, Vec3::Z];
    for front in sides.into_iter().flat_map(|side| [side, -side]) {
        let across = front.any_orthonormal_vector();
        let down = across.cross(front);
        let first = u16::try_from(part.positions.len()).expect("a box has 24 corners");
        let file = |way: Vec3| [way.x, -way.z, way.y];
        for [u, v] in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] {
            let at = front + across * (2.0 * u - 1.0) + down * (2.0 * v - 1.0);
            part.positions.push(to_plugin(at * HALF));
            part.normals
                .iter_mut()
                .for_each(|all| all.push(file(front)));
            let uv = [u * TIMES, v * TIMES];
            part.uv.iter_mut().for_each(|all| all.push(uv));
            if let Some(tangents) = &mut part.tangents {
                tangents.across.push(file(across));
                tangents.down.push(file(down));
            }
        }
        // From the front the corners go round against the clock.
        let corners = [[0, 2, 1], [0, 3, 2]];
        let corners = corners.map(|three| three.map(|corner| first + corner));
        part.triangles.extend(corners);
    }
    part
}

fn model(kind: u32, whole: bool) -> Vec<u8> {
    let slots = if whole { 3 } else { 1 };
    let textures = (0..slots).map(|slot| format!("textures\\made\\{kind}-{slot}.dds"));
    let bits = |flags: ShaderFlags, flag| flags.with(flag);
    let shader = Shader::default();
    let shader = Shader {
        flags: [ShaderFlag::SPECULAR]
            .into_iter()
            .filter(|_| whole)
            .fold(shader.flags, bits),
        ..shader
    };
    let surface = Surface {
        shader: Some(shader),
        material: Some(Material {
            glossiness: 40.0,
            glow: [if whole { 1.0 } else { 0.0 }; 3],
            ..Material::default()
        }),
        ..Surface::default()
    };
    let file = File {
        parts: vec![cube(textures.collect(), surface)],
        left_out: Vec::new(),
    };
    let file = file.to_file().and_then(|file| file.write());
    file.expect("it is sound")
}

/// A texture of waves that differ from one kind to the next.
fn texture(kind: u32, slot: u32) -> Vec<u8> {
    masked_file(PIXELS, PIXELS, LEVELS, &Layout::ARGB8888, |level, x, y| {
        let [x, y] = [x, y].map(|at| at << level);
        let wave =
            |at: u32| ((at * (3 + kind % 5)) & 0xff).min(255 - ((at * (3 + kind % 5)) & 0xff));
        match slot {
            0 => 0xff00_0000 | (96 + wave(x)) << 16 | (80 + kind) << 8 | (64 + wave(y)),
            1 => {
                (128 + wave(y) / 2) << 24
                    | (96 + wave(x) / 2) << 16
                    | (96 + wave(y) / 2) << 8
                    | 0xe0
            }
            _ => 0xff00_0000 | if (x ^ y) & 64 == 0 { 0x10_1008 } else { 0 },
        }
    })
}

fn files() -> Vec<(String, Vec<u8>)> {
    let kinds = (0..KINDS).flat_map(|kind| {
        let models = [false, true].map(|whole| {
            let number = MODELS[usize::from(whole)] + kind;
            (format!("meshes/made/{number}.nif"), model(kind, whole))
        });
        let textures = (0..3).map(move |slot| {
            let path = format!("textures/made/{kind}-{slot}.dds");
            (path, texture(kind, slot))
        });
        models.into_iter().chain(textures)
    });
    kinds.collect()
}

fn plugin() -> PluginFile {
    let [across, up, _] = BOXES.map(|count| f32::from(count - 1) * APART / 2.0);
    let hall = |number: u32, models: u32| {
        let cell = (0..BOXES[2]).flat_map(|z| {
            (0..BOXES[1]).flat_map(move |y| (0..BOXES[0]).map(move |x| [x, y, z].map(f32::from)))
        });
        let boxes = (0..).zip(cell).map(move |(at, [x, y, z])| {
            // The second wall is seen through the gaps of the first one.
            let aside = z * APART / 2.0;
            let place = Vec3::new(x * APART - across + aside, y * APART - up + aside, -z * 2.0);
            world::thing(
                number * 0x1000 + at,
                models + at % KINDS,
                place,
                [0.0; 3],
                1.0,
            )
        });
        let lamps = (0..12_u8).map(move |at| {
            let [x, y] = [at % 4, at / 4].map(f32::from);
            let place = Vec3::new((x - 1.5) * 10.0, (y - 1.0) * 8.0, 2.0);
            let number = number * 0x1000 + 0xf00 + u32::from(at);
            world::thing(number, LAMP, place, [0.0; 3], 1.0)
        });
        // A little light from all sides, some from one side, and no fog.
        let colours = [[40, 40, 44, 0], [120, 116, 104, 0], [0; 4]].concat();
        let record = RecordSpec::new(b"CELL", number).sub(b"DATA", &[1]);
        let record = record.sub(b"XCLL", &[colours, vec![0; 28]].concat());
        CellSpec::new(record, boxes.chain(lamps).collect())
    };
    let lamp = [
        (-1_i32).to_le_bytes(),
        (9 * 70_u32).to_le_bytes(),
        [255, 214, 170, 0],
        [0; 4],
        1.0_f32.to_le_bytes(),
        90.0_f32.to_le_bytes(),
        [0; 4],
        [0; 4],
    ];
    let lamp = RecordSpec::new(b"LIGH", LAMP)
        .sub(b"DATA", &lamp.concat())
        .sub(b"FNAM", &1.0_f32.to_le_bytes());
    let models = MODELS.into_iter().flat_map(|first| first..first + KINDS);
    let models = models.map(|number| {
        let path = format!("made\\{number}.nif\0");
        object(number).sub(b"MODL", path.as_bytes())
    });
    PluginFile::new()
        .group(GroupSpec::top(b"LIGH").record(lamp))
        .group(models.fold(GroupSpec::top(b"STAT"), GroupSpec::record))
        .group(inner_cells(vec![
            hall(PLAIN, MODELS[0]),
            hall(WHOLE, MODELS[1]),
        ]))
}

/// Goes into a hall and waits until it is there with every texture and shader.
fn enter(app: &mut App, hall: u32) {
    app.insert_resource(CameraSpace(Some(Space::Inside(id(SLOT, hall)))));
    app.update();
    app.update();
    let pending = |app: &App| {
        let world = app.world();
        world.resource::<Loads<Model>>().pending() + world.resource::<Loads<Image>>().pending()
    };
    while pending(app) > 0 {
        app.update();
    }
    let _ = Picture::of(app);
}

/// The time of each pass on the graphics card in this turn, in milliseconds.
fn turn(app: &mut App) -> BTreeMap<String, f64> {
    let began = Instant::now();
    for _ in 0..FRAMES {
        let _ = Picture::at_once(app);
    }
    let passes = app.world().resource::<DiagnosticsStore>().iter();
    // Bevy keeps the last 120 times, so none is from before this turn.
    let passes = passes.filter_map(|pass| {
        let name = pass.path().as_str().strip_prefix("render/")?;
        let name = name.strip_suffix("/elapsed_gpu")?;
        pass.measurement().filter(|last| last.time > began)?;
        Some((name.to_owned(), pass.average()?))
    });
    passes.collect()
}

/// How often the card is told to draw things in a picture, by how Bevy puts them together.
fn draws(app: &App) -> usize {
    let phases = app.sub_app(RenderApp).world();
    let phases = phases.resource::<ViewBinnedRenderPhases<Opaque3d>>();
    let phases = phases.values();
    let draws = phases.map(|phase| phase.multidrawable_meshes.len() + phase.batchable_meshes.len());
    draws.sum()
}

fn middle(mut times: Vec<f64>) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn main() {
    let size = std::env::args().skip(1).find_map(|word| {
        let (width, height) = word.split_once('x')?;
        Some([width.parse().ok()?, height.parse().ok()?])
    });
    let [width, height] = size.unwrap_or([1920, 1080]);
    let Some(name) = adapter() else {
        println!("no graphics driver was found, so nothing was drawn and nothing was measured");
        return;
    };
    let made_up = MadeUpWorld::of(&[&Room]).and("Halls.esp", plugin());
    let made_up = made_up.with_files(files());
    let mut app = App::new();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(TICK));
    let target = Target::Memory { width, height };
    let _folder = world::show(&mut app, target, &made_up, &Room);
    app.add_plugins((DiagnosticsPlugin, RenderDiagnosticsPlugin));
    app.finish();
    app.cleanup();
    let info = app.world().resource::<RenderAdapterInfo>();
    println!("{name}, driver {}, {width} by {height}", info.driver_info);
    // The boxes fill the picture from its top to its bottom.
    app.insert_resource(CameraState {
        place: Vec3::Z * 13.0,
        field_of_view: 1.4,
        ..CameraState::default()
    });
    for shines in [false, true] {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        let set = settings.set("graphics.specular", SettingValue::Bool(shines));
        set.expect("the switch is there");
        let shine = if shines {
            "with shine"
        } else {
            "without shine"
        };
        let mut times: [BTreeMap<String, Vec<f64>>; 2] = Default::default();
        let mut told = [BTreeSet::new(), BTreeSet::new()];
        for _ in 0..TURNS {
            for (at, hall) in [PLAIN, WHOLE].into_iter().enumerate() {
                enter(&mut app, hall);
                for (pass, time) in turn(&mut app) {
                    times[at].entry(pass).or_default().push(time);
                }
                told[at].insert(draws(&app));
            }
        }
        println!("\n{shine}: colours alone, every texture, and the difference, in milliseconds");
        let [plain, whole] = times;
        let mut all = [0.0; 2];
        for (pass, times) in whole {
            let before = plain.get(&pass).cloned().map_or(0.0, middle);
            let now = middle(times);
            all = [all[0] + before, all[1] + now];
            if (now - before).abs() > 0.002 {
                println!("  {pass}: {before:.3}, {now:.3}, {:+.3}", now - before);
            }
        }
        println!(
            "  the card in all: {:.3}, {:.3}, {:+.3}",
            all[0],
            all[1],
            all[1] - all[0]
        );
        println!("  told to draw: {told:?} times");
    }
    compare_with_the_normals(&mut app);
}

/// What the pictures of the normals and of the movement cost when every part has bumps. No part asks for them otherwise.
fn compare_with_the_normals(app: &mut App) {
    let mut times: [Vec<f64>; 2] = Default::default();
    for _ in 0..TURNS {
        for (asks, times) in [false, true].into_iter().zip(&mut times) {
            let world = app.world_mut();
            let mut needs = world.resource_mut::<CameraNeeds>();
            (needs.normals, needs.movement) = (asks, asks);
            let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
            let camera = cameras.single(world).expect("there is one");
            let mut camera = world.entity_mut(camera);
            camera.remove::<(NormalPrepass, MotionVectorPrepass)>();
            enter(app, WHOLE);
            let passes = turn(app).into_iter();
            let ours = |pass: &str| pass.contains("prepass") || pass == "main_opaque_pass_3d";
            times.push(passes.filter(|(pass, _)| ours(pass)).map(|one| one.1).sum());
        }
    }
    let [none, both] = times.map(middle);
    println!(
        "\nevery texture, without the normals and the movement and with both: {none:.3}, {both:.3}, {:+.3}",
        both - none
    );
}
