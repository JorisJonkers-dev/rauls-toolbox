// SPDX-License-Identifier: GPL-3.0-only

//! The pictures of places in a game, each with a file of its numbers beside it.
//!
//! Such pictures are made from the files of a player. They stay on his disk.

use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

use bevy::ecs::world::World;
use bevy::math::Vec3;
use nvengine_assets::{AssetReport, GameFiles};
use nvengine_looks::Quality;
use nvengine_loop::RunningGame;
use nvengine_places::far::FarLand;
use nvengine_render::CameraState;
use nvengine_render_wgpu::Work;
use nvengine_settings::Settings;
use nvsim_time::stores::clock::clock_in;
use nvsim_world::Space;

use crate::Words;
use crate::folder::Town;
use crate::index;
use crate::kinds;
use crate::lines::{Around, Lines};
use crate::numbers::{measure, textures};
use crate::pictures::clock;
use crate::places::{Finder, Place};
use crate::png::Image;
use crate::tour::Sight;

/// The hours of the places of a tour in this month, from 0 for January, in turn: mostly by day, one at a low sun and one at
/// night. The two games begin in the middle of August and of October, when the sun is about five degrees high at these hours.
fn hours(month: u8) -> [f32; 6] {
    let is_summer = (3..9).contains(&month);
    let low = if is_summer { 18.6 } else { 16.5 };
    [10.0, 15.0, 11.0, low, 9.0, 21.5]
}

/// What a picture consists of, in parts of a hundred, and its brightness from 0 to 255.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pixels {
    pub magenta: f64,
    pub black: f64,
    pub white: f64,
    pub mean: f64,
    pub spread: f64,
}

impl Pixels {
    pub fn of(image: &Image) -> Self {
        let (mut magenta, mut black, mut white) = (0_u32, 0_u32, 0_u32);
        let (mut sum, mut squares) = (0.0, 0.0);
        for [red, green, blue] in &image.pixels {
            let [r, g, b] = [red, green, blue].map(|part| f64::from(*part));
            // Light and fog make it darker and paler, but green stays far below the others.
            let is_magenta = r > 70.0 && b > 70.0 && g < 0.35 * r.min(b) && (r - b).abs() < 90.0;
            magenta += u32::from(is_magenta);
            black += u32::from(*red.max(green).max(blue) < 4);
            // The filmic tones make white about 248.
            white += u32::from(*red.min(green).min(blue) > 240);
            let bright = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            sum += bright;
            squares += bright * bright;
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "a picture has some million pixels"
        )]
        let count = image.pixels.len().max(1) as f64;
        let part = |number: u32| f64::from(number) / count * 100.0;
        let mean = sum / count;
        Self {
            magenta: part(magenta),
            black: part(black),
            white: part(white),
            mean,
            spread: (squares / count - mean * mean).max(0.0).sqrt(),
        }
    }

    /// Why somebody should look at this picture: something is wrong in it.
    pub fn marks(&self) -> Vec<&'static str> {
        let all = [
            (self.magenta > 0.1, "something is missing"),
            (self.black > 60.0, "it is black"),
            (self.white > 5.0, "it is white"),
            (self.spread < 4.0, "there is nothing to be seen"),
        ];
        let wrong = all.into_iter().filter(|(is_wrong, _)| *is_wrong);
        wrong.map(|(_, why)| why).collect()
    }
}

/// The way from a camera that looks straight ahead into a pixel of its picture.
fn way_into([x, y]: [u32; 2], [width, height]: [u32; 2], field_of_view: f32) -> Vec3 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a picture has some thousand pixels"
    )]
    let [x, y, width, height] = [x, y, width, height].map(|number| number as f32);
    let up = (field_of_view / 2.0).tan();
    let across = (x + 0.5) / width * 2.0 - 1.0;
    let down = 1.0 - (y + 0.5) / height * 2.0;
    Vec3::new(across * up * width / height, down * up, -1.0).normalize()
}

