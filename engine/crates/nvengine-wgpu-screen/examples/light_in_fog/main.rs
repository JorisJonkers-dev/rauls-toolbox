// SPDX-License-Identifier: GPL-3.0-only

//! Measures the light in dust and fog: how far each way to draw it is from the exact picture, how much grain it has, and how long
//! the graphics card takes. No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-wgpu-screen --example light_in_fog -- <folder>`. [`HELP`] has the words
//! that can follow.
//!
//! The exact picture is drawn with 1,024 steps for each pixel. `steps-32` and `steps-64` are the volumetric fog of Bevy with a
//! jitter, as the engine had it before it had a pass of its own. That one is no measure for the exact picture, however many steps it
//! has: it takes the distance straight ahead for the length of the way, so beside the middle of the picture its fog ends before the
//! wall. With a very narrow field of view both agree.
//!
//! A card that has little to do lowers its clock, and then everything takes longer. To compare times, let a second one of these keep
//! it busy: `light_in_fog <other folder> ways=exact sizes=2560x1440 times=100000`.

mod compare;
#[path = "../two_looks/made_up.rs"]
mod made_up;
#[path = "../two_looks/png.rs"]
mod png;
mod scenes;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bevy::app::{PreUpdate, Update};
use bevy::camera::Camera;
use bevy::color::{Color, LinearRgba};
use bevy::diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::light::{
    DirectionalLight, FogVolume, GlobalAmbientLight, VolumetricFog, VolumetricLight,
};
use bevy::math::Quat;
use bevy::pbr::VolumetricFogPlugin;
use bevy::render::RenderApp;
use bevy::render::render_resource::PollType;
use bevy::render::renderer::RenderDevice;
use bevy::transform::components::Transform;
use compare::{Errors, Exact, Light};
use made_up::{MadeUp, looks};
use nvengine_render::{CameraState, Scene as Frame};
use nvengine_render_wgpu::adapter;
use nvengine_settings::SettingValue;
use nvengine_testkit::places::Street;
use nvengine_wgpu_screen::air::{Fineness, FogBox, VOLUMETRIC_LIGHTING, brighter};
use nvengine_wgpu_seam::{PartSystems, SceneCamera};
use scenes::{SCENES, Scene};

const HELP: &str = "\
light_in_fog <folder> [<word>=<value>]...
Writes each scene as a picture for each way into the folder, and says how far a way is from the exact picture.
scenes=roof,gap   only these scenes
ways=high,ultra   only these ways, of high and ultra (the setting), exact, and steps-32 and steps-64 (Bevy, as it was before)
grids=160x90x64   also grids with so many cells to the right, down and ahead
size=1600x900     how large the pictures are
times=120         says how long the card takes instead, as the middle of so many pictures, at sizes= one or more";

/// The name under which the pass is timed, that of Bevy as well as ours.
const PASS: &str = "volumetric_lighting";

/// So many pictures are drawn before one is timed.
const WARM: usize = 60;

/// So many pictures of each scene follow each other.
const PICTURES: usize = 4;

/// How to draw the light in the fog.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    /// As the setting with this word does it.
    Setting(&'static str),
    /// By Bevy, with so many steps, which begin anywhere within about one step.
    Bevy(u32),
    /// By our pass, but this finely.
    Ours(Fineness),
}

const OFF: Way = Way::Setting("off");

/// So many steps for each pixel are exact.
const EXACT: Way = Way::Ours(Fineness::Pixels(1024));

const WAYS: [(&str, Way); 6] = [
    ("off", OFF),
    ("exact", EXACT),
    ("high", Way::Setting("high")),
    ("ultra", Way::Setting("ultra")),
    ("steps-32", Way::Bevy(32)),
    ("steps-64", Way::Bevy(64)),
];

/// What Bevy has to draw now.
#[derive(Resource, Default)]
// state: presentation
struct ByBevy(Option<u32>);

/// Whether the camera draws in every update. Else it does so only when a picture is asked for.
#[derive(Resource, Default)]
// state: presentation
struct Always(bool);

