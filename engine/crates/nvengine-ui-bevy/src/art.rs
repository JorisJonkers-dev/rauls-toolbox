// SPDX-License-Identifier: GPL-3.0-only

//! Brings the pictures into their boxes: those of the player from his files, and those with a role.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::time::Duration;

use bevy::asset::{Assets, Handle};
use bevy::color::{Alpha, Color};
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{With, Without};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Commands, Query, Res, ResMut, ScheduleSystem};
use bevy::image::Image;
use bevy::math::{Rect, Vec2};
use bevy::time::{Real, Time};
use bevy::ui::widget::{ImageNode, NodeImageMode};
use bevy::ui::{BorderColor, Node, UiRect, px};
use nvengine_assets::{AssetLoader, AssetReport, GameFiles, Loads, TextureKind};
use nvengine_ui::{Cut, Moon, Source, Tones, Within};

use crate::free::Pictures;
use crate::menus::ThemeOfMenus;

/// The systems that bring the pictures into their boxes, in this order.
pub fn systems() -> impl IntoScheduleConfigs<ScheduleSystem, ()> {
    (
        ask_the_game
            .run_if(resource_exists::<GameFiles>)
            .run_if(resource_exists::<Loads<Image>>),
        (follow_roles, find_free, arrive, fit)
            .chain()
            .run_if(resource_exists::<Assets<Image>>),
        (take_turns, come_up),
    )
        .chain()
}

/// The picture in a box.
#[derive(Component, Debug, Clone, PartialEq)]
// state: presentation
pub struct Shows {
    pub what: What,
    /// The tones that the light of a picture of this project gets.
    pub tones: Option<Tones>,
    pub cut: Cut,
    /// The colour that it is multiplied with.
    pub tint: Option<Color>,
    /// How solid it is, up to 1.
    pub solid: f32,
    /// How wide and how high the box is.
    pub size: [f32; 2],
    /// How large a pixel of it is at 100 percent.
    pub unit: f32,
    /// Its turn, when it is one of several.
    pub turn: Option<Turn>,
    /// Whether a soft dark shade lies behind everything in it. It counts for a picture of the player.
    pub shaded: bool,
}

impl Shows {
    /// The size of a picture whose box gets its own from the box around it.
    pub const AS_ITS_BOX: [f32; 2] = [0.0; 2];

    /// The moon in a box of this size.
    pub const fn moon(moon: Moon, size: [f32; 2]) -> Self {
        Self {
            what: What::Moon(moon),
            tones: None,
            cut: Cut::Whole,
            tint: None,
            solid: 1.0,
            size,
            unit: 1.0,
            turn: None,
            shaded: false,
        }
    }
}

/// What is in a box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    File(Source),
    /// The letters of a font of the game that are much larger than in its file, which is at this path.
    LargeLetters(String),
    Moon(Moon),
}

/// The turn of a picture that is one of several at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    /// The place that it shares with the others, as a number. Those of another place have turns of their own.
    pub place: usize,
    pub number: usize,
    /// How long each one stays, with the time in which it goes over into the next. With no time the first one stays.
    pub each: Duration,
    /// How long it goes over into the next one.
    pub over: Duration,
}

/// The picture is where it has to be, or an empty frame because there is none.
#[derive(Component, Debug)]
// state: presentation
pub struct Fitted;

