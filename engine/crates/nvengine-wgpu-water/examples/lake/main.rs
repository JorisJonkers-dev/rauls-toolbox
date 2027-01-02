// SPDX-License-Identifier: GPL-3.0-only

//! Draws the made-up village at a lake into files, and measures what the water costs. No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-wgpu-water --example lake -- <folder>`. [`HELP`] has the words
//! that can follow.

mod made_up;
#[path = "../../../nvengine-wgpu-screen/examples/two_looks/png.rs"]
mod png;
mod shore;

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use bevy::diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore};
use bevy::math::{Quat, Vec3};
use made_up::MadeUp;
use nvengine_looks::{LOOK, Look, LooksPlugins, QUALITY, Quality};
use nvengine_render::CameraState;
use nvengine_render_wgpu::adapter;
use nvengine_settings::SettingValue;
use nvengine_testkit::places::Size;
use nvengine_wgpu_screen::PassTimesPlugin;
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_water::WaterPlugins;

const SIZE: [u32; 2] = [1600, 900];

const HELP: &str = "\
lake <folder> [<word>=<value>]...
Without words it writes water-noon.png, water-sunset.png and water-moon.png. The words are taken in their order:
  view=noon         also sunset and moon: goes there, at that time of the day
  day=10:19 at=16:30                 the month and the day of 2281, and the time
  x=0 y=1.6 z=108 side=0 up=0        where the camera is in metres, and how many degrees it is turned to the right and up
  seconds=20        for how long the waves have gone
  water=false       lets the lake out
  <setting>=<value> changes a setting, such as graphics.water-quality=low
  to=<name>         writes <name>.png with all that was said before it
  bench=<rounds>    measures on the graphics card what each step of the two settings costs there";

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
    match draw(Path::new(folder), words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}\n{HELP}");
            ExitCode::FAILURE
        }
    }
}

/// From where the lake is seen, and when.
#[derive(Debug, Clone, Copy)]
struct View {
    day: [u8; 2],
    at: [u8; 2],
    from: Vec3,
    side: f32,
    up: f32,
}

/// Each with its name.
const VIEWS: [(&str, View); 3] = [
    (
        "noon",
        View {
            day: [10, 19],
            at: [12, 0],
            from: Vec3::new(0.0, 1.4, 105.0),
            side: 0.0,
            up: 0.0,
        },
    ),
    (
        "sunset",
        View {
            day: [10, 19],
            at: [16, 30],
            from: Vec3::new(98.0, 1.5, 28.0),
            side: -100.0,
            up: 0.0,
        },
    ),
    // The moon is full.
    (
        "moon",
        View {
            day: [10, 27],
            at: [18, 0],
            from: Vec3::new(-49.0, 1.4, 88.0),
            side: 62.0,
            up: 0.0,
        },
    ),
];

fn draw(folder: &Path, words: &[String]) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(folder)?;
    let size = Size {
        cells_around: 10,
        pixels: 512,
    };
    let mut made_up = MadeUp::new(SIZE, size, |app| {
        app.add_plugins((LooksPlugins, ScreenPlugins, WaterPlugins, PassTimesPlugin));
    });
    made_up.fill(true);
    let text = |word: &str| SettingValue::Text(word.to_owned());
    made_up.set(LOOK.name(), text(Look::Beautiful.name()))?;
    made_up.set(QUALITY.name(), text(Quality::High.name()))?;
    made_up.waves(Duration::from_secs(20));
    let (_, mut view) = VIEWS[0];
    if words.is_empty() {
        for (name, view) in VIEWS {
            view.show(&mut made_up);
            write(&mut made_up, folder, &format!("water-{name}"))?;
        }
    }
    let pair = |value: &str| -> Result<[u8; 2], Box<dyn Error>> {
        let (one, other) = value.split_once(':').ok_or("two numbers with a colon")?;
        Ok([one.parse()?, other.parse()?])
    };
    for word in words {
        let (name, value) = word.split_once('=').ok_or("a word has no value")?;
        match name {
            "view" => {
                let known = VIEWS.iter().find(|(name, _)| *name == value);
                view = known.ok_or("there is no such view")?.1;
            }
            "day" => view.day = pair(value)?,
            "at" => view.at = pair(value)?,
            "x" => view.from.x = value.parse()?,
            "y" => view.from.y = value.parse()?,
            "z" => view.from.z = value.parse()?,
            "side" => view.side = value.parse()?,
            "up" => view.up = value.parse()?,
            "seconds" => made_up.waves(Duration::try_from_secs_f64(value.parse()?)?),
            "water" => made_up.fill(value.parse()?),
            "to" => {
                view.show(&mut made_up);
                write(&mut made_up, folder, value)?;
            }
            "bench" => {
                view.show(&mut made_up);
                bench(&mut made_up, value.parse()?)?;
            }
            _ => made_up.set(name, setting(value))?,
        }
    }
    Ok(())
}

