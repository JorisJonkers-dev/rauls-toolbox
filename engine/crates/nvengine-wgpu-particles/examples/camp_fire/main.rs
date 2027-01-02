// SPDX-License-Identifier: GPL-3.0-only

//! Draws a camp fire beside the made-up village and dust in its open house into files, and measures what the particles cost.
//! No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-wgpu-particles --example camp_fire -- <folder>`. [`HELP`] has the
//! words that can follow.

mod bench;
mod camp;
#[path = "../../../nvengine-particles/tests/effects/mod.rs"]
mod effects;
#[allow(dead_code, reason = "the looks are chosen here in another way")]
#[path = "../../../nvengine-wgpu-screen/examples/two_looks/made_up.rs"]
mod made_up;
mod pictures;
#[path = "../../../nvengine-wgpu-screen/examples/two_looks/png.rs"]
mod png;

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use bevy::math::{Quat, Vec2, Vec3};
use bevy::tasks::{ComputeTaskPool, TaskPoolBuilder};
use camp::{Camp, FIRE};
use made_up::{MadeUp, looks};
use nvdata_resolve::FormId;
use nvengine_looks::{LOOK, Look, QUALITY, Quality};
use nvengine_render::CameraState;
use nvengine_render::place::{LampState, Place, SourceId, WindState};
use nvengine_render_wgpu::adapter;
use nvengine_settings::SettingValue;
use nvengine_wgpu_particles::{Drawn, ParticlesPlugins};
use nvengine_wgpu_screen::PassTimesPlugin;

const SIZE: [u32; 2] = [1600, 900];

const HELP: &str = "\
camp_fire <folder> [<word>=<value>]...
Without words it writes camp-fire.png and dust.png. The words are taken in their order:
  view=fire         also dust: goes there, at that time of the day
  at=17:15          the time of the day, on 19 October 2281
  x=0 y=1.6 z=50 side=0 up=0        where the camera is in metres, and how many degrees it is turned to the right and up
  seconds=20        the time of the place, on which the age of everything hangs
  wind=0.3          how strong the wind from the west is, from 0 to 1
  <setting>=<value> changes a setting, such as graphics.particle-density=low
  to=<name>         writes <name>.png with all that was said before it
  bench=<rounds>    measures what each step of the density costs, and what 10,000 particles cost";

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
    // A program that draws into memory leaves one core for such work. Here it has as many as beside a window.
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let pool = || {
        TaskPoolBuilder::new()
            .num_threads(cores.div_ceil(2))
            .build()
    };
    ComputeTaskPool::get_or_init(pool);
    match draw(Path::new(folder), words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}\n{HELP}");
            ExitCode::FAILURE
        }
    }
}

/// From where something is seen, and when.
#[derive(Debug, Clone, Copy)]
struct View {
    at: [u8; 2],
    from: Vec3,
    side: f32,
    up: f32,
    seconds: f32,
    wind: f32,
}

/// Each with its name, and that of its picture.
const VIEWS: [(&str, &str, View); 2] = [
    (
        "fire",
        "camp-fire",
        View {
            at: [17, 15],
            from: Vec3::new(9.75, 0.8, 46.4),
            side: -11.0,
            up: 5.0,
            seconds: 21.3,
            wind: 0.12,
        },
    ),
    (
        "dust",
        "dust",
        View {
            at: [15, 0],
            from: Vec3::new(10.2, 1.45, -7.6),
            side: 122.0,
            up: -8.0,
            seconds: 20.0,
            wind: 0.0,
        },
    ),
];

