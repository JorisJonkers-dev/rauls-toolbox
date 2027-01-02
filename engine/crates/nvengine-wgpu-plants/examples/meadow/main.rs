// SPDX-License-Identifier: GPL-3.0-only

//! Draws the made-up village in a meadow into files, and measures what the plants cost. No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-wgpu-plants --example meadow -- <folder>`. [`HELP`] has the words
//! that can follow.

mod bench;
mod field;
mod made_up;
mod painted;
#[path = "../../../nvengine-wgpu-screen/examples/two_looks/png.rs"]
mod png;

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use bevy::math::{Quat, Vec2, Vec3};
use made_up::MadeUp;
use nvengine_looks::{LOOK, Look, LooksPlugins, QUALITY, Quality};
use nvengine_render::CameraState;
use nvengine_render_wgpu::adapter;
use nvengine_settings::SettingValue;
use nvengine_testkit::places::Size;
use nvengine_testkit::places::hills::height;
use nvengine_wgpu_plants::{Field, PlantsPlugins};
use nvengine_wgpu_screen::PassTimesPlugin;
use nvengine_wgpu_screen::ScreenPlugins;

const SIZE: [u32; 2] = [1600, 900];

const HELP: &str = "\
meadow <folder> [<word>=<value>]...
Without words it writes meadow-noon.png and meadow-sunset.png. The words are taken in their order:
  view=noon         also sunset: goes there, at that time of the day
  day=10:19 at=16:30                 the month and the day of 2281, and the time
  x=0 y=1.6 z=60 side=0 up=0         where the camera is in metres, its height over the ground, and how many degrees it is
                                     turned to the right and up
  wind=0.4          how strong the wind is, from 0 to 1
  seconds=2         lets it blow for so long
  trees=false       takes the trees away
  <setting>=<value> changes a setting, such as graphics.grass-distance=60
  to=<name>         writes <name>.png with all that was said before it
  passes=<name>     tells how long each pass takes on the graphics card with all that was said before it
  bench=<rounds>    measures on the graphics card what grass and trees cost there with each preset";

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

/// From where the meadow is seen, and when.
#[derive(Debug, Clone, Copy)]
struct View {
    day: [u8; 2],
    at: [u8; 2],
    /// To the east, over the ground, and to the south.
    from: Vec3,
    side: f32,
    up: f32,
}

/// Each with its name.
const VIEWS: [(&str, View); 2] = [
    (
        "noon",
        View {
            day: [10, 19],
            at: [12, 0],
            from: Vec3::new(-69.0, 1.1, 43.0),
            side: 50.0,
            up: -3.0,
        },
    ),
    (
        "sunset",
        View {
            day: [10, 19],
            at: [16, 10],
            from: Vec3::new(40.0, 0.9, 70.0),
            side: -82.0,
            up: 0.0,
        },
    ),
];

fn draw(folder: &Path, words: &[String]) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(folder)?;
    let size = Size {
        cells_around: 8,
        pixels: 512,
    };
    let mut made_up = MadeUp::new(SIZE, size, |app| {
        app.add_plugins((LooksPlugins, ScreenPlugins, PlantsPlugins, PassTimesPlugin));
    });
    made_up.plant(true);
    let text = |word: &str| SettingValue::Text(word.to_owned());
    made_up.set(LOOK.name(), text(Look::Beautiful.name()))?;
    made_up.set(QUALITY.name(), text(Quality::High.name()))?;
    let mut wind = 0.4;
    made_up.blow(wind, Duration::from_secs(3));
    let (_, mut view) = VIEWS[0];
    if words.is_empty() {
        for (name, view) in VIEWS {
            view.show(&mut made_up);
            write(&mut made_up, folder, &format!("meadow-{name}"))?;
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
            "wind" => wind = value.parse()?,
            "seconds" => made_up.blow(wind, Duration::try_from_secs_f64(value.parse()?)?),
            "trees" => made_up.plant(value.parse()?),
            "to" => {
                view.show(&mut made_up);
                write(&mut made_up, folder, value)?;
            }
            "passes" => {
                view.show(&mut made_up);
                println!("{value}:");
                for (pass, time) in bench::times(&mut made_up) {
                    println!("{pass:30} {time:6.3} ms");
                }
            }
            "bench" => {
                view.show(&mut made_up);
                bench::bench(&mut made_up, value.parse()?)?;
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
        let ground = height(Vec2::new(self.from.x, -self.from.z));
        let mut camera = made_up.app.world_mut().resource_mut::<CameraState>();
        camera.place = self.from + Vec3::Y * ground;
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
    let plants = made_up.app.world().resource::<Field>().plants();
    println!("{} with {plants} plants", file.display());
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
