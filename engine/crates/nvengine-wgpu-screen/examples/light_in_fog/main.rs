// SPDX-License-Identifier: GPL-3.0-only

//! Measures the light in dust and fog: how far each way to draw it is from the exact picture, how much grain it has, and how long
//! the graphics card takes. No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-wgpu-screen --example light_in_fog -- <folder>`. [`HELP`] has the words
//! that can follow.
//!
//! The exact picture is, for now, drawn by the volumetric fog of Bevy with 1,024 steps for each pixel. It takes the distance
//! straight ahead for the length of the way, so beside the middle of the picture its fog ends before the wall. A pass of our own
//! takes its place. The same with 32 and with 64 steps and a jitter is what the engine does now.

mod compare;
#[path = "../two_looks/made_up.rs"]
mod made_up;
#[path = "../two_looks/png.rs"]
mod png;
mod scenes;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bevy::app::{App, Update};
use bevy::color::{Color, LinearRgba};
use bevy::diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::light::{DirectionalLight, FogVolume, VolumetricFog, VolumetricLight};
use bevy::math::Quat;
use bevy::pbr::VolumetricFogPlugin;
use bevy::transform::components::Transform;
use compare::{Errors, Exact, Light};
use made_up::{MadeUp, looks};
use nvengine_render::{CameraState, Scene as Frame};
use nvengine_render_wgpu::adapter;
use nvengine_settings::SettingValue;
use nvengine_testkit::places::Street;
use nvengine_wgpu_screen::air::{FogBox, VOLUMETRIC_LIGHTING};
use nvengine_wgpu_seam::{PartSystems, SceneCamera};
use scenes::{SCENES, Scene};

const HELP: &str = "\
light_in_fog <folder> [<word>=<value>]...
Writes each scene as a picture for each way into the folder, and says how far a way is from the exact picture.
scenes=roof,gap   only these scenes
ways=high,ultra   only these ways, of off, high and ultra (the setting), and steps-32 and steps-64 (Bevy, as it was before)
size=1600x900     how large the pictures are
times=120         says how long the card takes instead, as the middle of so many pictures, at sizes= one or more";

/// The name under which the pass is timed, that of Bevy as well as ours.
const PASS: &str = "volumetric_lighting";

/// So many pictures of each scene follow each other.
const PICTURES: usize = 4;

/// How to draw the light in the fog.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    /// As the setting with this word does it.
    Setting(&'static str),
    /// By Bevy, with so many steps, which begin anywhere within about one step or not.
    Bevy { steps: u32, has_jitter: bool },
}

const EXACT: Way = Way::Bevy {
    steps: 1024,
    has_jitter: false,
};

const WAYS: [(&str, Way); 5] = [
    ("off", Way::Setting("off")),
    ("high", Way::Setting("high")),
    ("ultra", Way::Setting("ultra")),
    ("steps-32", before(32)),
    ("steps-64", before(64)),
];

/// What the engine did before it had a pass of its own.
const fn before(steps: u32) -> Way {
    Way::Bevy {
        steps,
        has_jitter: true,
    }
}

/// What Bevy has to draw now.
#[derive(Resource, Default)]
// state: presentation
struct ByBevy(Option<(u32, bool)>);

/// A box of fog as Bevy has it, of our box.
#[derive(Component)]
// state: presentation
struct Copied;

/// Gives Bevy what it needs, and takes it away again. It comes after the effect, which has its own mind about these components.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn by_bevy(
    mut commands: Commands<'_, '_>,
    way: Res<'_, ByBevy>,
    cameras: Query<'_, '_, Entity, With<SceneCamera>>,
    lights: Query<'_, '_, Entity, With<DirectionalLight>>,
    boxes: Query<'_, '_, &FogBox>,
    old: Query<'_, '_, Entity, With<Copied>>,
) {
    for old in &old {
        commands.entity(old).despawn();
    }
    let Some((steps, has_jitter)) = way.0 else {
        return;
    };
    let longest = boxes.iter().map(|fog| fog.size.length());
    let longest = longest.fold(0.0, f32::max);
    #[allow(clippy::cast_precision_loss, reason = "there are few steps")]
    let step = longest / 2.0 / steps as f32;
    for camera in &cameras {
        commands.entity(camera).insert(VolumetricFog {
            step_count: steps,
            jitter: if has_jitter { step } else { 0.0 },
            ambient_intensity: 0.0,
            ..VolumetricFog::default()
        });
    }
    for light in &lights {
        commands.entity(light).insert(VolumetricLight);
    }
    for fog in &boxes {
        let [red, green, blue] = fog.colour.to_array();
        // The last two are what our pass has for every box.
        let volume = FogVolume {
            fog_color: Color::from(LinearRgba::rgb(red, green, blue)),
            density_factor: fog.density,
            absorption: 0.0,
            scattering: 1.0,
            scattering_asymmetry: 0.55,
            light_intensity: 8.0,
            ..FogVolume::default()
        };
        let place = Transform::from_translation(fog.place).with_scale(fog.size);
        commands.spawn((Copied, volume, place));
    }
}