fn draw(folder: &Path, words: &[String]) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(folder)?;
    let mut made_up = MadeUp::new(SIZE, &Camp, |app| {
        looks(app);
        // The example measures, so it asks the card for the times of its passes.
        app.add_plugins((ParticlesPlugins, PassTimesPlugin));
        bench::time(app);
    });
    let text = |word: &str| SettingValue::Text(word.to_owned());
    made_up.set(LOOK.name(), text(Look::Beautiful.name()))?;
    made_up.set(QUALITY.name(), text(Quality::High.name()))?;
    let (.., mut view) = VIEWS[0];
    if words.is_empty() {
        for (_, name, view) in VIEWS {
            view.show(&mut made_up);
            write(&mut made_up, folder, name)?;
        }
    }
    for word in words {
        let (name, value) = word.split_once('=').ok_or("a word has no value")?;
        match name {
            "view" => {
                let known = VIEWS.iter().find(|(name, ..)| *name == value);
                view = known.ok_or("there is no such view")?.2;
            }
            "at" => {
                let (hours, minutes) = value.split_once(':').ok_or("a time has a colon")?;
                view.at = [hours.parse()?, minutes.parse()?];
            }
            "x" => view.from.x = value.parse()?,
            "y" => view.from.y = value.parse()?,
            "z" => view.from.z = value.parse()?,
            "side" => view.side = value.parse()?,
            "up" => view.up = value.parse()?,
            "seconds" => view.seconds = value.parse()?,
            "wind" => view.wind = value.parse()?,
            "to" => {
                view.show(&mut made_up);
                write(&mut made_up, folder, value)?;
            }
            "bench" => {
                view.show(&mut made_up);
                bench::run(&mut made_up, value.parse()?)?;
            }
            _ => made_up.set(name, setting(value))?,
        }
    }
    Ok(())
}

impl View {
    /// Goes there, and waits until everything burns.
    fn show(self, made_up: &mut MadeUp) {
        made_up.at(self.at[0], self.at[1]);
        let world = made_up.app.world_mut();
        let mut camera = world.resource_mut::<CameraState>();
        camera.place = self.from;
        camera.field_of_view = 55.0_f32.to_radians();
        camera.rotation = Quat::from_rotation_y(-self.side.to_radians())
            * Quat::from_rotation_x(self.up.to_radians());
        let mut place = world.get_resource_or_init::<Place>();
        place.time = Duration::from_secs_f32(self.seconds);
        place.wind = Some(WindState {
            direction: Vec2::X,
            strength: self.wind,
        });
        place.lamps.insert(lamp_id(), light(self.seconds));
        settle(made_up);
    }
}

/// Waits until everything burns that is there. A thing that is new gets its emitters a frame later, and those ask for files then.
fn settle(made_up: &mut MadeUp) {
    for _ in 0..3 {
        let _ = made_up.picture();
        std::thread::sleep(Duration::from_millis(50));
        while made_up.app.world().resource::<Drawn>().waiting() > 0 {
            made_up.app.update();
        }
    }
}

/// An id that nothing in the world has.
fn lamp_id() -> SourceId {
    let form = FormId::from_parts(0, 0xfff).expect("it is small");
    SourceId { form, number: 0 }
}

/// The light of the fire, which is never still.
fn light(seconds: f32) -> LampState {
    let flicker = 0.12 * (seconds * 11.0).sin() + 0.08 * (seconds * 23.0).sin();
    LampState {
        place: FIRE + Vec3::Y * 0.75,
        colour: Vec3::new(1.0, 0.36, 0.09) * (1.5 + flicker),
        radius: 8.0,
        exponent: 1.0,
        shadow: false,
        spot: None,
        walls: None,
    }
}

fn write(made_up: &mut MadeUp, folder: &Path, name: &str) -> Result<(), Box<dyn Error>> {
    let picture = made_up.picture();
    let pixels = picture.pixels().map(|(_, [r, g, b, _])| [r, g, b]);
    let file = folder.join(format!("{name}.png"));
    std::fs::write(&file, png::png(SIZE, &pixels.collect::<Vec<_>>()))?;
    let drawn = made_up.app.world().resource::<Drawn>().particles();
    println!("{} with {drawn} particles", file.display());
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