/// What is in a pixel of the picture that this camera makes, the nearest first: which thing, which part of which model, and how
/// far.
fn what(
    finder: &mut Finder<'_>,
    space: Space,
    camera: &CameraState,
    pixel: [u32; 2],
    size: [u32; 2],
) -> String {
    let way = way_into(pixel, size, camera.field_of_view);
    let hits = finder.everything(space, camera.place, camera.rotation * way);
    let mut text = String::new();
    for hit in hits.iter().take(8) {
        let light = if hit.is_unlit {
            ", light of its own"
        } else {
            ""
        };
        let what = match (&hit.thing, &hit.shape) {
            (Some(id), Some(shape)) => format!("{id}, part {} of {}{light}", hit.part, shape.path),
            _ => "the land".to_owned(),
        };
        let _ = writeln!(text, "  {:.1} m: {what}", hit.far);
    }
    text
}

fn finder(world: &World) -> Finder<'_> {
    let forms = world.resource::<RunningGame>().world().stores().forms();
    Finder::new(forms, &world.resource::<GameFiles>().0)
}

/// The place that somebody asked for, or so many that are found.
fn wanted(world: &World, finder: &mut Finder<'_>, words: &Words) -> Result<Vec<Place>, String> {
    let game = world.resource::<RunningGame>().world();
    let of_tour = hours(clock_in(game.stores()).date().month);
    if let Some(at) = &words.at {
        let stop = at.stop(finder, words.hour.unwrap_or(of_tour[0]))?;
        return Ok(vec![Place::asked(stop)]);
    }
    let hour = words.hour.map(|hour| [hour]);
    let hours = hour.as_ref().map_or(&of_tour[..], |hour| &hour[..]);
    let found = finder.places(words.tour.unwrap_or(10), hours);
    if found.is_empty() {
        return Err("nothing in this game says where to look".to_owned());
    }
    Ok(found)
}

/// The places of a game that runs, for the keys that go from one to the next.
pub fn sights(world: &World, words: &Words) -> Result<Vec<Sight>, String> {
    let all = wanted(world, &mut finder(world), words)?;
    let sights = (1..).zip(all).map(|(number, place)| Sight {
        name: format!("{} {number}", place.stop.space_name()),
        shows: format!("{} things", place.things),
        stop: place.stop,
    });
    Ok(sights.collect())
}

/// Makes the pictures of the places of a game, and says their numbers.
pub fn of_game(town: &Town, words: &Words) -> Result<(), String> {
    let folder = words.sheet.as_deref();
    let begins = Instant::now();
    let mut shown = words.shown(town.play.clone(), words.size(), Quality::VeryHigh)?;
    let started = begins.elapsed();
    println!("The game began after {:.1} s.", started.as_secs_f64());
    let begins = Instant::now();
    let world = shown.app.world();
    let mut finder = finder(world);
    let all = wanted(world, &mut finder, words)?;
    if let Some(place) = all.first() {
        let camera = place.stop.camera(world.resource::<Settings>());
        for pixel in &words.what {
            println!(
                "\nIn the pixel {pixel:?}:\n{}",
                what(&mut finder, place.stop.space, &camera, *pixel, words.size())
            );
        }
    }
    println!(
        "Found {} places after {:.1} s.",
        all.len(),
        begins.elapsed().as_secs_f64()
    );
    let before = textures(&mut shown);
    let mut pages = Vec::new();
    for (number, place) in (1..).zip(&all) {
        let begins = Instant::now();
        shown.goes_to(place.stop)?;
        let came_after = begins.elapsed();
        let picture = shown.picture();
        let hour = clock(place.stop.hour).replace(':', "");
        let name = format!("{number:02}-{hour}");
        let file = match (folder, &words.picture) {
            (Some(folder), _) => folder.join(format!("{name}.png")),
            (None, Some(file)) => file.clone(),
            (None, None) => return Err("nobody said where the pictures go".to_owned()),
        };
        let write = |image: &Image| {
            let done = image.write(&file);
            done.map_err(|error| format!("{}: {error}", file.display()))
        };
        write(&picture)?;
        if words.kinds {
            let keep = |kind: &str, image: &Image| {
                let kind = kind.replace(' ', "-");
                let file = file.with_file_name(format!("{name}-without-{kind}.png"));
                let done = image.write(&file);
                done.map_err(|error| format!("{}: {error}", file.display()))
            };
            let table = kinds::table(&mut shown, &picture, keep)?;
            println!("\n{table}");
            let file = file.with_file_name(format!("{name}-kinds.txt"));
            std::fs::write(&file, table).map_err(|error| format!("{}: {error}", file.display()))?;
        }
        let around = Around::of(shown.app.world());
        let (costs, systems) = measure(&mut shown, &before);
        if words.systems {
            let table = systems.table();
            println!("\n{table}");
            let file = file.with_file_name(format!("{name}-systems.txt"));
            std::fs::write(&file, table).map_err(|error| format!("{}: {error}", file.display()))?;
        }
        let lines = Lines {
            name: &name,
            place,
            pixels: Pixels::of(&picture),
            around,
            costs,
            work: Work::of(&shown.app),
            pages: Work::pages(&shown.app),
            came_after,
        };
        let text = lines.write(shown.app.world());
        println!("\n{text}");
        let beside = file.with_extension("txt");
        std::fs::write(&beside, &text).map_err(|error| format!("{}: {error}", beside.display()))?;
        pages.push((format!("{name}.png"), text));
        files(shown.app.world(), &file.with_file_name("files.txt"))?;
    }
    if let Some(folder) = folder {
        let file = folder.join("index.html");
        let page = index::page(&town.play.name, &pages);
        std::fs::write(&file, page).map_err(|error| format!("{}: {error}", file.display()))?;
    }
    Ok(())
}