type New<'w, 's> = Query<'w, 's, (Entity, &'static Shows), (Without<ImageNode>, Without<Fitted>)>;

/// Asks for the pictures of the player. It runs when the app has the files of a game.
fn ask_the_game(
    mut commands: Commands<'_, '_>,
    mut files: AssetLoader<'_, Image>,
    new: New<'_, '_>,
) {
    for (entity, shows) in &new {
        let (path, kind) = match &shows.what {
            What::File(Source::Game(path)) if shows.shaded => (path, TextureKind::Shaded),
            What::File(Source::Game(path)) => (path, TextureKind::Colour),
            What::LargeLetters(path) => (path, TextureKind::LargeLetters),
            What::File(Source::Free(_)) | What::Moon(_) => continue,
        };
        let image = files.load(path, kind);
        commands.entity(entity).insert(waiting(image));
    }
}

/// A picture that was not there when its box came. It comes up softly, so nothing jumps.
#[derive(Component, Debug)]
// state: presentation
struct ComesUp(Duration);

/// How long that takes.
const COMES_UP: Duration = Duration::from_millis(250);

/// A box whose role got another picture looks for it anew, like a new one.
fn follow_roles(
    mut commands: Commands<'_, '_>,
    mut pictures: ResMut<'_, Pictures>,
    boxes: Query<'_, '_, (Entity, &Shows), With<ImageNode>>,
) {
    if !pictures.has_changed() {
        return;
    }
    let changed = pictures.take_changed();
    for (entity, shows) in &boxes {
        if matches!(&shows.what, What::File(Source::Free(role)) if changed.contains(role)) {
            commands.entity(entity).remove::<(ImageNode, Fitted)>();
        }
    }
}

/// Finds the pictures that have a role, and draws the moon.
fn find_free(
    mut commands: Commands<'_, '_>,
    mut pictures: ResMut<'_, Pictures>,
    mut images: ResMut<'_, Assets<Image>>,
    new: New<'_, '_>,
) {
    for (entity, shows) in &new {
        match &shows.what {
            What::File(Source::Game(_)) | What::LargeLetters(_) => {}
            What::File(Source::Free(role)) => {
                let tones = shows.tones.as_ref();
                let Some((image, stays)) = pictures.of(role, tones, &mut images) else {
                    continue;
                };
                let mut shows = shows.clone();
                if let Cut::Cover(point) = &mut shows.cut {
                    *point = stays;
                }
                let is_there = images.contains(&image);
                let mut entity = commands.entity(entity);
                entity.insert((waiting(image), shows));
                if is_there {
                    entity.remove::<ComesUp>();
                } else {
                    entity.insert(ComesUp(Duration::ZERO));
                }
            }
            What::Moon(moon) => {
                let image = pictures.moon(*moon, &mut images);
                commands.entity(entity).insert(waiting(image));
            }
        }
    }
}

/// Takes the pictures that were read meanwhile.
fn arrive(mut pictures: ResMut<'_, Pictures>, mut images: ResMut<'_, Assets<Image>>) {
    if pictures.is_reading() {
        pictures.arrive(&mut images);
    }
}

/// Makes a picture that came late more solid, until all of it is there.
fn come_up(
    mut commands: Commands<'_, '_>,
    time: Option<Res<'_, Time<Real>>>,
    theme: Option<Res<'_, ThemeOfMenus>>,
    mut pictures: Query<'_, '_, (Entity, &Shows, &mut ImageNode, &mut ComesUp), With<Fitted>>,
) {
    let still = theme.is_some_and(|theme| theme.0.still);
    for (entity, shows, mut picture, mut comes) in &mut pictures {
        comes.0 += time.as_ref().map_or(COMES_UP, |time| time.delta());
        let seen = if still || comes.0 >= COMES_UP {
            commands.entity(entity).remove::<ComesUp>();
            1.0
        } else {
            comes.0.as_secs_f32() / COMES_UP.as_secs_f32()
        };
        // One of several has its own way of coming up.
        if shows.turn.is_none() {
            picture.color = colour(shows, seen);
        }
    }
}

/// A picture that nobody sees yet, because its size is not known.
fn waiting(image: Handle<Image>) -> ImageNode {
    ImageNode {
        color: Color::NONE,
        image,
        image_mode: NodeImageMode::Stretch,
        ..ImageNode::default()
    }
}

/// Puts each picture into its box when it is loaded.
fn fit(
    mut commands: Commands<'_, '_>,
    images: Res<'_, Assets<Image>>,
    report: Option<Res<'_, AssetReport>>,
    mut new: Query<'_, '_, (Entity, &Shows, &mut ImageNode, &mut Node), Without<Fitted>>,
) {
    for (entity, shows, mut picture, mut node) in &mut new {
        let Some(image) = images.get(&picture.image) else {
            continue;
        };
        commands.entity(entity).insert(Fitted);
        // What stands in for a missing picture is loud on a model, and an empty frame is enough here.
        let is_missing = |path: &str| {
            let mut problems = report.iter().flat_map(|report| report.problems());
            problems.any(|problem| problem.path.eq_ignore_ascii_case(&path.replace('\\', "/")))
        };
        if let What::File(Source::Game(path)) | What::LargeLetters(path) = &shows.what
            && is_missing(path)
        {
            node.border = UiRect::all(px(1));
            let line = shows.tint.unwrap_or(Color::WHITE);
            let line = line.with_alpha(line.alpha() * shows.solid);
            commands
                .entity(entity)
                .insert(BorderColor::all(line))
                .remove::<ImageNode>();
            continue;
        }
        let all = image.size_f32().to_array();
        let fits = fits(shows.cut, shows.size, shows.unit, all);
        picture.rect = fits.part.map(|[left, top, wide, high]| {
            Rect::from_corners(Vec2::new(left, top), Vec2::new(left + wide, top + high))
        });
        if shows.cut == Cut::Repeat {
            picture.image_mode = NodeImageMode::Tiled {
                tile_x: true,
                tile_y: true,
                stretch_value: shows.unit,
            };
        }
        // A picture that has no size of its own is as large as its box.
        if shows.size != Shows::AS_ITS_BOX {
            let [wide, high] = fits.size;
            (node.width, node.height) = (px(wide), px(high));
        }
        picture.color = colour(shows, 1.0);
    }
}

fn colour(shows: &Shows, seen: f32) -> Color {
    let tint = shows.tint.unwrap_or(Color::WHITE);
    tint.with_alpha(tint.alpha() * shows.solid * seen)
}

/// Which part of a picture is seen, and how large.
#[derive(Debug, PartialEq)]
struct Fits {
    /// Its left and its upper end, how wide and how high it is, in the pixels of the picture. Nothing: all of it.
    part: Option<[f32; 4]>,
    /// How wide and how high it is on the screen.
    size: [f32; 2],
}

/// How a picture of this size gets into a box of that size, where `unit` is how large a pixel of it is at 100 percent.
fn fits(cut: Cut, size: [f32; 2], unit: f32, image: [f32; 2]) -> Fits {
    let whole = Fits { part: None, size };
    if image.iter().any(|length| *length <= 0.0) {
        return whole;
    }
    let has_size = size.iter().all(|length| *length > 0.0);
    match cut {
        Cut::Whole | Cut::Repeat => whole,
        Cut::Cover(_) | Cut::Part(..) | Cut::Share(_, Within::Part(..)) if !has_size => whole,
        Cut::Share([left, top, wide, high], within) => {
            let cut = match within {
                Within::Whole => Cut::Whole,
                Within::Part(from, percent) => Cut::Part(from, percent),
            };
            let own = [wide * image[0], high * image[1]];
            let fits = fits(cut, size, unit, own);
            let [x, y, wide, high] = fits.part.unwrap_or([0.0, 0.0, own[0], own[1]]);
            Fits {
                part: Some([left * image[0] + x, top * image[1] + y, wide, high]),
                ..fits
            }
        }
        Cut::Cover(stays) => {
            let scale = (size[0] / image[0]).max(size[1] / image[1]);
            let part = size.map(|length| length / scale);
            let start = [0, 1].map(|axis| stays[axis].clamp(0.0, 1.0) * (image[axis] - part[axis]));
            Fits {
                part: Some([start[0], start[1], part[0], part[1]]),
                size,
            }
        }
        Cut::Part(from, percent) => {
            let scale = unit * percent / 100.0;
            if scale <= 0.0 {
                return Fits {
                    part: None,
                    size: [0.0; 2],
                };
            }
            let from = [0, 1].map(|axis| from[axis].clamp(0.0, image[axis]));
            // Where the picture ends, nothing is drawn any more.
            let part = [0, 1].map(|axis| (size[axis] / scale).min(image[axis] - from[axis]));
            Fits {
                part: Some([from[0], from[1], part[0], part[1]]),
                size: part.map(|length| length * scale),
            }
        }
    }
}

/// Shows the picture whose turn it is.
fn take_turns(
    time: Option<Res<'_, Time<Real>>>,
    mut pictures: Query<'_, '_, (&Shows, &mut ImageNode, &Fitted)>,
) {
    let Some(time) = time.filter(DetectChanges::is_changed) else {
        return;
    };
    // One that is missing gets no turn. The boxes are those of what is on the screen, or of the menu that was closed last and
    // that nobody sees, and never both.
    let there = pictures.iter().filter_map(|(shows, ..)| shows.turn);
    let there: Vec<_> = there.map(|turn| (turn.place, turn.number)).collect();
    for (shows, mut picture, _) in &mut pictures {
        let Some(turn) = shows.turn else { continue };
        let here = there.iter().filter(|(place, _)| *place == turn.place);
        let before = here.clone().filter(|(_, number)| *number < turn.number);
        let seen = seen(&turn, before.count(), here.count(), time.elapsed());
        let colour = colour(shows, seen);
        if picture.color != colour {
            picture.color = colour;
        }
    }
}

/// How much of a picture is seen at a time, up to 1. It is this one of so many, and the later ones lie over it.
fn seen(turn: &Turn, place: usize, of: usize, time: Duration) -> f32 {
    let each = turn.each.as_secs_f64();
    if of < 2 || each <= 0.0 {
        return if place == 0 { 1.0 } else { 0.0 };
    }
    let turns = time.as_secs_f64() / each;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is a small whole number"
    )]
    let now = (turns.floor() % of_f64(of)) as usize;
    let left = (1.0 - turns.fract()) * each;
    let over = turn.over.as_secs_f64();
    #[expect(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
    let gone = if left < over {
        (1.0 - left / over) as f32
    } else {
        0.0
    };
    let next = (now + 1) % of;
    if place == now {
        // The next one comes on top of it. Only the first one is below, so there this one goes.
        if next < now { 1.0 - gone } else { 1.0 }
    } else if place == next {
        if next < now { 1.0 } else { gone }
    } else {
        0.0
    }
}

fn of_f64(number: usize) -> f64 {
    f64::from(u32::try_from(number).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests;
