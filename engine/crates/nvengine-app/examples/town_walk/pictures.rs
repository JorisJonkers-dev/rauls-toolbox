// SPDX-License-Identifier: GPL-3.0-only

//! The pictures of the views and of the pieces, as files.

use std::path::Path;

use nvengine_assets::AssetSource;
use nvengine_looks::Quality;

use crate::Words;
use crate::folder::Town;
use crate::guide::Stop;
use crate::letters;
use crate::numbers::{SIZES, measure, table, textures};
use crate::png::Image;
use crate::shown::Shown;
use crate::stage::{Stage, find};
use crate::tour::Sight;
use crate::views::{FILE, View, Views, form};

/// The place of a view.
fn stop_of(views: &Views, view: &View) -> Result<Stop, String> {
    let weather = views.weathers.get(&view.weather);
    Ok(Stop {
        eye: view.eye.into(),
        looks_at: view.looks_at.into(),
        lens: None,
        space: view.space.space()?,
        hour: view.hour,
        weather: weather.map(|weather| form(*weather)).transpose()?,
    })
}

fn views(town: &Town) -> Result<&Views, String> {
    let views = town.views.as_ref();
    views.ok_or_else(|| format!("this folder has no file of views ({FILE})"))
}

/// The place of the view with this name.
pub fn stop(town: &Town, name: &str) -> Result<Stop, String> {
    let views = views(town)?;
    stop_of(views, &views.all[views.find(name)?])
}

fn shown(town: &Town, words: &Words) -> Result<Shown, String> {
    of_play(town.play.clone(), words)
}

fn of_play(play: nvengine_app::Play, words: &Words) -> Result<Shown, String> {
    words.shown(play, words.size(), Quality::VeryHigh)
}

/// All views for the keys. A folder without the file for them has none.
pub fn sights(town: &Town) -> Result<Vec<Sight>, String> {
    let Some(views) = &town.views else {
        return Ok(Vec::new());
    };
    let sight = |view: &View| {
        Ok(Sight {
            name: view.name.clone(),
            shows: view.shows.clone(),
            stop: stop_of(views, view)?,
        })
    };
    views.all.iter().map(sight).collect()
}

/// Says what the views cost, or the one that is named.
pub fn numbers(town: &Town, words: &Words) -> Result<(), String> {
    let views = views(town)?;
    let named = words
        .view
        .as_ref()
        .map(|name| views.find(name))
        .transpose()?;
    let quality = words.quality.unwrap_or(Quality::High);
    let sizes = words.size.map_or(SIZES.to_vec(), |size| vec![size]);
    for size in sizes {
        let mut all = Vec::new();
        for (number, view) in views.all.iter().enumerate() {
            if named.is_some_and(|named| named != number) {
                continue;
            }
            let mut shown = words.shown(town.play.clone(), size, quality)?;
            let before = textures(&mut shown);
            shown.goes_to(stop_of(views, view)?)?;
            all.push((view.name.clone(), measure(&mut shown, &before).0));
        }
        println!("\n{}", table(size, quality.name(), &all));
    }
    Ok(())
}

/// Writes one view, or every view and a sheet with all of them.
pub fn of_views(town: &Town, words: &Words) -> Result<(), String> {
    let views = views(town)?;
    if let (Some(name), Some(file)) = (&words.view, &words.picture) {
        let mut shown = shown(town, words)?;
        shown.goes_to(stop(town, name)?)?;
        write(&shown.picture(), file)?;
    }
    if let Some(folder) = &words.sheet {
        let mut all = Vec::new();
        for (number, view) in (1..).zip(&views.all) {
            // Each view has a game of its own, so its picture is the one that it has by itself.
            let mut shown = shown(town, words)?;
            shown.goes_to(stop_of(views, view)?)?;
            let picture = shown.picture();
            write(&picture, &folder.join(format!("{}.png", view.name)))?;
            let text = format!(
                "{number} {} {} {}",
                view.name,
                clock(view.hour),
                view.weather
            );
            all.push((text, picture));
        }
        write(&sheet(&all, 4), &folder.join("sheet.png"))?;
    }
    Ok(())
}

/// Writes the pictures of every piece with this name.
pub fn around(town: &Town, name: &str, words: &Words) -> Result<(), String> {
    let pieces = find(&AssetSource::mount(&town.play.files), name);
    if pieces.is_empty() {
        return Err(format!("this folder has no model called {name}"));
    }
    for path in &pieces {
        let stage = Stage::of(&town.play, path, words.hour.unwrap_or(10.0))?;
        let piece = path.trim_start_matches("meshes/").trim_end_matches(".nif");
        let [low, high] = stage.corners;
        let sides = high - low;
        println!(
            "{piece}: {} triangles, {:.2} m wide, {:.2} m deep, and from {:.2} m to {:.2} m high",
            stage.triangles, sides.x, sides.z, low.y, high.y
        );
        let mut shown = of_play(stage.play.clone(), words)?;
        let mut all = Vec::new();
        for (side, stop) in &stage.stops {
            shown.goes_to(*stop)?;
            all.push((format!("{piece} {side}"), shown.picture()));
        }
        let name = piece.replace('/', "-");
        if let Some(folder) = &words.sheet {
            for ((side, _), (_, picture)) in stage.stops.iter().zip(&all) {
                write(picture, &folder.join(format!("{name}-{side}.png")))?;
            }
            write(&sheet(&all, 3), &folder.join(format!("{name}.png")))?;
        }
        if let Some(file) = &words.picture {
            let file = if pieces.len() == 1 {
                file.clone()
            } else {
                // Each of several pieces has a file beside the one that was named.
                file.with_file_name(format!("{name}.png"))
            };
            write(&sheet(&all, 3), &file)?;
        }
    }
    Ok(())
}

fn write(image: &Image, file: &Path) -> Result<(), String> {
    image
        .write(file)
        .map_err(|error| format!("{}: {error}", file.display()))
}

/// An hour as a clock shows it.
pub fn clock(hour: f32) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to 24"
    )]
    let minutes = (hour * 60.0).round() as u32;
    format!("{}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// Several pictures of one size on one, so many side by side, each half as wide and high and with its line of text
/// below it.
fn sheet(all: &[(String, Image)], beside: usize) -> Image {
    const GAP: u32 = 6;
    let small: Vec<_> = all
        .iter()
        .map(|(text, image)| {
            let small = image.smaller(2);
            let line = letters::line(text, small.size[0]);
            let size = [small.size[0], small.size[1] + line.size[1]];
            let mut both = Image::plain(size, letters::PAPER);
            both.lay(&small, [0, 0]);
            both.lay(&line, [0, small.size[1]]);
            both
        })
        .collect();
    let [wide, high] = small.first().map_or([0, 0], |image| image.size);
    let count = |number: usize| u32::try_from(number).expect("there are few pictures");
    let (across, down) = (beside.min(small.len()), small.len().div_ceil(beside));
    let size = [
        count(across) * (wide + GAP) + GAP,
        count(down) * (high + GAP) + GAP,
    ];
    let mut whole = Image::plain(size, letters::PAPER);
    for (number, image) in small.iter().enumerate() {
        let (x, y) = (count(number % beside), count(number / beside));
        whole.lay(image, [GAP + x * (wide + GAP), GAP + y * (high + GAP)]);
    }
    whole
}
