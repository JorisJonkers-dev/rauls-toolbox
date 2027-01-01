// SPDX-License-Identifier: GPL-3.0-only

//! Draws the made-up village in both looks, into two files side by side. No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-wgpu-screen --example two_looks -- <folder>`. [`HELP`] has the
//! words that can follow. A package of effects shows itself with this program and changes nothing here.

mod made_up;
mod png;

use std::error::Error;
use std::f32::consts::PI;
use std::path::Path;
use std::process::ExitCode;

use bevy::math::Quat;
use made_up::{MadeUp, looks};
use nvengine_looks::{Costs, LOOK, Look};
use nvengine_render::CameraState;
use nvengine_render_wgpu::adapter;
use nvengine_settings::SettingValue;
use nvengine_testkit::places::Village;
use nvengine_wgpu_screen::PassTimesPlugin;

const SIZE: [u32; 2] = [1600, 900];

const HELP: &str = "\
two_looks <folder> [<word>=<value>]...
Writes original.png and enhanced.png into the folder, and says what each effect of the enhanced style costs.
at=13:00          the time of the day, on 19 October 2281 in Las Vegas
side=0            where the camera looks, in degrees from north over the east
up=0              how far above the horizon, in degrees
graphics.preset=low, or any other setting of the engine with its value";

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

fn draw(folder: &Path, words: &[String]) -> Result<(), Box<dyn Error>> {
    // This program says what each effect costs, so it asks for the times of the passes.
    let mut made_up = MadeUp::new(SIZE, &Village, |app| {
        looks(app);
        app.add_plugins(PassTimesPlugin);
    });
    let (mut side, mut up) = (0.0, 0.0);
    for word in words {
        let (name, value) = word.split_once('=').ok_or("a word has no value")?;
        match name {
            "at" => {
                let (hours, minutes) = value.split_once(':').ok_or("a time is written 13:00")?;
                let (hours, minutes) = (hours.parse()?, minutes.parse()?);
                if hours > 23 || minutes > 59 {
                    return Err("there is no such time".into());
                }
                made_up.at(hours, minutes);
            }
            "side" => side = value.parse()?,
            "up" => up = value.parse()?,
            _ => made_up.set(name, setting(value))?,
        }
    }
    let radians = |degrees: f32| degrees / 180.0 * PI;
    let mut camera = made_up.app.world_mut().resource_mut::<CameraState>();
    camera.rotation = Quat::from_rotation_y(-radians(side)) * Quat::from_rotation_x(radians(up));
    std::fs::create_dir_all(folder)?;
    for look in Look::ALL {
        made_up.set(LOOK.name(), SettingValue::Text(look.name().to_owned()))?;
        let picture = made_up.picture();
        let pixels: Vec<_> = picture
            .pixels()
            .map(|(_, [r, g, b, _])| [r, g, b])
            .collect();
        let file = folder.join(format!("{}.png", look.name()));
        std::fs::write(&file, png::png(SIZE, &pixels))?;
        println!("{}", file.display());
    }
    // The times come some frames later.
    for _ in 0..30 {
        let _ = made_up.picture();
    }
    let costs = made_up.app.world().resource::<Costs>();
    let mut parts = costs.parts().peekable();
    if parts.peek().is_none() {
        println!("The enhanced style has no effect on the screen that is on.");
    }
    for (name, cost) in parts {
        println!("{name}: {cost}");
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
