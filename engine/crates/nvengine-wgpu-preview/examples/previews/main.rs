// SPDX-License-Identifier: GPL-3.0-only

//! Writes the preview of every option of the picture into a folder: with its lowest and with its highest value, and the page
//! of the settings around it.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-wgpu-preview --example previews -- <folder>`. [`HELP`] has the
//! words that can follow.

mod on_the_page;
mod png;

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use nvengine_render::Sky;
use nvengine_render_wgpu::{Picture, adapter};
use nvengine_settings::{SettingValue, Settings};
use nvengine_ui::Game;
use nvengine_ui::screens::settings::{APPLY, WHOLE};
use nvengine_ui_bevy::{OptionPreview, Pictures};
use on_the_page::{OnThePage, size};

const HELP: &str = "\
previews <folder> [<word>=<value>]...
screen=1920x1080  how large the screen is
only=sky.         only the options whose names begin like this
pages=yes         the page of the settings around each preview too
at=game.difficulty,input.bind.menu.confirm
                  the page at these options too, whether they have a preview or not
whole=yes         the preview on the whole screen too
apply=yes         applies the highest value with its key, and says whether it is chosen then
pad=yes           with a controller in the hand
game=yes          in a made-up street, from the pause menu, and not at the first screen
new-vegas=<folder>, or fallout-3=<folder>
                  the menus out of the data folder of a game that you have. Nothing in it is changed. Pictures of it show the
                  work of others, so they are for you alone
ui.look=ashes, or any other setting of the engine with its value";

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
    let (mut screen, mut only, mut at) = ([1920, 1080], "", "");
    let [mut pages, mut whole, mut apply, mut game, mut pad] = [false; 5];
    let mut settings = Vec::new();
    let mut of = None;
    for word in words {
        let (name, value) = word.split_once('=').ok_or("a word has no value")?;
        match name {
            "screen" => {
                let (wide, high) = value
                    .split_once('x')
                    .ok_or("a screen is written 1920x1080")?;
                screen = [wide.parse()?, high.parse()?];
            }
            "only" => only = value,
            "at" => at = value,
            "pages" => pages = value == "yes",
            "whole" => whole = value == "yes",
            "apply" => apply = value == "yes",
            "game" => game = value == "yes",
            "pad" => pad = value == "yes",
            "new-vegas" => of = Some((Game::NewVegas, value.into())),
            "fallout-3" => of = Some((Game::Fallout3, value.into())),
            _ => settings.push((name, setting(value))),
        }
    }
    std::fs::create_dir_all(folder)?;
    let mut page = if game {
        OnThePage::in_a_game(screen, of.as_ref())
    } else {
        OnThePage::new(screen, of.as_ref())
    };
    let pictures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../nvengine-ui-bevy/assets/pictures");
    let world = page.app.world_mut();
    world.resource_mut::<Pictures>().read(&pictures);
    for (name, value) in settings {
        page.choose(name, value);
    }
    if game {
        page.pauses();
    }
    if pad {
        page.takes_a_controller();
    }
    page.uses("settings");
    for part in at.split(',').filter(|part| !part.is_empty()) {
        page.go_to(part);
        page.rests();
        let picture = Picture::of(&mut page.app);
        write(folder, &format!("page-{part}"), &picture)?;
    }
    for option in page.options() {
        if !option.starts_with(only) {
            continue;
        }
        let [low, high] = page.ends(&option);
        page.makes_ready(&option);
        page.choose(&option, low);
        page.go_to(&option);
        page.tries(&option, high.clone());
        page.settle();
        let [before, after] = page.both();
        let times = page.app.world().resource::<OptionPreview>().enlarged;
        write_larger(folder, &format!("{option}-low"), &before, times)?;
        write_larger(folder, &format!("{option}-high"), &after, times)?;
        say(&page, &option, &before, &after);
        if pages {
            let picture = Picture::of(&mut page.app);
            write(folder, &format!("page-{option}"), &picture)?;
        }
        if whole {
            page.presses(WHOLE);
            page.settle();
            let picture = Picture::of(&mut page.app);
            write(folder, &format!("whole-{option}"), &picture)?;
            page.app
                .world_mut()
                .resource_mut::<nvengine_ui_bevy::Menus>()
                .0
                .back();
            page.settle();
        }
        if apply {
            page.presses(APPLY);
            let settings = page.app.world().resource::<Settings>();
            let is_chosen = settings.chosen(&option) == Some(&high);
            println!("{option}: applied, and it is chosen: {is_chosen}");
        }
        page.puts_back(&option);
    }
    Ok(())
}

/// What an option costs, how much of its picture it changes, and where the sun stands.
fn say(page: &OnThePage, option: &str, before: &Picture, after: &Picture) {
    let preview = page.app.world().resource::<OptionPreview>();
    let costs = preview.costs;
    let [time, new_time] =
        costs.map(|cost| cost.map_or(f64::NAN, |cost| cost.as_secs_f64() * 1000.0));
    let all = before.pixels().count();
    let other = before
        .pixels()
        .zip(after.pixels())
        .filter(|(one, other)| one != other);
    let sky = page.app.world().resource::<Sky>().0.as_ref();
    let sun = sky.map_or(f32::NAN, |sky| sky.sun.direction.y.asin().to_degrees());
    let memory = preview.memory;
    let [less, more] = memory.map(|bytes| bytes.unwrap_or(0) / 1_000_000);
    println!(
        "{option}: {time:.2} ms, {new_time:.2} ms, {less} MB, {more} MB, {} of {all} pixels differ, sun {sun:.1} degrees up",
        other.count()
    );
}

/// Writes a picture with each pixel so many times as large, as the page shows it.
fn write_larger(
    folder: &Path,
    name: &str,
    picture: &Picture,
    times: u32,
) -> Result<(), Box<dyn Error>> {
    let times = times.max(1);
    let [wide, high] = size(picture);
    let larger = [wide * times, high * times];
    let rows: Vec<_> = picture
        .pixels()
        .map(|(_, [r, g, b, _])| [r, g, b])
        .collect();
    let row = |y: u32| (y / times * wide) as usize;
    let pixels =
        (0..larger[1]).flat_map(|y| (0..larger[0]).map(move |x| row(y) + (x / times) as usize));
    let pixels: Vec<_> = pixels.map(|at| rows[at]).collect();
    std::fs::write(
        folder.join(format!("{name}.png")),
        png::png(larger, &pixels),
    )?;
    Ok(())
}

fn write(folder: &Path, name: &str, picture: &Picture) -> Result<(), Box<dyn Error>> {
    let pixels: Vec<_> = picture
        .pixels()
        .map(|(_, [r, g, b, _])| [r, g, b])
        .collect();
    std::fs::write(
        folder.join(format!("{name}.png")),
        png::png(size(picture), &pixels),
    )?;
    Ok(())
}

/// A value as the file of the player has it, without quotes.
fn setting(value: &str) -> SettingValue {
    let number = || value.parse().map(SettingValue::Integer);
    let word = |_| SettingValue::Text(value.to_owned());
    let switch = value.parse().map(SettingValue::Bool);
    switch.or_else(|_| number()).unwrap_or_else(word)
}