/// Writes which files could not be used or not wholly, and what the models have that is not shown.
fn files(world: &World, file: &Path) -> Result<(), String> {
    let mut text = String::new();
    let report = world.resource::<AssetReport>();
    let far = world.resource::<FarLand>().problems().iter();
    for problem in report.problems().chain(far) {
        let _ = writeln!(text, "{}: {}", problem.path, problem.reason);
    }
    for note in report.notes() {
        let _ = writeln!(text, "{}: {}", note.path, note.text);
    }
    for (name, count) in report.gaps() {
        let _ = writeln!(
            text,
            "gap {name}: {} times in {} files",
            count.times, count.files
        );
    }
    std::fs::write(file, text).map_err(|error| format!("{}: {error}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pixel_is_where_the_camera_shows_it() {
        let size = [200, 100];
        for degrees in [40_f32, 60.0, 110.0] {
            let angle = degrees.to_radians();
            let middle = way_into([100, 50], size, angle);
            assert!(middle.angle_between(Vec3::NEG_Z) < 0.02 * degrees.to_radians());
            // Half of the angle is between the middle and the upper edge, and it is twice as wide as it is high.
            let above = way_into([100, 0], size, angle);
            assert!((above.y / -above.z / (angle / 2.0).tan() - 0.99).abs() < 1e-3);
            let left = way_into([0, 50], size, angle);
            assert!((left.x / left.z / (angle / 2.0).tan() - 1.99).abs() < 1e-3);
        }
    }

    #[test]
    fn a_picture_is_marked_when_something_is_wrong_in_it() {
        let grey = Image::plain([10, 10], [120, 121, 119]);
        assert_eq!(Pixels::of(&grey).marks(), ["there is nothing to be seen"]);
        let mut parts = grey;
        parts.lay(&Image::plain([5, 10], [40, 30, 20]), [0, 0]);
        assert_eq!(Pixels::of(&parts).marks(), [""; 0]);
        parts.lay(&Image::plain([1, 1], [255, 0, 255]), [3, 3]);
        parts.lay(&Image::plain([1, 6], [255, 255, 255]), [9, 0]);
        let pixels = Pixels::of(&parts);
        assert_eq!(pixels.marks(), ["something is missing", "it is white"]);
        assert!((pixels.magenta - 1.0).abs() < 1e-9 && (pixels.white - 6.0).abs() < 1e-9);
        let night = Image::plain([10, 10], [0, 1, 3]);
        assert!(Pixels::of(&night).marks().contains(&"it is black"));
    }
}
