// SPDX-License-Identifier: GPL-3.0-only

//! Texts in the letters of the game: each letter is a part of the picture that has them all.
//!
//! [`Written`] is a text whose letters have their places, as plain data. The systems here put a box on the screen for each
//! of them, inside the one box of the text. So a text that gets longer changes nothing around it. A letter that the font of
//! the game lacks is one of the free font that stands for it.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::HashMap;

use bevy::asset::Handle;
use bevy::color::Color;
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::hierarchy::{ChildOf, Children};
use bevy::ecs::query::Changed;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::{Commands, Query, Res, ResMut, ScheduleSystem};
use bevy::image::Image;
use bevy::text::FontWeight;
use bevy::ui::LayoutConfig;
use nvdata_font::Set;
use nvengine_assets::{AssetLoader, GameFiles, Loads, TextureKind};
use nvengine_ui::tiles::GameFont;
use nvengine_ui::{Cut, Rect, Side, Source, Within};

use crate::art::{Shows, What};
use crate::draw::text;
use crate::free::Fonts;
use crate::pieces::{Words, at};

/// How high a line of the free letters is, as a part of them, and how far they stand below its upper end.
const LINE: f32 = 1.2;
const BASELINE: f32 = 1.0;
/// From how many times the size that they have in their picture letters are large ([`TextureKind::LargeLetters`]).
const LARGE: f32 = 1.5;

/// How a text of the game is to be set.
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    /// How wide the place for it is.
    pub room: f32,
    /// How large a pixel of the font is.
    pub unit: f32,
    pub colour: Color,
    /// At which side its lines stand.
    pub set: Side,
    /// The most lines, or 0 for any number.
    pub lines: u16,
}

/// A text of which each letter has its place.
#[derive(Component, Debug, Clone, PartialEq)]
// state: presentation
pub struct Written {
    /// The picture with the letters.
    sheet: String,
    colour: Color,
    /// How large a pixel of the picture is.
    unit: f32,
    /// The part of the picture that each letter is, as shares of it: left, upper end, width and height. And its place.
    letters: Vec<([f32; 4], Rect)>,
    /// What the font lacks.
    lacking: Vec<(Rect, Words)>,
    /// How high all lines are.
    pub height: f32,
    /// Whether a soft dark shade lies behind the letters. Large ones have none.
    pub shaded: bool,
}

impl Written {
    /// The colours of its letters.
    pub fn colours(&mut self) -> impl Iterator<Item = &mut Color> {
        let lacking = self.lacking.iter_mut();
        std::iter::once(&mut self.colour).chain(lacking.map(|(_, words)| &mut words.colour))
    }

    /// What its picture is read as.
    fn kind(&self) -> TextureKind {
        if self.is_large() {
            TextureKind::LargeLetters
        } else if self.shaded {
            TextureKind::Shaded
        } else {
            TextureKind::Colour
        }
    }

    /// Whether its letters are much larger than those in the picture.
    fn is_large(&self) -> bool {
        self.unit >= LARGE
    }

    pub fn new(text: &str, font: &GameFont, number: nvengine_ui::Font, how: Setting) -> Self {
        let Setting {
            room,
            unit,
            colour,
            set,
            lines: most,
        } = how;
        let table = font.table();
        let lacking = |letter| font.lacking(letter);
        // A place that was made for this text can be a little too narrow after its numbers were changed to those of the screen.
        let lines = table.lines(text, Some(room / unit * 1.001 + 0.5), &lacking);
        let most = if most == 0 { usize::MAX } else { most.into() };
        let mut all = Self {
            sheet: font.sheet().to_owned(),
            colour,
            unit,
            letters: Vec::new(),
            lacking: Vec::new(),
            height: 0.0,
            shaded: false,
        };
        for line in lines.into_iter().take(most) {
            let free = room - line.width * unit;
            let start = match set {
                Side::Start => 0.0,
                Side::Middle => free / 2.0,
                Side::End => free,
            };
            let stands = all.height + table.baseline() * unit;
            for one in table.set(&text[line.text], &lacking) {
                match one {
                    Set::Letter { left, letter } => {
                        let [x, y, right, bottom] = letter.share;
                        let place = Rect {
                            left: start + left * unit,
                            top: stands - letter.above * unit,
                            width: letter.size[0] * unit,
                            height: letter.size[1] * unit,
                        };
                        all.letters.push(([x, y, right - x, bottom - y], place));
                    }
                    Set::Lacking { left, width, text } => {
                        let size = font.stand_in_size() * unit;
                        let place = Rect {
                            left: start + left * unit,
                            top: stands - BASELINE * size,
                            width: width * unit,
                            height: LINE * size,
                        };
                        let words = Words {
                            text: text.to_owned(),
                            font: number,
                            size,
                            weight: FontWeight::NORMAL,
                            line: LINE,
                            colour,
                            set: Side::Start,
                            breaks: false,
                        };
                        all.lacking.push((place, words));
                    }
                }
            }
            all.height += table.height() * unit;
        }
        all
    }

    /// How many letters are out of the picture of the game, and how many runs of others there are.
    #[cfg(test)]
    pub const fn count(&self) -> [usize; 2] {
        [self.letters.len(), self.lacking.len()]
    }
}

/// The pictures with letters that were needed. They stay, so that a menu that opens again has its texts at once.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Sheets(HashMap<(String, TextureKind), Handle<Image>>);

/// The systems that put the letters into the box of their text. They come before those that bring the pictures.
pub fn systems() -> ScheduleConfigs<ScheduleSystem> {
    let keep = keep
        .run_if(resource_exists::<GameFiles>)
        .run_if(resource_exists::<Loads<Image>>);
    (write, keep).chain()
}

fn write(
    mut commands: Commands<'_, '_>,
    texts: Query<'_, '_, (Entity, &Written), Changed<Written>>,
    fonts: Res<'_, Fonts>,
) {
    // Bevy moves every box to a whole pixel. Letters beside each other would then be nearer or further apart by turns.
    let anywhere = LayoutConfig {
        use_rounding: false,
    };
    for (entity, written) in &texts {
        commands.entity(entity).despawn_related::<Children>();
        let sheet = written.sheet.clone();
        let what = if written.is_large() {
            What::LargeLetters(sheet)
        } else {
            What::File(Source::Game(sheet))
        };
        for (share, place) in &written.letters {
            let shows = Shows {
                what: what.clone(),
                tones: None,
                cut: Cut::Share(*share, Within::Whole),
                tint: Some(written.colour),
                solid: 1.0,
                size: [place.width, place.height],
                unit: written.unit,
                turn: None,
                shaded: written.shaded,
            };
            commands.spawn((at(*place), anywhere, shows, ChildOf(entity)));
        }
        for (place, words) in &written.lacking {
            commands.spawn((at(*place), text(words, &fonts), ChildOf(entity)));
        }
    }
}

fn keep(
    texts: Query<'_, '_, &Written, Changed<Written>>,
    files: Res<'_, GameFiles>,
    mut sheets: ResMut<'_, Sheets>,
    mut loader: AssetLoader<'_, Image>,
) {
    if files.is_changed() {
        sheets.0.clear();
    }
    for written in &texts {
        let kind = written.kind();
        let sheet = sheets.0.entry((written.sheet.clone(), kind));
        sheet.or_insert_with(|| loader.load(&written.sheet, kind));
    }
}

#[cfg(test)]
pub(crate) mod tests;
