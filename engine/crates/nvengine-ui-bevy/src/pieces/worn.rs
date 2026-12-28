// SPDX-License-Identifier: GPL-3.0-only

//! How a menu of ours looks in the outfit of a game: its letters, its lines, its bars and its arrows.
//!
//! What the outfit lacks is drawn here in the same shape.

use bevy::color::{Color, LinearRgba};
use bevy::ui::{JustifyContent, Node, Overflow, PositionType, UiRect, Val, percent, px};
use nvengine_ui::looks::drawn;
use nvengine_ui::tiles::GameFont;
use nvengine_ui::{Colour, Font, Kind, Picture, Side, Worn};

use super::modern::{FRAME, GAP, INSIDE, LINE};
use super::placed::as_the_game_mixes;
use super::{Build, Spot, beside, colour, part_of};
use crate::art::{Shows, What};
use crate::letters::{Setting, Written};
use crate::measure;

/// What a text ends with that was cut.
const DOTS: &str = "...";
/// How many notches a bar has.
const NOTCHES: u8 = 25;
/// How high a bar is, and how large the arrow beside it or beside a word.
const BAR: f32 = drawn(26.0);
const ARROW: f32 = drawn(22.0);
/// So much of the notches is seen that a bar has not, in parts of 255.
const EMPTY: u8 = 56;

/// How bright the letters without a glow are in their file, where all others are as bright as can be `[observed]` (claim C16 of
/// `specs/menus/fonts.md`).
const WITHOUT_A_GLOW: f32 = 0.8;

/// The colour with which letters are multiplied that are only so bright, so that they have the brightness of others.
fn made_up_for(colour: Color, bright: f32) -> Color {
    let light = Color::srgb(bright, bright, bright).to_linear().red;
    let LinearRgba {
        red,
        green,
        blue,
        alpha,
    } = colour.to_linear();
    let [red, green, blue] = [red, green, blue].map(|part| part / light);
    Color::linear_rgba(red, green, blue, alpha)
}

/// A side of a box, for the lines around it.
const SIDES: [[bool; 2]; 4] = [[true, true], [true, false], [false, true], [false, false]];

/// A text in the letters of a game, for as much room as there is.
struct Measured<'a> {
    font: &'a GameFont,
    /// How large a pixel of the font is.
    unit: f32,
}

impl Measured<'_> {
    fn width(&self, text: &str) -> f32 {
        let lacking = |letter| self.font.lacking(letter);
        self.unit * self.font.table().width(text, &lacking)
    }

    /// The text in at most so many lines of this length. What is left out leaves three dots at the end.
    fn cut(&self, text: &str, room: f32, lines: u16) -> String {
        let lacking = |letter| self.font.lacking(letter);
        let most = usize::from(lines);
        let room = room.is_finite().then_some(room / self.unit);
        let all = self.font.table().lines(text, room, &lacking);
        let (Some(room), true) = (room, most > 0 && all.len() > most) else {
            return text.to_owned();
        };
        // The last of the lines goes on until the end, so a long word is cut too.
        let last = all[most - 1].text.start;
        let table = self.font.table();
        let left = room - table.width(DOTS, &lacking);
        let line = text[last..].lines().next().unwrap_or_default();
        let ends = line.char_indices().map(|(at, one)| at + one.len_utf8());
        let fits = |end: &usize| table.width(&line[..*end], &lacking) <= left;
        let end = ends.take_while(fits).last().unwrap_or_default();
        let kept = line[..end].trim_end_matches([' ', ',', '.', ';', ':', '-']);
        format!("{}{kept}{DOTS}", &text[..last])
    }
}

