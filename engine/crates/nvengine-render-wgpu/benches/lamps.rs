// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of a cell with 1,000 lamps: `cargo bench -p nvengine-render-wgpu --bench lamps` in `engine/`.
//!
//! The cell is a hall of 160 by 100 metres that code makes up, with a lamp every four metres, each of which reaches five. One in
//! ten flickers. Beside it is the same hall with a thing without a model and without light in the place of each lamp. The camera stands before the wall in the east, so far that 100 lamps
//! are in the picture, and once in the west, from where it sees all of them. A place of a surface is reached by three or four
//! lamps, and the picture is full of surfaces.
//!
//! What the lamps cost is the difference between the two halls: on the graphics card as Bevy times its passes, and for the
//! processor in three parts, without the wait for the card. The halls take turns, so what else the machine does falls on both. The aims are in
//! `docs/design/original-places.md`, "The budget", in the row of the lamps. Not run in CI (docs/testing.md); the numbers in the
//! README come from here. The words after `--` can be `1280x800` for another size of the picture.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::app::{App, First, Last, MainScheduleOrder, PostUpdate};
use bevy::diagnostic::{Diagnostic, DiagnosticsPlugin, DiagnosticsStore};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleLabel};
use bevy::ecs::system::Res;
use bevy::math::{Quat, Vec3};
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::time::TimeUpdateStrategy;
use nvdata_nif::model::{Model, ModelPart};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_loop::RunningGame;
use nvengine_render::{CameraState, Scene};
use nvengine_render_wgpu::{Picture, Target, adapter};
use nvengine_settings::{SettingValue, Settings};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{Place, Room};
use nvengine_testkit::things::UNSEEN;
use nvengine_world::CameraSpace;
use nvengine_world::axes::to_plugin;
use nvsim_actors::commands::join;
use nvsim_actors::{ActorCommand, CharacterId, FIRST};
use nvsim_core::CommandSource;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

#[path = "../examples/first_picture/world.rs"]
mod world;

/// The slot of the plugin.
const SLOT: u32 = 1;
const HALL: u32 = 1;
const DARK_HALL: u32 = 2;
const WALLS: u32 = 3;
/// The records of the lamps: one that is steady and one that flickers.
const STEADY: u32 = 4;
const FLICKERS: u32 = 5;
/// Something that is in the world like a lamp, and gives no light.
const DARK: u32 = 6;

/// How many lamps there are to the east and to the south, and how far one is from the next in metres.
const LAMPS: [u16; 2] = [40, 25];
const APART: f32 = 4.0;
/// How high they hang, and how high the hall is.
const HANGS: f32 = 2.6;
const HIGH: f32 = 3.5;
const RADIUS: u32 = 5 * 70;

/// How many lamps shall be in the picture.
const IN_VIEW: usize = 100;
/// So many frames are counted, after so many that are not.
const FRAMES: usize = 200;
const BEFORE: usize = 60;
/// So many times each hall has its turn.
const TURNS: usize = 4;
const TICK: Duration = Duration::from_micros(8_333);

/// When the parts of a frame began and ended.
#[derive(Resource, Clone, Default)]
// state: presentation
struct Clock(Arc<Mutex<[Option<Instant>; 4]>>);

impl Clock {
    fn hit(&self, at: usize) {
        self.0.lock().unwrap()[at] = Some(Instant::now());
    }

    /// The time of each part of [`PARTS`].
    fn times(&self) -> [Duration; 3] {
        let [first, between, last, drawn] = self.0.lock().unwrap().map(Option::unwrap);
        [between - first, last - between, drawn - last]
    }
}

/// What the processor does in a frame.
const PARTS: [&str; 3] = [
    "from the rows to the lamps",
    "what Bevy does with them",
    "drawing",
];

/// Between the systems of the engine and those of Bevy that work on what is there now.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Between;

fn half() -> [f32; 2] {
    LAMPS.map(|count| f32::from(count) * APART / 2.0)
}