/// Takes from the camera what only Bevy's way needs. The effect does the same as long as it uses it itself.
fn clear(app: &mut App) {
    let world = app.world_mut();
    let mut cameras = world.query_filtered::<Entity, With<VolumetricFog>>();
    let cameras: Vec<_> = cameras.iter(world).collect();
    for camera in cameras {
        world.entity_mut(camera).remove::<VolumetricFog>();
    }
}

struct Bench {
    made_up: MadeUp,
    size: [u32; 2],
    camera: Transform,
    things: Vec<Entity>,
}

impl Bench {
    fn new(size: [u32; 2]) -> Self {
        let made_up = MadeUp::new(size, &Street, |app| {
            looks(app);
            if !app.is_plugin_added::<VolumetricFogPlugin>() {
                app.add_plugins(VolumetricFogPlugin);
            }
            app.init_resource::<ByBevy>()
                .add_systems(Update, by_bevy.after(PartSystems));
        });
        Self {
            made_up,
            size,
            camera: Transform::IDENTITY,
            things: Vec::new(),
        }
    }

    fn show(&mut self, scene: &Scene) {
        for thing in self.things.drain(..) {
            self.made_up.app.world_mut().despawn(thing);
        }
        self.made_up.at(scene.at.0, scene.at.1);
        self.made_up.app.update();
        let world = self.made_up.app.world_mut();
        let frame = world.resource::<Frame>().frame();
        let sun = frame.sky.as_ref().expect("the sky is real").light.from;
        (self.things, self.camera) = (scene.build)(world, sun);
        self.turn(0.0);
        // The light follows the sky one frame later.
        self.made_up.app.update();
    }

    /// Turns the camera so many degrees to the right of where the scene has it.
    fn turn(&mut self, degrees: f32) {
        let mut camera = self.made_up.app.world_mut().resource_mut::<CameraState>();
        camera.place = self.camera.translation;
        camera.rotation = Quat::from_rotation_y(-degrees.to_radians()) * self.camera.rotation;
    }

    fn go(&mut self, way: Way) {
        let (word, by_bevy) = match way {
            Way::Setting(word) => (word, None),
            Way::Bevy { steps, has_jitter } => ("off", Some((steps, has_jitter))),
        };
        let word = SettingValue::Text(word.to_owned());
        let set = self.made_up.set(VOLUMETRIC_LIGHTING.name(), word);
        set.expect("it is one of the words");
        self.made_up.app.insert_resource(ByBevy(by_bevy));
        clear(&mut self.made_up.app);
    }

    /// Pictures that follow each other.
    fn pictures(&mut self, scene: &Scene, way: Way) -> Vec<Light> {
        self.go(way);
        // Whatever a way remembers of the pictures before must have been drawn by it.
        for number in 0..8_u8 {
            self.turn(scene.turns * (f32::from(number) - 8.0));
            let _ = self.made_up.picture();
        }
        let pictures = (0..PICTURES).map(|number| {
            self.turn(scene.turns * f32::from(u8::try_from(number).unwrap_or(0)));
            Light::of(&self.made_up.picture(), self.size)
        });
        pictures.collect()
    }

    /// The middle of the times of so many pictures, in milliseconds.
    fn time(&mut self, scene: &Scene, way: Way, count: usize) -> Option<f64> {
        self.go(way);
        self.turn(0.0);
        let _ = self.made_up.picture();
        let path = DiagnosticPath::from_components(["render", PASS, "elapsed_gpu"]);
        let app = &mut self.made_up.app;
        let store = app.world_mut().resource_mut::<DiagnosticsStore>();
        if let Some(pass) = store.into_inner().get_mut(&path) {
            pass.clear_history();
        }
        // The times come some frames later, and the card needs some to be at its usual speed.
        let mut times = Vec::new();
        for number in 0..count + 40 {
            self.turn(scene.turns * f32::from(u16::try_from(number).unwrap_or(0)));
            let app = &mut self.made_up.app;
            app.update();
            let store = app.world().resource::<DiagnosticsStore>();
            let time = store.get(&path).and_then(Diagnostic::value);
            times.extend(time.filter(|_| number >= 40));
        }
        times.sort_by(f64::total_cmp);
        times.get(times.len() / 2).copied()
    }
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let Some((folder, words)) = words.split_first() else {
        eprintln!("{HELP}");
        return ExitCode::FAILURE;
    };
    let Some(adapter) = adapter() else {
        eprintln!("There is nothing to draw with: no graphics driver was found.");
        return ExitCode::FAILURE;
    };
    println!("Drawing with {adapter}.");
    match Asked::of(Path::new(folder), words).and_then(|asked| asked.run()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}\n{HELP}");
            ExitCode::FAILURE
        }
    }
}