impl<'a> Build<'a> {
    /// A font of the game with letters of this size, when the player has it.
    fn of_the_game(&self, font: Font, size: f32) -> Option<Measured<'a>> {
        let Font::Game(number) = font else {
            return None;
        };
        let font = self.fonts?.get(number)?;
        let unit = size / font.table().height();
        Some(Measured { font, unit })
    }

    /// How wide a text in one line is.
    pub fn wide(&self, font: Font, size: f32, text: &str) -> f32 {
        let of_the_game = self.of_the_game(font, size);
        of_the_game.map_or_else(
            || measure::width(font, size, text),
            |measured| measured.width(text),
        )
    }

    /// Words in the letters of the game, in a box as large as they are. Nothing: the font is none of the game, or it is not there.
    pub fn in_its_letters(
        &mut self,
        within: usize,
        text: &str,
        [size, room]: [f32; 2],
        lines: u16,
        (font, letters): (Font, Colour),
    ) -> Option<usize> {
        let measured = self.of_the_game(font, size)?;
        let text = measured.cut(text, room, lines);
        let lacking = |letter| measured.font.lacking(letter);
        let within_the_room = room.is_finite().then_some(room / measured.unit);
        let table = measured.font.table();
        let widths = table.lines(&text, within_the_room, &lacking).into_iter();
        let widest = widths.map(|line| line.width).fold(0.0, f32::max) * measured.unit;
        let mut paint = colour(as_the_game_mixes(letters));
        if font == self.theme.filled {
            paint = made_up_for(paint, WITHOUT_A_GLOW);
        }
        let how = Setting {
            room: widest,
            unit: measured.unit,
            colour: paint,
            set: Side::Start,
            lines,
        };
        let written = Written::new(&text, measured.font, font, how);
        // A capital begins at the upper end of its line. Here its middle is where that of the line is.
        let node = Node {
            width: px(widest),
            height: px(written.height),
            top: px((table.height() - table.baseline()) / 2.0 * measured.unit),
            flex_shrink: 0.0,
            ..Node::DEFAULT
        };
        let at = self.put(Some(within), node);
        self.pieces[at].written = Some(written);
        Some(at)
    }

    /// A picture in a box as this says, which has the size of the picture when that has none.
    fn put_picture(
        &mut self,
        within: usize,
        node: Node,
        picture: &Picture,
        size: [f32; 2],
        paint: Colour,
        unit: f32,
    ) -> usize {
        let node = self.put(Some(within), node);
        self.pieces[node].shows = Some(Shows {
            what: What::File(picture.from.clone()),
            tones: None,
            cut: picture.cut,
            tint: Some(colour(paint)),
            solid: 1.0,
            size,
            unit,
            turn: None,
            shaded: false,
        });
        node
    }

    /// A line around a box: out of the picture that the game has for it, or as the border of the box.
    pub fn lines(&mut self, around: usize, wide: f32, paint: Colour) {
        let line = self.outfit.and_then(|outfit| outfit.line.as_ref());
        let node = &mut self.pieces[around].node;
        node.border = UiRect::all(px(wide));
        let Some(line) = line else {
            self.pieces[around].border = colour(paint);
            return;
        };
        // Nothing is seen on the border of a box that cuts off what does not fit.
        let out = if node.overflow == Overflow::clip() {
            0.0
        } else {
            -wide
        };
        for [is_across, is_first] in SIDES {
            let start = |is_there: bool| if is_there { px(out) } else { Val::Auto };
            let node = Node {
                position_type: PositionType::Absolute,
                left: start(is_across || is_first),
                right: start(is_across || !is_first),
                top: start(!is_across || is_first),
                bottom: start(!is_across || !is_first),
                width: if is_across { Val::Auto } else { px(wide) },
                height: if is_across { px(wide) } else { Val::Auto },
                ..Node::DEFAULT
            };
            self.put_picture(around, node, line, Shows::AS_ITS_BOX, paint, 1.0);
        }
    }

    /// The line that a box is, which parts what stands above it from what is below, or goes on after some words.
    pub fn rule(&mut self, within: usize, node: Node) {
        let line = self.outfit.and_then(|outfit| outfit.line.as_ref());
        let paint = self.theme.line;
        match line {
            Some(line) => self.put_picture(within, node, line, Shows::AS_ITS_BOX, paint, 1.0),
            None => self.filled(within, node, paint),
        };
    }

    /// The heading of the options below it, with a line up to the end of the list.
    pub fn worn_heading(&mut self, within: usize, text: &str) {
        let theme = self.theme;
        let under = drawn(8.0);
        let node = Node {
            // It is as high as an entry, so a list can end where a line ends.
            margin: UiRect {
                top: px((theme.row - theme.heading - under).max(drawn(12.0))),
                bottom: px(under),
                ..UiRect::horizontal(px(INSIDE))
            },
            ..beside(GAP)
        };
        let row = self.put(Some(within), node);
        let size = [theme.heading, (self.room - 2.0 * INSIDE).max(0.0)];
        self.written(row, text, size, 1, (theme.strong, theme.accent));
        let line = Node {
            height: px(LINE),
            flex_grow: 1.0,
            ..Node::DEFAULT
        };
        self.rule(row, line);
    }

    /// The colour of what a part with a value is drawn with.
    fn paint_of(&self, at: usize) -> Colour {
        let part = &self.shown.tree.parts()[at];
        let has_focus = self.shown.focus == Some(at);
        match (part.off || part.locked, has_focus) {
            (true, _) => self.theme.faint.dimmed(60),
            (false, true) => self.theme.bright,
            (false, false) => self.theme.accent,
        }
    }

    /// A bar of notches that is full up to a value, with the arrows of the game beside it while it has the focus.
    pub fn notches(&mut self, within: usize, at: usize, [least, value, most]: [i64; 3], long: f32) {
        let part = &self.shown.tree.parts()[at];
        let paint = self.paint_of(at);
        // The box is higher than the bar, so the mouse has something to aim at.
        let hits = Node {
            width: px(long),
            height: px(drawn(40.0)),
            ..beside(0.0)
        };
        let hits = self.put(Some(within), hits);
        let one = long / f32::from(NOTCHES);
        let full = (part_of(value, least, most) * f32::from(NOTCHES)).round();
        // Whoever is not at the very start sees that.
        let full = if value > least { full.max(1.0) } else { full };
        self.bar(hits, [long, one], paint.at(EMPTY));
        self.bar(hits, [full * one, one], paint);
        if let Kind::Slider { .. } = part.kind {
            if !self.is_below {
                self.pieces[hits].spot = Some(Spot::Line(part.id.clone()));
            }
            if self.shown.focus == Some(at) && !part.off && !part.locked {
                let gap = drawn(10.0);
                for (is_next, is_there) in [(false, value > least), (true, value < most)] {
                    if is_there {
                        let left = if is_next { long + gap } else { -gap - ARROW };
                        self.arrow(hits, is_next, Some(left), paint);
                    }
                }
            }
        }
    }

    /// So much of a bar, where one notch is so wide.
    fn bar(&mut self, within: usize, [long, one]: [f32; 2], paint: Colour) {
        if long <= 0.0 {
            return;
        }
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px((drawn(40.0) - BAR) / 2.0),
            width: px(long),
            height: px(BAR),
            ..Node::DEFAULT
        };
        let notch = self.outfit.and_then(|outfit| outfit.notch.as_ref());
        if let Some(Worn { picture, size }) = notch {
            self.put_picture(within, node, picture, [long, BAR], paint, one / size[0]);
            return;
        }
        let bar = self.put(Some(within), node);
        let mut left = 0.0;
        while left < long - 0.5 {
            let node = Node {
                position_type: PositionType::Absolute,
                left: px(left),
                width: px(0.7 * one),
                height: px(BAR),
                ..Node::DEFAULT
            };
            self.filled(bar, node, paint);
            left += one;
        }
    }

    /// An arrow to the value before or to the next, so far from the left side of its box. Without that it stands where it is put.
    pub fn arrow(&mut self, within: usize, is_next: bool, left: Option<f32>, paint: Colour) {
        let arrows = self.outfit.map(|outfit| &outfit.arrows);
        let arrow = arrows.and_then(|arrows| arrows[usize::from(is_next)].as_ref());
        let hits = Node {
            width: px(ARROW),
            height: px(ARROW),
            justify_content: JustifyContent::Center,
            ..beside(0.0)
        };
        let hits = match left {
            Some(left) => Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px((drawn(40.0) - ARROW) / 2.0),
                ..hits
            },
            None => hits,
        };
        let hits = self.put(Some(within), hits);
        let Some(Worn { picture, size }) = arrow else {
            let arrow = if is_next { "\u{25b6}" } else { "\u{25c0}" };
            let size = [0.8 * ARROW, f32::INFINITY];
            self.written(hits, arrow, size, 1, (Font::Plain, paint));
            return;
        };
        let unit = ARROW / size[0].max(size[1]);
        let size = size.map(|length| length * unit);
        let node = Node {
            width: px(size[0]),
            height: px(size[1]),
            flex_shrink: 0.0,
            ..Node::DEFAULT
        };
        self.put_picture(hits, node, picture, size, paint, unit);
    }

    /// Something that a player presses, as a row of the settings: the one with the focus has a line around it.
    pub fn worn_entry(&mut self, within: usize, at: usize, text: &str, bar: Node) -> usize {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let has_focus = self.shown.focus == Some(at);
        let ground = theme.focus.at(if has_focus { theme.focus.0[3] } else { 0 });
        let row = self.filled(within, bar, ground);
        if has_focus {
            let is_quiet = part.off || part.locked;
            self.lines(
                row,
                FRAME,
                if is_quiet { theme.faint } else { theme.accent },
            );
        }
        let note = part.note.as_deref();
        let mut room = self.room - 2.0 * INSIDE;
        if let Some(note) = note {
            room -= GAP + self.wide(theme.filled, theme.quiet, note);
        }
        let letters = (self.font_of(at), self.letters_at_rest(at));
        let words = self.written(row, text, [theme.plain, room.max(0.0)], 0, letters);
        self.pieces[words].node.margin = UiRect::right(Val::Auto);
        if let Some(note) = note {
            let paint = if has_focus { theme.bright } else { theme.faint };
            let letters = (theme.filled, paint);
            self.written(row, note, [theme.quiet, f32::INFINITY], 1, letters);
        }
        row
    }

    /// A switch with straight lines: its right half is full when it is on.
    pub fn worn_switch(&mut self, within: usize, at: usize, on: bool) {
        let [wide, high, inside] = [66.0, 30.0, 5.0].map(drawn);
        let theme = self.theme;
        let texts = self.shown.texts;
        let word = if on { texts.on } else { texts.off };
        let gap = drawn(20.0);
        let room = [texts.on, texts.off].map(|word| self.wide(theme.strong, theme.plain, word));
        let control = self.row(within, at, room[0].max(room[1]) + gap + wide);
        let letters = (self.font_of(at), self.letters_of_a_value(at));
        self.written(control, word, [theme.plain, f32::INFINITY], 1, letters);
        let paint = self.paint_of(at);
        let node = Node {
            width: px(wide),
            height: px(high),
            // The line around it takes the rest.
            padding: UiRect::all(px(inside - FRAME)),
            justify_content: if on {
                JustifyContent::End
            } else {
                JustifyContent::Start
            },
            ..beside(0.0)
        };
        let hole = self.put(Some(control), node);
        self.lines(hole, FRAME, paint.dimmed(if on { 100 } else { 70 }));
        let half = Node {
            width: percent(50),
            height: percent(100),
            ..Node::DEFAULT
        };
        self.filled(hole, half, if on { paint } else { paint.at(EMPTY) });
    }
}

#[cfg(test)]
mod tests;