#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn draw_always(
    always: Res<'_, Always>,
    mut cameras: Query<'_, '_, &mut Camera, With<SceneCamera>>,
) {
    for mut camera in &mut cameras {
        camera.is_active |= always.0;
    }
}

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
    frame: Res<'_, Frame>,
    cameras: Query<'_, '_, Entity, With<SceneCamera>>,
    lights: Query<'_, '_, Entity, With<DirectionalLight>>,
    boxes: Query<'_, '_, &FogBox>,
    old: Query<'_, '_, Entity, With<Copied>>,
) {
    for old in &old {
        commands.entity(old).despawn();
    }
    let Some(steps) = way.0 else {
        // Bevy stops only while the camera still has its part and no light has one.
        for light in &lights {
            commands.entity(light).remove::<VolumetricLight>();
        }
        return;
    };
    let brighter = frame.frame().sky.as_deref().map_or(0.0, brighter);
    let longest = boxes.iter().map(|fog| fog.size.length());
    let longest = longest.fold(0.0, f32::max);
    #[allow(clippy::cast_precision_loss, reason = "there are few steps")]
    let step = longest / 2.0 / steps as f32;
    for camera in &cameras {
        commands.entity(camera).insert(VolumetricFog {
            step_count: steps,
            jitter: step,
            ambient_intensity: 0.0,
            ..VolumetricFog::default()
        });
    }
    for light in &lights {
        commands.entity(light).insert(VolumetricLight);
    }
    for fog in &boxes {
        let [red, green, blue] = fog.colour.to_array();
        // The last two are what our pass has too.
        let volume = FogVolume {
            fog_color: Color::from(LinearRgba::rgb(red, green, blue)),
            density_factor: fog.density,
            absorption: 0.0,
            scattering: 1.0,
            scattering_asymmetry: 0.55,
            light_intensity: brighter,
            ..FogVolume::default()
        };
        let place = Transform::from_translation(fog.place).with_scale(fog.size);
        commands.spawn((Copied, volume, place));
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
            // The example measures, so it asks the card for the times of its passes; a program of a player does not.
            app.add_plugins(nvengine_wgpu_screen::PassTimesPlugin);
            if !app.is_plugin_added::<VolumetricFogPlugin>() {
                app.add_plugins(VolumetricFogPlugin);
            }
            app.init_resource::<ByBevy>()
                .init_resource::<Always>()
                .add_systems(PreUpdate, draw_always)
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
        let light = frame.sky.as_ref().expect("the sky is real").light;
        // The blocks have a material of Bevy, which does not know the light around that the materials of the engine get.
        let [red, green, blue] = light.around.to_array();
        world.insert_resource(GlobalAmbientLight {
            color: Color::from(LinearRgba::rgb(red, green, blue)),
            brightness: 1.0,
            ..GlobalAmbientLight::default()
        });
        (self.things, self.camera) = (scene.build)(world, light.from);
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
        let (word, fineness, by_bevy) = match way {
            Way::Setting(word) => (word, None, None),
            Way::Ours(fineness) => ("high", Some(fineness), None),
            Way::Bevy(steps) => ("off", None, Some(steps)),
        };
        if let Some(fineness) = fineness {
            self.made_up.app.insert_resource(fineness);
        } else {
            self.made_up.app.world_mut().remove_resource::<Fineness>();
        }
        let word = SettingValue::Text(word.to_owned());
        let set = self.made_up.set(VOLUMETRIC_LIGHTING.name(), word);
        set.expect("it is one of the words");
        self.made_up.app.insert_resource(ByBevy(by_bevy));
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
        // The card needs some pictures to get to the speed that it stays at.
        self.made_up.app.insert_resource(Always(true));
        let mut times = Vec::new();
        let mut newest = None;
        for number in 0_usize.. {
            self.turn(scene.turns * f32::from(u16::try_from(number).unwrap_or(0)));
            let app = &mut self.made_up.app;
            app.update();
            // The times come some pictures later, and only when somebody asks the card.
            let device = app.sub_app(RenderApp).world().resource::<RenderDevice>();
            let _ = device.poll(PollType::Poll);
            let store = app.world().resource::<DiagnosticsStore>();
            let time = store.get(&path).and_then(Diagnostic::measurement);
            if let Some(time) = time.filter(|time| Some(time.time) != newest) {
                newest = Some(time.time);
                times.push(time.value);
            }
            if times.len() == count + WARM || number > 10 * (count + WARM) {
                break;
            }
        }
        self.made_up.app.insert_resource(Always(false));
        times.drain(..WARM.min(times.len()));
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

/// The ways whose names are meant.
fn ways(is_meant: impl Fn(&str) -> bool) -> Vec<(String, Way)> {
    let meant = WAYS.into_iter().filter(|(name, _)| is_meant(name));
    meant.map(|(name, way)| (name.to_owned(), way)).collect()
}

/// Numbers with an x between them, when there are so many.
fn numbers<const COUNT: usize>(text: &str) -> Option<[u32; COUNT]> {
    let numbers: Option<Vec<u32>> = text.split('x').map(|one| one.parse().ok()).collect();
    numbers?.try_into().ok()
}

/// What the words ask for.
struct Asked {
    folder: PathBuf,
    scenes: Vec<&'static Scene>,
    ways: Vec<(String, Way)>,
    sizes: Vec<[u32; 2]>,
    times: Option<usize>,
}

impl Asked {
    fn of(folder: &Path, words: &[String]) -> Result<Self, Box<dyn Error>> {
        let mut asked = Self {
            folder: folder.to_owned(),
            scenes: SCENES.iter().collect(),
            ways: ways(|name| !["off", "exact"].contains(&name)),
            sizes: vec![[1600, 900]],
            times: None,
        };
        for word in words {
            let (name, value) = word.split_once('=').ok_or("a word has no value")?;
            let has = |name: &str| value.split(',').any(|one| one == name);
            match name {
                "scenes" => asked.scenes.retain(|scene| has(scene.name)),
                "ways" => asked.ways = ways(has),
                "grids" => {
                    for grid in value.split(',') {
                        let sides = numbers(grid).ok_or("a grid is 160x90x64")?;
                        let way = Way::Ours(Fineness::Grid(sides));
                        asked.ways.push((grid.to_owned(), way));
                    }
                }
                "size" | "sizes" => {
                    let sizes = value.split(',').map(numbers);
                    let sizes: Option<_> = sizes.collect();
                    asked.sizes = sizes.ok_or("a size is 1600x900")?;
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
        let without = bench.pictures(scene, OFF);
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