impl View {
    /// Goes there.
    fn show(self, made_up: &mut MadeUp) {
        made_up.at(self.day, self.at);
        let mut camera = made_up.app.world_mut().resource_mut::<CameraState>();
        camera.place = self.from;
        camera.field_of_view = 55.0_f32.to_radians();
        camera.rotation = Quat::from_rotation_y(-self.side.to_radians())
            * Quat::from_rotation_x(self.up.to_radians());
    }
}

fn write(made_up: &mut MadeUp, folder: &Path, name: &str) -> Result<(), Box<dyn Error>> {
    let picture = made_up.picture();
    let pixels = picture.pixels().map(|(_, [r, g, b, _])| [r, g, b]);
    let file = folder.join(format!("{name}.png"));
    std::fs::write(&file, png::png(SIZE, &pixels.collect::<Vec<_>>()))?;
    println!("{}", file.display());
    Ok(())
}

/// The passes that the water needs: the whole mirror image, the surface, and the picture of the depths. With the mirror image there
/// are two of the last one, so its time counts only where the sky alone is mirrored.
const PASSES: [&str; 3] = ["water_mirror", "main_transmissive_pass_3d", "early prepass"];
/// So many frames each step gets in a round. The times of the last 120 are kept.
const FRAMES: usize = 200;

/// Tells for each step of the two settings how long the graphics card takes for the water. Every step gets some frames in each round,
/// and the middle of its times is taken. Of all rounds the shortest one counts, because a card that has little to do runs slower.
fn bench(made_up: &mut MadeUp, rounds: usize) -> Result<(), Box<dyn Error>> {
    let qualities = ["low", "medium", "high", "ultra"];
    let reflections = ["sky-only", "land-and-buildings", "everything"];
    let steps = qualities.map(|quality| reflections.map(|reflections| (quality, reflections)));
    let steps = steps.concat().into_iter();
    let mut steps: Vec<_> = steps.map(|step| (step, [f64::INFINITY; 3])).collect();
    for _ in 0..rounds {
        for ((quality, reflections), shortest) in &mut steps {
            made_up.set("graphics.water-quality", setting(quality))?;
            made_up.set("graphics.water-reflections", setting(reflections))?;
            // The shaders have to be there first, and the times of the step before go.
            let _ = made_up.picture();
            let world = made_up.app.world_mut();
            world.insert_resource(DiagnosticsStore::default());
            // Nobody asks for these pictures, so the card has one after the other to draw, as in a game.
            for _ in 0..FRAMES {
                made_up.app.update();
            }
            let store = made_up.app.world().resource::<DiagnosticsStore>();
            for (pass, shortest) in PASSES.iter().zip(shortest) {
                let path = DiagnosticPath::from_components(["render", pass, "elapsed_gpu"]);
                let times = store.get(&path).map(Diagnostic::values);
                let mut times: Vec<f64> = times.into_iter().flatten().copied().collect();
                times.sort_by(f64::total_cmp);
                if let Some(middle) = times.get(times.len() / 2) {
                    *shortest = middle.min(*shortest);
                }
            }
        }
    }
    let [width, height] = SIZE;
    println!("{width}x{height}, the shortest of {rounds} rounds");
    println!("water quality  water reflections   mirror image   surface    depths");
    for ((quality, reflections), times) in steps {
        let [image, surface, depths] = times.map(|time| {
            if time.is_finite() {
                format!("{time:.2} ms")
            } else {
                "-".to_owned()
            }
        });
        println!("{quality:13}  {reflections:18}  {image:>12}  {surface:>8}  {depths:>8}");
    }
    Ok(())
}

/// A value as the file of the player has it, without quotes.
fn setting(value: &str) -> SettingValue {
    let number = || value.parse().map(SettingValue::Integer);
    let word = |_| SettingValue::Text(value.to_owned());
    value
        .parse()
        .map(SettingValue::Bool)
        .or_else(|_| number())
        .unwrap_or_else(word)
}