/// What the words ask for.
struct Asked {
    folder: PathBuf,
    scenes: Vec<&'static Scene>,
    ways: Vec<(&'static str, Way)>,
    sizes: Vec<[u32; 2]>,
    times: Option<usize>,
}

impl Asked {
    fn of(folder: &Path, words: &[String]) -> Result<Self, Box<dyn Error>> {
        let mut asked = Self {
            folder: folder.to_owned(),
            scenes: SCENES.iter().collect(),
            ways: WAYS
                .into_iter()
                .filter(|(name, _)| *name != "off")
                .collect(),
            sizes: vec![[1600, 900]],
            times: None,
        };
        for word in words {
            let (name, value) = word.split_once('=').ok_or("a word has no value")?;
            let has = |name: &str| value.split(',').any(|one| one == name);
            match name {
                "scenes" => asked.scenes.retain(|scene| has(scene.name)),
                "ways" => asked.ways = WAYS.into_iter().filter(|(name, _)| has(name)).collect(),
                "size" | "sizes" => {
                    let sizes = value.split(',').map(|size| {
                        let (width, height) = size.split_once('x').ok_or("a size is 1600x900")?;
                        Ok::<_, Box<dyn Error>>([width.parse()?, height.parse()?])
                    });
                    asked.sizes = sizes.collect::<Result<_, _>>()?;
                }
                "times" => asked.times = Some(value.parse()?),
                _ => return Err(format!("there is no word {name}").into()),
            }
        }
        Ok(asked)
    }

    fn run(&self) -> Result<(), Box<dyn Error>> {
        std::fs::create_dir_all(&self.folder)?;
        for size in &self.sizes {
            println!("\n{} by {} pixels", size[0], size[1]);
            let mut bench = Bench::new(*size);
            for scene in &self.scenes {
                println!("\n{}: {}", scene.name, scene.about);
                bench.show(scene);
                match self.times {
                    Some(count) => self.time(&mut bench, scene, count),
                    None => self.compare(&mut bench, scene)?,
                }
            }
        }
        Ok(())
    }

    fn time(&self, bench: &mut Bench, scene: &Scene, count: usize) {
        for (name, way) in &self.ways {
            match bench.time(scene, *way, count) {
                Some(time) => println!("{name:>10}  {time:.3} ms"),
                None => println!("{name:>10}  not measured"),
            }
        }
    }

    fn compare(&self, bench: &mut Bench, scene: &Scene) -> Result<(), Box<dyn Error>> {
        let without = bench.pictures(scene, Way::Setting("off"));
        let exact = bench.pictures(scene, EXACT);
        self.write(scene, "exact", bench.size, &exact)?;
        let pairs = without.into_iter().zip(exact);
        let pairs = pairs.map(|(without, exact)| Exact { without, exact });
        let exact: Vec<_> = pairs.collect();
        println!("       way    mean  at edges  worst 1%   grain");
        for (name, way) in &self.ways {
            let pictures = bench.pictures(scene, *way);
            self.write(scene, name, bench.size, &pictures)?;
            let Errors {
                mean,
                at_edges,
                worst,
                grain,
            } = Errors::of(&pictures, &exact);
            println!("{name:>10}  {mean:>6.3}  {at_edges:>8.3}  {worst:>8.3}  {grain:>6.3}");
        }
        Ok(())
    }

    /// Writes the last of the pictures into the folder.
    fn write(
        &self,
        scene: &Scene,
        way: &str,
        size: [u32; 2],
        pictures: &[Light],
    ) -> Result<(), Box<dyn Error>> {
        let file = self.folder.join(format!("{}-{way}.png", scene.name));
        let last = pictures.last().ok_or("nothing was drawn")?;
        std::fs::write(file, png::png(size, &last.pixels))?;
        Ok(())
    }
}