fn lamps() -> impl Iterator<Item = Vec3> {
    let [east, south] = half();
    let grid = (0..LAMPS[1]).flat_map(|row| (0..LAMPS[0]).map(move |column| [column, row]));
    grid.map(move |at| {
        let [x, z] = at.map(|at| (f32::from(at) + 0.5) * APART);
        Vec3::new(x - east, HANGS, z - south)
    })
}

/// A side of the hall, as seen from within: white, without a texture.
fn side(way: Vec3, right: Vec3, middle: Vec3, half: [f32; 2]) -> ModelPart {
    let (right, up) = (right * half[0], way.cross(right) * half[1]);
    let corners = [-right - up, right - up, right + up, -right + up];
    ModelPart {
        positions: corners.map(|corner| to_plugin(middle + corner)).into(),
        normals: Some(vec![[way.x, -way.z, way.y]; 4]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        ..ModelPart::default()
    }
}

/// The file of the walls, the floor and the ceiling.
fn walls() -> (String, Vec<u8>) {
    let [east, south] = half();
    let up = HIGH / 2.0;
    let parts = vec![
        side(Vec3::Y, Vec3::X, Vec3::ZERO, [east, south]),
        side(Vec3::NEG_Y, Vec3::X, Vec3::Y * HIGH, [east, south]),
        side(Vec3::NEG_X, Vec3::Z, Vec3::new(east, up, 0.0), [south, up]),
        side(Vec3::X, Vec3::NEG_Z, Vec3::new(-east, up, 0.0), [south, up]),
        side(
            Vec3::NEG_Z,
            Vec3::NEG_X,
            Vec3::new(0.0, up, south),
            [east, up],
        ),
        side(Vec3::Z, Vec3::X, Vec3::new(0.0, up, -south), [east, up]),
    ];
    let left_out = Vec::new();
    let file = Model { parts, left_out }.to_file();
    let bytes = file.and_then(|file| file.write()).expect("it is sound");
    ("meshes/made/hall.nif".to_owned(), bytes)
}

fn plugin() -> PluginFile {
    let lamp = |number: u32, marks: u32| {
        let data = [
            (-1_i32).to_le_bytes(),
            RADIUS.to_le_bytes(),
            [255, 214, 170, 0],
            marks.to_le_bytes(),
            1.0_f32.to_le_bytes(),
            90.0_f32.to_le_bytes(),
            [0; 4],
            [0; 4],
        ];
        RecordSpec::new(b"LIGH", number)
            .sub(b"DATA", &data.concat())
            .sub(b"FNAM", &0.4_f32.to_le_bytes())
    };
    // A little light from all sides, none from one side, and no fog.
    let colours = [[12, 12, 14, 0], [0; 4], [0; 4]].concat();
    let light = [colours, vec![0; 28]].concat();
    let cell = |number, things| {
        let record = RecordSpec::new(b"CELL", number).sub(b"DATA", &[1]);
        CellSpec::new(record.sub(b"XCLL", &light), things)
    };
    let hall = |number, bases: &[u32]| {
        let walls = world::thing(number, WALLS, Vec3::ZERO, [0.0; 3], 1.0);
        let hang = (number + 1..).zip(bases.iter().cycle()).zip(lamps());
        let hang = hang.map(|((number, base), at)| world::thing(number, *base, at, [0.0; 3], 1.0));
        std::iter::once(walls).chain(hang).collect()
    };
    let mut bases = [STEADY; 10];
    bases[9] = FLICKERS;
    PluginFile::new()
        .group(
            GroupSpec::top(b"LIGH")
                .record(lamp(STEADY, 0))
                .record(lamp(FLICKERS, 1 << 3)),
        )
        .group(
            GroupSpec::top(b"STAT")
                .record(object(WALLS).sub(b"MODL", b"made\\hall.nif\0"))
                .record(object(DARK)),
        )
        .group(inner_cells(vec![
            cell(HALL, hall(0x1000, &bases)),
            cell(DARK_HALL, hall(0x2000, &[DARK])),
        ]))
}

/// A camera at the height of the eyes that looks to the east, so many metres before the wall there.
fn before_the_wall(metres: f32) -> CameraState {
    CameraState {
        place: Vec3::new(half()[0] - metres, 1.7, 0.0),
        rotation: Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
        field_of_view: 0.9,
    }
}

/// How many lamps hang in the picture of this camera.
fn in_view(camera: &CameraState, [width, height]: [u32; 2]) -> usize {
    let up = (camera.field_of_view / 2.0).tan();
    #[expect(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    let aside = up * width as f32 / height as f32;
    let is_seen = |lamp: &Vec3| {
        let at = camera.rotation.inverse() * (*lamp - camera.place);
        at.z < 0.0 && at.x.abs() < -at.z * aside && at.y.abs() < -at.z * up
    };
    lamps().filter(is_seen).count()
}

/// The middle one, in milliseconds.
fn middle(times: &mut [Duration]) -> f64 {
    times.sort_unstable();
    times[times.len() / 2].as_secs_f64() * 1000.0
}

/// What a hall costs from one place, from all its turns.
#[derive(Default)]
struct Costs {
    /// Each pass on the graphics card by its name, with the sum of its times in milliseconds and how many turns had it.
    card: BTreeMap<String, (f64, u32)>,
    parts: [Vec<Duration>; 3],
}

impl Costs {
    /// The time of each pass, in milliseconds.
    fn passes(&self) -> impl Iterator<Item = (&str, f64)> {
        let passes = self.card.iter();
        passes.map(|(name, (sum, turns))| (name.as_str(), sum / f64::from(*turns)))
    }
}

struct Bench {
    app: App,
    clock: Clock,
}

impl Bench {
    /// Goes into a hall, and gives the longest time that the processor had for one frame until its lamps were there.
    fn enter(&mut self, cell: u32, camera: CameraState) -> Duration {
        let space = Space::Inside(id(SLOT, cell));
        let command = join::Command {
            player: FIRST,
            character: CharacterId(cell.into()),
            base: id(0, UNSEEN),
            space,
            at: to_plugin(Vec3::ZERO),
            around: 0,
        };
        let mut game = self.app.world_mut().resource_mut::<RunningGame>();
        game.send(CommandSource::Lab, ActorCommand::from(command))
            .expect("there is a number left");
        self.app
            .insert_resource(CameraSpace(Some(space)))
            .insert_resource(camera);
        let mut longest = Duration::ZERO;
        loop {
            let _ = Picture::at_once(&mut self.app);
            longest = longest.max(self.clock.times().iter().sum());
            if self.has_lamps() == (cell == HALL) {
                return longest;
            }
        }
    }

    /// Whether a lamp is in the scene. All of a hall come in one frame.
    fn has_lamps(&self) -> bool {
        let scene = self.app.world().resource::<Scene>().frame();
        scene.place.lamps.keys().next().is_some()
    }

    /// One turn of a hall. Its times come to those that are there.
    fn turn(&mut self, cell: u32, camera: CameraState, costs: &mut Costs) {
        self.enter(cell, camera);
        for _ in 0..BEFORE {
            let _ = Picture::at_once(&mut self.app);
        }
        for _ in 0..FRAMES {
            let _ = Picture::at_once(&mut self.app);
            for (part, time) in costs.parts.iter_mut().zip(self.clock.times()) {
                part.push(time);
            }
        }
        // Bevy keeps the last 120 times, so none is from before this turn.
        let passes = self.app.world().resource::<DiagnosticsStore>().iter();
        for pass in passes.filter(|pass| is_new(pass)) {
            let name = pass.path().as_str().strip_prefix("render/");
            let name = name.and_then(|name| name.strip_suffix("/elapsed_gpu"));
            if let (Some(name), Some(time)) = (name, pass.average()) {
                let (sum, turns) = costs.card.entry(name.to_owned()).or_default();
                *sum += time;
                *turns += 1;
            }
        }
    }

    /// Prints what both halls cost, each from the same place.
    fn compare(&mut self, camera: CameraState) {
        let [mut without, mut with] = [Costs::default(), Costs::default()];
        for _ in 0..TURNS {
            self.turn(DARK_HALL, camera, &mut without);
            self.turn(HALL, camera, &mut with);
        }
        let line = |name: &str, with: f64, without: f64| {
            let more = with - without;
            println!("  {name}: {more:.2} ms, from {without:.2} to {with:.2}");
        };
        for (name, time) in with.passes() {
            let before = without.passes().find(|(other, _)| *other == name);
            let before = before.map_or(0.0, |(_, time)| time);
            if (time - before).abs() > 0.002 {
                line(name, time, before);
            }
        }
        let [all_with, all_without] =
            [&with, &without].map(|costs| costs.passes().map(|(_, time)| time).sum());
        line("the card in all", all_with, all_without);
        for (at, name) in PARTS.into_iter().enumerate() {
            let [with, without] =
                [&mut with, &mut without].map(|costs| middle(&mut costs.parts[at]));
            line(name, with, without);
        }
    }
}

/// Whether the pass was timed in the last second.
fn is_new(pass: &Diagnostic) -> bool {
    pass.measurement()
        .is_some_and(|last| last.time.elapsed() < Duration::from_secs(1))
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let size = words.iter().find_map(|word| {
        let (width, height) = word.split_once('x')?;
        Some([width.parse().ok()?, height.parse().ok()?])
    });
    let size @ [width, height] = size.unwrap_or([1920, 1080]);
    let Some(name) = adapter() else {
        println!("no graphics driver was found, so nothing was drawn and nothing was measured");
        return;
    };

    let made_up = MadeUpWorld::of(&[&Room]).and("Hall.esp", plugin());
    let made_up = made_up.with_files([walls()]);
    let mut app = App::new();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(TICK));
    let target = Target::Memory { width, height };
    let _folder = world::show(&mut app, target, &made_up, &Room as &dyn Place);
    let clock = Clock::default();
    app.add_plugins((DiagnosticsPlugin, RenderDiagnosticsPlugin))
        .insert_resource(clock.clone())
        .add_systems(First, |clock: Res<'_, Clock>| clock.hit(0))
        .add_systems(Between, |clock: Res<'_, Clock>| clock.hit(1))
        .add_systems(Last, |clock: Res<'_, Clock>| clock.hit(2));
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_before(PostUpdate, Between);
    app.sub_app_mut(RenderApp)
        .insert_resource(clock.clone())
        .add_systems(
            Render,
            (|clock: Res<'_, Clock>| clock.hit(3)).after(RenderSystems::PostCleanup),
        );
    app.finish();
    app.cleanup();
    let info = app.world().resource::<RenderAdapterInfo>();
    println!("{name}, driver {}, {width} by {height}", info.driver_info);
    // The first frame of an app takes no time, so there is no tick in it.
    app.update();
    let mut bench = Bench { app, clock };

    let steps = (1..=160_u8).map(f32::from).map(before_the_wall);
    let near = steps
        .into_iter()
        .find(|camera| in_view(camera, size) >= IN_VIEW)
        .expect("there are enough lamps");
    let all = before_the_wall(2.0 * half()[0] - 0.5);
    for camera in [near, all] {
        println!(
            "\nwhat 1,000 lamps cost, {} of them in view:",
            in_view(&camera, size)
        );
        bench.compare(camera);
    }

    let come = [DARK_HALL, HALL, DARK_HALL, HALL].map(|cell| bench.enter(cell, near));
    println!(
        "\ninto the dark hall and the other one, twice, the longest frame of each: {come:.1?}"
    );
    let mut settings = bench.app.world_mut().resource_mut::<Settings>();
    let distance = SettingValue::Integer(60);
    settings
        .set("graphics.light-distance", distance)
        .expect("it is a setting");
    println!(
        "\nthe same with a light distance of 60 metres, {} in view:",
        in_view(&near, size)
    );
    bench.compare(near);
}
