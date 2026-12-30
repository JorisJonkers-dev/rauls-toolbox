// SPDX-License-Identifier: GPL-3.0-only

//! How the parts look in the modern menus of this project.
//!
//! An entry with the focus is a bar full of the accent with dark letters, and a row with a value has a frame then. Both are seen
//! without their colour. What has no focus has no box at all. A label or a value that is too long for its row ends with three
//! dots.
//!
//! The numbers are those of the drawings of the menus, which are 1080 high; [`drawn`] turns them into the unit of the theme.

use bevy::color::Color;
use bevy::ui::{
    AlignItems, BorderRadius, FlexDirection, FlexWrap, JustifyContent, Node, Overflow,
    PositionType, UiRect, percent, px,
};
use nvengine_ui::looks::drawn;
use nvengine_ui::{AboutBox, Colour, Font, Hint, Kind, Letters, Look, Moon, Rect};

use super::placed::{Unit, at as at_place};
use super::{Build, Spot, Words, below, beside, colour, part_of};
use crate::art::Shows;
use crate::measure;

/// How far the words in a box or in a bar are from its left and its right side.
pub const INSIDE: f32 = drawn(24.0);
/// The room between two entries below each other.
pub const BETWEEN: f32 = drawn(3.0);
/// The frame around a row with the focus.
pub const FRAME: f32 = drawn(2.0);
/// The line around a box and between what is in it.
pub const LINE: f32 = drawn(1.0);
/// The line between what is said about a part and what is known about it. On a screen that is 720 high it is one whole pixel, because a
/// thinner one is gone wherever its two ends come onto the same pixel.
const RULE: f32 = drawn(1.5);
/// How high a line of text is, as a part of its letters.
const LINE_OF_TEXT: f32 = 1.35;
/// The room between a label and its control.
pub const GAP: f32 = drawn(24.0);

impl Build<'_> {
    /// Words with these letters. More than so many lines of this length end with three dots. With no lines there are as many
    /// as it needs. Where the lines end is said here and not by what draws, as long as anybody knows how much room there is.
    pub fn written(
        &mut self,
        within: usize,
        text: &str,
        [size, room]: [f32; 2],
        lines: u16,
        (font, letters): (Font, Colour),
    ) -> usize {
        // A title is in large letters, whoever wrote it. In the look of a game its names can have the same font.
        let theme = self.theme;
        let is_worn = theme.worn && font == theme.title_font && size > 1.5 * theme.heading;
        let is_title = font == Font::Heading || is_worn;
        let large = is_title.then(|| text.to_uppercase());
        let text = large.as_deref().unwrap_or(text);
        if let Some(at) = self.in_its_letters(within, text, [size, room], lines, (font, letters)) {
            return at;
        }
        let knows = room.is_finite();
        let text = if !knows {
            text.into()
        } else if lines == 0 {
            measure::in_lines(font, size, text, room).into()
        } else {
            let cut = measure::cut(font, size, text, room, lines);
            match (is_title, lines) {
                (_, 1) => cut,
                (true, _) => measure::evened(font, size, &cut, room).into(),
                (false, _) => measure::in_lines(font, size, &cut, room).into(),
            }
        };
        let at = self.words(within, &text, size, letters);
        if let Some(words) = &mut self.pieces[at].words {
            *words = Words {
                font,
                line: if is_title { 0.95 } else { LINE_OF_TEXT },
                breaks: lines != 1 && !knows,
                ..words.clone()
            };
        }
        self.pieces[at].node.flex_shrink = 0.0;
        at
    }

    /// The letters of the name of a part.
    pub(super) fn letters_at_rest(&self, at: usize) -> Colour {
        let part = &self.shown.tree.parts()[at];
        // The ground of the row with the focus is lighter in the look of a game, and so are all letters on it.
        if self.theme.worn && self.shown.focus == Some(at) {
            self.theme.bright
        } else if part.off || part.locked {
            self.theme.faint
        } else {
            self.theme.letters
        }
    }

    /// The letters of the value of a part. In the look of a game they are a little brighter than its name.
    pub(super) fn letters_of_a_value(&self, at: usize) -> Colour {
        /// So much, in percent of the way to white.
        const BRIGHTER: u8 = 20;
        let part = &self.shown.tree.parts()[at];
        let is_plain = !self.theme.worn || part.off || part.locked;
        if is_plain || self.shown.focus == Some(at) {
            self.letters_at_rest(at)
        } else {
            self.theme.accent.lighter(BRIGHTER)
        }
    }

    /// The letters of the name and the value of a part. In the look of a game those of one that cannot be used have no glow.
    pub(super) fn font_of(&self, at: usize) -> Font {
        let part = &self.shown.tree.parts()[at];
        if self.theme.worn && (part.off || part.locked) {
            self.theme.filled
        } else {
            self.theme.strong
        }
    }

    /// Something that a player presses. The bar comes first, and then its words.
    pub fn entry(&mut self, within: usize, at: usize, text: &str) -> usize {
        let theme = self.theme;
        let tree = self.shown.tree;
        let part = &tree.parts()[at];
        let has_focus = self.shown.focus == Some(at);
        let is_quiet = part.off || part.locked;
        let is_key = part
            .parent
            .is_some_and(|around| matches!(tree.parts()[around].kind, Kind::Row { even: true }));
        let node = Node {
            min_height: px(theme.row),
            padding: UiRect::axes(px(INSIDE - FRAME), px(drawn(6.0))),
            border: UiRect::all(px(FRAME)),
            border_radius: BorderRadius::all(px(theme.round)),
            ..beside(GAP)
        };
        if theme.worn {
            return self.worn_entry(within, at, text, node);
        }
        let ground = match (has_focus, is_quiet) {
            (true, false) => theme.accent,
            // Nothing happens with it, and it is seen where the player is.
            (true, true) => theme.focus,
            (false, _) if is_key => theme.track,
            (false, _) => theme.part.at(0),
        };
        let row = self.filled(within, node, ground);
        let line = if has_focus && (is_quiet || theme.framed) {
            theme.bright
        } else {
            ground
        };
        self.pieces[row].border = colour(line);
        let letters = match (has_focus, is_quiet) {
            (true, false) => theme.on_accent,
            (true, true) => theme.quiet_letters,
            (false, _) => self.letters_at_rest(at),
        };
        let font = if is_quiet && theme.font == Font::Display {
            theme.font
        } else {
            theme.strong
        };
        let of_note = [drawn(20.0), f32::INFINITY];
        let mut room = self.room - 2.0 * INSIDE;
        if let Some(note) = &part.note {
            room -= GAP + self.wide(theme.strong, of_note[0], note);
        }
        // A sentence that somebody says goes on in the next line, so all of it is read.
        let words = self.written(row, text, [theme.plain, room.max(0.0)], 0, (font, letters));
        let node = &mut self.pieces[words].node;
        node.flex_grow = 1.0;
        node.flex_shrink = 1.0;
        node.min_width = px(0);
        if let Some(note) = &part.note {
            let letters = match (has_focus, is_quiet) {
                (true, false) => theme.on_accent,
                (false, true) => theme.faint,
                _ => theme.quiet_letters,
            };
            self.written(row, note, of_note, 1, (theme.strong, letters));
        }
        row
    }

    /// The row of a part with a value: its label, whether the value is another one than at first, and the box for the value on the
    /// right, which is so wide.
    pub(super) fn row(&mut self, within: usize, at: usize, wide: f32) -> usize {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let has_focus = self.shown.focus == Some(at);
        let node = Node {
            min_height: px(theme.row),
            padding: UiRect::horizontal(px(INSIDE - FRAME)),
            border: UiRect::all(px(FRAME)),
            border_radius: BorderRadius::all(px(theme.round)),
            ..beside(GAP)
        };
        let ground = if has_focus {
            theme.focus
        } else {
            theme.part.at(0)
        };
        let row = self.filled(within, node, ground);
        let line = match (has_focus, part.off || part.locked) {
            (false, _) => ground,
            (true, false) => theme.accent,
            (true, true) => theme.faint,
        };
        self.pieces[row].border = colour(line);
        if theme.worn {
            self.pieces[row].border = Color::NONE;
            if has_focus {
                self.lines(row, FRAME, line);
            }
        }
        let label = Node {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            ..beside(drawn(14.0))
        };
        let label = self.put(Some(row), label);
        let dot = drawn(9.0);
        let room = self.room - 2.0 * INSIDE - GAP - wide;
        let room = if part.changed {
            room - dot - drawn(14.0)
        } else {
            room
        };
        let font = if has_focus || theme.worn {
            self.font_of(at)
        } else {
            theme.font
        };
        let letters = self.letters_at_rest(at);
        let size = [theme.plain, room.max(0.0)];
        let words = self.written(label, part.kind.text(), size, 1, (font, letters));
        if !room.is_finite() {
            // Nobody knows how much room there is, so a long label goes on in the next line.
            self.pieces[words].node.flex_shrink = 1.0;
            if let Some(words) = &mut self.pieces[words].words {
                words.breaks = true;
            }
        }
        if part.changed {
            let mark = Node {
                width: px(dot),
                height: px(dot),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(dot / 2.0)),
                ..Node::DEFAULT
            };
            self.filled(label, mark, theme.accent);
        }
        let control = Node {
            justify_content: JustifyContent::End,
            ..beside(drawn(20.0))
        };
        self.put(Some(row), control)
    }

    /// The value of a part, which is never longer than its room.
    fn value_of(&mut self, within: usize, at: usize, text: &str, room: f32) -> usize {
        let letters = self.letters_of_a_value(at);
        let (size, font) = ([self.theme.plain, room], self.font_of(at));
        self.written(within, text, size, 1, (font, letters))
    }

    /// How wide a line in a row is.
    fn line_in_a_row(&self) -> f32 {
        let share = if self.theme.worn { 0.32 } else { 0.36 };
        drawn(300.0).min(share * self.room)
    }

    /// A line with a value beside it.
    pub fn row_with_a_line(&mut self, within: usize, at: usize, range: [i64; 3], text: &str) {
        let long = self.line_in_a_row();
        // Beside a bar of a game there is room for its arrow, and its digits are wider.
        let [gap, number] = if self.theme.worn {
            [38.0, 58.0]
        } else {
            [24.0, 62.0]
        }
        .map(drawn);
        let number = number.max(self.wide(self.theme.strong, self.theme.plain, text));
        let control = self.row(within, at, long + gap + number);
        self.pieces[control].node.column_gap = px(gap);
        if self.theme.worn {
            self.notches(control, at, range, long);
        } else {
            self.slides(control, at, range, long);
        }
        let holder = Node {
            min_width: px(number),
            justify_content: JustifyContent::End,
            ..beside(0.0)
        };
        let holder = self.put(Some(control), holder);
        self.value_of(holder, at, text, f32::INFINITY);
    }

    /// A line that is full up to a value, and the knob on it when a player can move that.
    fn slides(&mut self, within: usize, at: usize, [least, value, most]: [i64; 3], long: f32) {
        /// How large the knob is.
        const KNOB: f32 = drawn(22.0);
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let share = part_of(value, least, most);
        // The box is higher than the line, so the mouse has something to aim at.
        let hits = Node {
            width: px(long),
            height: px(drawn(40.0)),
            ..beside(0.0)
        };
        let hits = self.put(Some(within), hits);
        let is_quiet = part.off || part.locked;
        let full = if is_quiet { theme.faint } else { theme.accent };
        self.track(hits, share, full);
        if matches!(part.kind, Kind::Slider { .. }) {
            if !self.is_below {
                self.pieces[hits].spot = Some(Spot::Line(part.id.clone()));
            }
            let knob = Node {
                position_type: PositionType::Absolute,
                left: percent(100.0 * share),
                top: px((drawn(40.0) - KNOB) / 2.0),
                width: px(KNOB),
                height: px(KNOB),
                margin: UiRect::left(px(-KNOB / 2.0)),
                border_radius: BorderRadius::all(px(KNOB / 2.0)),
                ..Node::DEFAULT
            };
            self.filled(hits, knob, self.letters_at_rest(at));
        }
    }

    /// A thin line that is full up to this share of it.
    pub fn track(&mut self, within: usize, share: f32, full: Colour) {
        let high = drawn(6.0);
        let line = Node {
            flex_grow: 1.0,
            flex_shrink: 0.0,
            height: px(high),
            border_radius: BorderRadius::all(px(high / 2.0)),
            ..Node::DEFAULT
        };
        let empty = self.filled(within, line.clone(), self.theme.track);
        let done = Node {
            flex_grow: 0.0,
            width: percent(100.0 * share.clamp(0.0, 1.0)),
            ..line
        };
        self.filled(empty, done, full);
    }

    /// A switch: its knob is at the right when it is on.
    pub fn pill(&mut self, within: usize, at: usize, on: bool) {
        let [wide, high, knob] = [64.0, 34.0, 26.0].map(drawn);
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        if theme.worn {
            return self.worn_switch(within, at, on);
        }
        let control = self.row(within, at, wide);
        let hole = Node {
            width: px(wide),
            height: px(high),
            padding: UiRect::horizontal(px((high - knob) / 2.0)),
            border_radius: BorderRadius::all(px(high / 2.0)),
            justify_content: if on {
                JustifyContent::End
            } else {
                JustifyContent::Start
            },
            ..beside(0.0)
        };
        let is_quiet = part.off || part.locked;
        let (ground, dot) = match (on, is_quiet) {
            (true, false) => (theme.accent, theme.on_accent),
            (true, true) => (theme.faint, theme.ground.at(255)),
            (false, _) => (theme.track, self.letters_at_rest(at)),
        };
        let hole = self.filled(control, hole, ground);
        let dot_node = Node {
            width: px(knob),
            height: px(knob),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(px(knob / 2.0)),
            ..Node::DEFAULT
        };
        self.filled(hole, dot_node, dot);
    }

    /// One of several words, between two arrows.
    pub fn stepper(&mut self, within: usize, at: usize, options: &[String], chosen: usize) {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let is_used = !part.off && !part.locked;
        let gap = drawn(20.0);
        let [arrow, high] = [18.0, 40.0].map(drawn);
        let widths = options
            .iter()
            .map(|option| self.wide(theme.strong, theme.plain, option));
        // As wide as the longest one, so that the arrows stay where they are.
        let most = (0.42 * self.room).max(drawn(170.0));
        let wide = widths
            .fold(drawn(170.0), |one, other| one.max(1.03 * other))
            .min(most);
        let control = self.row(within, at, wide + 2.0 * (gap + arrow));
        let hits = Node {
            width: px(arrow),
            height: px(high),
            justify_content: JustifyContent::Center,
            overflow: Overflow::visible(),
            ..beside(0.0)
        };
        let has_focus = self.shown.focus == Some(at);
        let paint = |is_there: bool| match (is_there && is_used, theme.worn) {
            (true, true) if has_focus => theme.bright,
            (true, true) => theme.accent,
            (true, false) => theme.quiet_letters,
            (false, _) => theme.track,
        };
        let size = [drawn(30.0), f32::INFINITY];
        let before = self.put(Some(control), hits.clone());
        if theme.worn {
            self.arrow(before, false, None, paint(chosen > 0));
        } else {
            let letters = (Font::Strong, paint(chosen > 0));
            self.written(before, "\u{2039}", size, 1, letters);
        }
        let middle = Node {
            width: px(wide),
            justify_content: JustifyContent::Center,
            ..beside(0.0)
        };
        let middle = self.put(Some(control), middle);
        self.value_of(middle, at, &options[chosen], wide);
        let after = self.put(Some(control), hits);
        let is_there = chosen + 1 < options.len();
        if theme.worn {
            self.arrow(after, true, None, paint(is_there));
        } else {
            self.written(after, "\u{203a}", size, 1, (Font::Strong, paint(is_there)));
        }
        if !self.is_below {
            self.pieces[before].spot = Some(Spot::Before(part.id.clone()));
        }
    }

    /// A text that the player writes.
    pub fn text_field(&mut self, within: usize, at: usize, value: &str) {
        let theme = self.theme;
        let has_focus = self.shown.focus == Some(at);
        let writing = self.shown.writing.filter(|_| has_focus);
        let wide = drawn(386.0).min(0.45 * self.room);
        let control = self.row(within, at, wide);
        let node = Node {
            width: px(wide),
            min_height: px(drawn(44.0)),
            padding: UiRect::axes(px(drawn(14.0)), px(drawn(4.0))),
            border: UiRect::all(px(LINE)),
            border_radius: BorderRadius::all(px(theme.round)),
            overflow: Overflow::clip(),
            ..beside(0.0)
        };
        let hole = self.filled(control, node, theme.ink);
        let line = if writing.is_some() {
            theme.accent
        } else {
            theme.line
        };
        self.pieces[hole].border = colour(line);
        if theme.worn {
            self.pieces[hole].border = Color::NONE;
            self.lines(
                hole,
                LINE,
                if has_focus { theme.accent } else { theme.line },
            );
        }
        let room = wide - drawn(30.0);
        match writing {
            // All of it, however long it is: he sees what he writes.
            Some(writing) => {
                let text = format!("{writing}|");
                let letters = (theme.font, theme.letters);
                let words = self.written(hole, &text, [theme.plain, room], 0, letters);
                self.pieces[words].node.flex_shrink = 1.0;
            }
            None if value.is_empty() => {
                let letters = (theme.font, theme.quiet_letters);
                let empty = self.shown.texts.empty;
                self.written(hole, empty, [theme.quiet, room], 1, letters);
            }
            None => {
                // What is in words, such as keys, is only written as it is while the player writes it.
                let part = &self.shown.tree.parts()[at];
                let value = part.note.as_deref().unwrap_or(value);
                self.value_of(hole, at, value, room);
            }
        }
    }

    /// How much there is of something: its name, a large number, the most, and a line. Several stand beside each other.
    pub fn tile(&mut self, within: usize, text: &str, value: i64, most: i64) {
        let theme = self.theme;
        let tile = self.put(Some(within), below(drawn(8.0)));
        let room = self.room;
        let letters = (theme.font, theme.quiet_letters);
        let label = [drawn(21.0), room];
        let words = self.written(tile, text, label, 1, letters);
        self.pieces[words].node.margin = UiRect::bottom(px(-drawn(10.0)));
        let numbers = Node {
            align_items: AlignItems::Baseline,
            ..beside(drawn(9.0))
        };
        let numbers = self.put(Some(tile), numbers);
        let number = grouped(value);
        let large = [drawn(54.0), f32::INFINITY];
        self.written(numbers, &number, large, 1, (Font::Heading, theme.letters));
        let of = self.shown.texts.out_of.replace("{number}", &grouped(most));
        let wide = self.wide(Font::Heading, large[0], &number);
        let size = [drawn(24.0), room - wide - drawn(9.0)];
        self.written(numbers, &of, size, 1, (theme.font, theme.quiet_letters));
        let line = self.put(Some(tile), beside(0.0));
        self.track(line, part_of(value, 0, most), theme.accent);
    }

    /// Something to reach, with a box that is full when it is done.
    pub fn goal(&mut self, within: usize, text: &str, is_done: bool) {
        let theme = self.theme;
        let hole_wide = drawn(23.0);
        let row = self.put(Some(within), beside(drawn(16.0)));
        let hole = Node {
            width: px(hole_wide),
            height: px(hole_wide),
            border: UiRect::all(px(FRAME)),
            border_radius: BorderRadius::all(px(theme.round)),
            justify_content: JustifyContent::Center,
            ..beside(0.0)
        };
        let ground = theme.faint.at(if is_done { 255 } else { 0 });
        let hole = self.filled(row, hole, ground);
        let line = if is_done { theme.faint } else { theme.accent };
        self.pieces[hole].border = colour(line);
        if is_done {
            let size = [drawn(16.0), f32::INFINITY];
            let mark = self.written(hole, "\u{2713}", size, 1, (Font::Plain, theme.ink));
            self.bold(mark);
        }
        let letters = if is_done { theme.faint } else { theme.letters };
        let room = self.room - hole_wide - drawn(16.0);
        let size = [drawn(25.0), room];
        let lines = u16::from(room.is_finite());
        self.written(row, text, size, lines, (theme.font, letters));
    }

    /// A text between the other parts of a box. Its words begin where those of the entries begin.
    pub fn text_in_a_box(&mut self, within: usize, at: usize, text: &str, look: Look) {
        let theme = self.theme;
        let dressed = self.is_dressed(at);
        if theme.worn && look == Look::Heading && !dressed {
            self.worn_heading(within, text);
            return;
        }
        let inside = if dressed { 0.0 } else { INSIDE };
        let room = (self.room - 2.0 * inside).max(0.0);
        let (size, font, letters) = match look {
            Look::Written => (theme.title, theme.strong, theme.letters),
            Look::Title => (theme.title, theme.title_font, theme.letters),
            Look::Heading => (theme.heading, theme.strong, theme.accent),
            Look::Quiet if !dressed => (theme.quiet, theme.font, theme.quiet_letters),
            Look::Warning => (theme.plain, theme.font, theme.warning),
            Look::Plain | Look::Quiet => (theme.plain, theme.font, theme.letters),
        };
        let words = self.written(within, text, [size, room], theme.lines, (font, letters));
        if dressed {
            return;
        }
        let [above, under] = match look {
            Look::Title | Look::Written => [0.0, drawn(8.0)],
            // It is as high as an entry, so a list can end where a line ends.
            Look::Heading => {
                let high = theme.row - LINE_OF_TEXT * size - drawn(10.0);
                [high.max(drawn(20.0)), drawn(10.0)]
            }
            // The answers to a question stand a little away from it.
            _ if self.is_before_a_button(at) => [drawn(6.0), drawn(22.0)],
            _ => [drawn(6.0); 2],
        };
        let around = UiRect {
            left: px(INSIDE),
            right: px(INSIDE),
            top: px(above),
            bottom: px(under),
        };
        let words = &mut self.pieces[words];
        if words.written.is_some() {
            // This box is as large as its letters.
            words.node.margin = around;
        } else {
            words.node.padding = around;
        }
    }

    /// Whether the next part below this one is a button, or begins with one as the answers of a conversation do.
    fn is_before_a_button(&self, at: usize) -> bool {
        let parts = self.shown.tree.parts();
        let Some(around) = parts[at].parent else {
            return false;
        };
        let mut below = parts[around]
            .children
            .iter()
            .skip_while(|part| **part != at);
        let next = below.nth(1).map(|part| &parts[*part]);
        let first = next.map(|next| match next.kind {
            Kind::Column { .. } => next.children.first().map_or(next, |first| &parts[*first]),
            _ => next,
        });
        first.is_some_and(|first| matches!(first.kind, Kind::Button { .. }))
    }

    /// The name of a page. That of the one that is shown is full of the accent.
    fn tab(&mut self, within: usize, at: usize, is_shown: bool, [room, inside]: [f32; 2]) {
        let theme = self.theme;
        let has_focus = self.shown.focus == Some(at);
        let node = Node {
            padding: UiRect::axes(px(inside - FRAME), px(drawn(10.0))),
            border: UiRect::all(px(FRAME)),
            border_radius: BorderRadius::all(px(theme.round)),
            ..beside(0.0)
        };
        let ground = if is_shown {
            theme.accent
        } else {
            theme.part.at(0)
        };
        let name = self.filled(within, node, ground);
        // The frame says that the focus is up here and not on the page.
        let line = if has_focus { theme.bright } else { ground };
        if theme.worn && has_focus {
            self.lines(name, FRAME, line);
        } else {
            self.pieces[name].border = colour(line);
        }
        self.told(name, at);
        let letters = if is_shown {
            theme.on_accent
        } else {
            theme.quiet_letters
        };
        let text = self.shown.tree.parts()[at].kind.text();
        let size = [theme.plain, room];
        let font = if is_shown { theme.filled } else { theme.strong };
        self.written(name, text, size, 1, (font, letters));
    }

    /// The names of the pages beside each other, between the keys that lead to the one before and to the next. When there is no
    /// room for all, those around the one that is shown are there. Pages that lie in a page have no keys of their own.
    pub fn row_of_tabs(&mut self, within: usize, at: usize, page: usize) {
        /// No name is longer than this.
        const LONGEST: f32 = drawn(330.0);
        const BETWEEN: f32 = drawn(6.0);
        let theme = self.theme;
        let tree = self.shown.tree;
        let parts = tree.parts();
        let names = &parts[at].children;
        let row = Node {
            flex_shrink: 0.0,
            ..beside(BETWEEN)
        };
        let row = self.put(Some(within), row);
        let keys = self.shown.keys;
        let mut around = tree.around(at);
        let is_inner = around.any(|part| matches!(parts[part].kind, Kind::Tabs { .. }));
        let is_seen = |key: &str| !key.is_empty() && !is_inner;
        let mut room = self.room;
        for key in [&keys.previous, &keys.next] {
            if is_seen(key) {
                room -= self.key_width(key) + drawn(18.0) + BETWEEN;
            }
        }
        let widths = names.iter().map(|&name| {
            let text = parts[name].kind.text();
            self.wide(theme.strong, theme.plain, text).min(LONGEST)
        });
        let mut widths: Vec<_> = widths.collect();
        // On a narrow screen they come closer to each other before one of them is left out.
        #[expect(clippy::cast_precision_loss, reason = "a menu has not so many pages")]
        let many = names.len().max(1) as f32;
        // A little less than there is, or the last one has no room when the numbers are rounded.
        let free = room - widths.iter().sum::<f32>() - many * BETWEEN - 0.1;
        let inside = (free / many / 2.0).clamp(LEAST_TAB_INSIDE, TAB_INSIDE);
        for width in &mut widths {
            *width += 2.0 * inside + BETWEEN;
        }
        let shown = names.iter().position(|&name| name == page);
        let seen = self::around(&widths, shown.unwrap_or_default(), room);
        if is_seen(&keys.previous) {
            let cap = self.cap(row, &keys.previous);
            self.pieces[cap].node.margin = UiRect::right(px(drawn(18.0)));
        }
        for &name in &names[seen] {
            self.tab(row, name, name == page, [LONGEST, inside]);
        }
        if is_seen(&keys.next) {
            let cap = self.cap(row, &keys.next);
            self.pieces[cap].node.margin = UiRect::left(px(drawn(18.0)));
        }
    }

    /// A key, as it is on the keyboard or on the controller.
    fn cap(&mut self, within: usize, name: &str) -> usize {
        let theme = self.theme;
        let node = Node {
            min_width: px(CAP),
            height: px(CAP),
            padding: UiRect::horizontal(px(CAP_INSIDE)),
            border: UiRect::all(px(LINE)),
            border_radius: BorderRadius::all(px(drawn(6.0))),
            justify_content: JustifyContent::Center,
            ..beside(drawn(6.0))
        };
        let cap = self.filled(within, node, theme.focus);
        if theme.worn {
            self.pieces[cap].node.border_radius = BorderRadius::ZERO;
            self.lines(cap, LINE, theme.line);
        } else {
            self.pieces[cap].border = colour(theme.track);
        }
        let (font, size) = self.letters_of_a_key(name);
        self.written(cap, name, [size, f32::INFINITY], 1, (font, theme.letters));
        cap
    }

    /// Which letters are on a key, and how large they are: the arrows look better in one than beside others.
    fn letters_of_a_key(&self, name: &str) -> (Font, f32) {
        match (name.is_ascii(), self.theme.worn) {
            (true, false) => (Font::Strong, CAP_LETTERS),
            (true, true) => (self.theme.font, CAP_LETTERS * self.theme.letter),
            (false, _) => (Font::Plain, CAP_LETTERS),
        }
    }

    fn key_width(&self, name: &str) -> f32 {
        let (font, size) = self.letters_of_a_key(name);
        let words = self.wide(font, size, name);
        (words + 2.0 * (CAP_INSIDE + LINE)).max(CAP)
    }

    /// Keys and what they do, beside each other. Those for which there is no room are left out.
    pub(super) fn hints(&mut self, within: usize, rect: Rect, hints: &[Hint], size: f32) {
        let theme = self.theme;
        let row = Node {
            column_gap: px(drawn(36.0)),
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Row,
            overflow: Overflow::clip(),
            ..at_place(rect)
        };
        let row = self.put(Some(within), row);
        let mut left = rect.width;
        for hint in hints {
            let keys: Vec<_> = hint.keys.iter().filter(|key| !key.is_empty()).collect();
            let caps: f32 = keys
                .iter()
                .map(|key| self.key_width(key) + drawn(5.0))
                .sum::<f32>();
            let words = self.wide(theme.font, size, &hint.does);
            left -= caps + drawn(6.0) + words + drawn(36.0);
            if keys.is_empty() || left < -drawn(36.0) {
                continue;
            }
            let one = self.put(Some(row), beside(drawn(11.0)));
            let caps = self.put(Some(one), beside(drawn(5.0)));
            for key in keys {
                self.cap(caps, key);
            }
            let letters = (theme.font, theme.quiet_letters);
            self.written(one, &hint.does, [size, f32::INFINITY], 1, letters);
        }
    }

    /// The colour of the line around a box. The look like the original has one colour for everything.
    pub(super) const fn line_of_a_box(&self) -> Colour {
        if self.theme.modern {
            self.theme.line
        } else {
            self.theme.accent
        }
    }

    /// A box with a thin line around it.
    pub(super) fn panel(&mut self, within: usize, node: Node, round: f32, ground: Colour) -> usize {
        let panel = self.panel_without_lines(within, node, round, ground);
        self.lines_of_a_panel(panel);
        panel
    }

    fn panel_without_lines(
        &mut self,
        within: usize,
        node: Node,
        round: f32,
        ground: Colour,
    ) -> usize {
        let round = if self.theme.worn { 0.0 } else { round };
        let node = Node {
            border: UiRect::all(px(LINE)),
            border_radius: BorderRadius::all(px(round)),
            ..node
        };
        self.filled(within, node, ground)
    }

    fn lines_of_a_panel(&mut self, panel: usize) {
        if self.theme.worn {
            self.lines(panel, FRAME, self.theme.line);
        } else {
            self.pieces[panel].border = colour(self.line_of_a_box());
        }
    }

    /// The box that says everything about the part with the focus.
    pub(super) fn about_box(&mut self, root: usize, about: &AboutBox, unit: Unit) {
        let texts = self.shown.texts;
        let theme = self.theme;
        let focus = self.shown.focus.map(|part| &self.shown.tree.parts()[part]);
        let Some(part) = focus else { return };
        let place = unit.of(about.rect);
        let node = Node {
            height: bevy::ui::Val::Auto,
            max_height: px(place.height),
            overflow: Overflow::clip(),
            ..at_place(place)
        };
        let round = about.round * unit.size;
        let round = if theme.worn { 0.0 } else { round };
        let panel = self.panel_without_lines(root, node, round, theme.ground);
        if let Some((picture, high)) = &about.picture {
            let rect = Rect {
                left: 0.0,
                top: 0.0,
                width: place.width - 2.0 * LINE,
                height: high * unit.size,
            };
            let holder = Node {
                height: px(rect.height),
                flex_shrink: 0.0,
                border_radius: BorderRadius::top(px(round)),
                ..Node::DEFAULT
            };
            let holder = self.filled(panel, holder, theme.focus);
            self.picture(holder, rect, picture, unit, None);
        }
        // Those of a game lie on the picture, and so they come after it.
        self.lines_of_a_panel(panel);
        let inside = about.inside * unit.size;
        let node = Node {
            padding: UiRect {
                left: px(inside),
                right: px(inside),
                top: px(0.875 * inside),
                bottom: px(inside),
            },
            ..below(0.0)
        };
        let all = self.put(Some(panel), node);
        let width = place.width - 2.0 * inside;
        let [name, sentence, label, value] = about.letters;
        let written = |build: &mut Self, within, text: &str, letters: Letters, room: f32| {
            let paint = theme.palette.paint(letters.paint);
            let size = [letters.size * unit.size, room];
            build.written(within, text, size, letters.lines, (letters.font, paint))
        };
        written(self, all, part.kind.text(), name, width);
        if let Some(text) = &part.about {
            let words = written(self, all, text, sentence, width);
            self.pieces[words].node.margin = UiRect::top(px(drawn(8.0)));
        }
        let now = now(&part.kind, texts.on, texts.off);
        // Whoever knows that another value is in force says so.
        let is_said = part.facts.iter().any(|[what, _]| what == texts.fact_now);
        let now = now.filter(|_| !part.locked && !is_said);
        let now = now.map(|now| [texts.fact_now.to_owned(), now]);
        let facts: Vec<_> = now.into_iter().chain(part.facts.iter().cloned()).collect();
        if facts.is_empty() {
            return;
        }
        let rule = Node {
            height: px(RULE),
            margin: UiRect::vertical(px(0.6875 * inside)),
            flex_shrink: 0.0,
            ..Node::DEFAULT
        };
        if theme.worn {
            self.rule(all, rule);
        } else {
            self.filled(all, rule, self.line_of_a_box());
        }
        let row = Node {
            align_items: AlignItems::Start,
            // Facts that have no room beside the others go on below them.
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(drawn(16.0)),
            ..beside(drawn(44.0))
        };
        let row = self.put(Some(all), row);
        for [what, is] in &facts {
            let column = self.put(Some(row), below(0.0));
            written(self, column, what, label, width);
            written(self, column, is, value, width);
        }
    }

    pub(super) fn moon(&mut self, within: usize, rect: Rect, moon: Moon) {
        let node = self.put(Some(within), at_place(rect));
        self.pieces[node].shows = Some(Shows::moon(moon, [rect.width, rect.height]));
    }
}

/// How far the name of a page is from the ends of its bar.
const TAB_INSIDE: f32 = drawn(26.0);
/// The same where there is hardly enough room for all of them.
const LEAST_TAB_INSIDE: f32 = drawn(10.0);
/// How high a key is, and how wide at least.
const CAP: f32 = drawn(34.0);
const CAP_INSIDE: f32 = drawn(9.0);
const CAP_LETTERS: f32 = drawn(18.0);

/// The value that a part has now, as the player reads it.
fn now(kind: &Kind, on: &str, off: &str) -> Option<String> {
    match kind {
        Kind::Switch { on: is_on, .. } => Some(if *is_on { on } else { off }.to_owned()),
        Kind::Slider { value, .. } => Some(value.to_string()),
        Kind::Choice {
            options, chosen, ..
        } => options.get(*chosen).cloned(),
        _ => None,
    }
}

/// Which of these beside each other are seen, so that this one is among them and they need no more than the room.
fn around(widths: &[f32], shown: usize, room: f32) -> std::ops::Range<usize> {
    let mut seen = shown..(shown + 1).min(widths.len());
    let mut left = room - widths.get(shown).copied().unwrap_or_default();
    loop {
        let after = widths.get(seen.end).copied();
        let before = seen.start.checked_sub(1).map(|at| widths[at]);
        // The nearer end first, so the one that is shown stays about in the middle.
        let ahead = seen.end - shown <= shown - seen.start + 1;
        match (before, after) {
            (_, Some(wide)) if wide <= left && (ahead || before.is_none_or(|wide| wide > left)) => {
                left -= wide;
                seen.end += 1;
            }
            (Some(wide), _) if wide <= left => {
                left -= wide;
                seen.start -= 1;
            }
            _ => return seen,
        }
    }
}

/// A number with its thousands apart.
fn grouped(number: i64) -> String {
    let digits = number.unsigned_abs().to_string();
    let mut all = String::new();
    if number < 0 {
        all.push('-');
    }
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            all.push(',');
        }
        all.push(digit);
    }
    all
}

/// The colours from the first stop to the last, each at its share of the way.
pub type Fade = Vec<(f32, Color)>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_number_has_its_thousands_apart() {
        let all = [0, 71, 1_340, -12, 1_000_000].map(grouped);
        assert_eq!(all, ["0", "71", "1,340", "-12", "1,000,000"]);
    }

    #[test]
    fn the_page_that_is_shown_is_among_the_names_that_have_room() {
        let widths = [10.0; 9];
        assert_eq!(around(&widths, 0, 90.0), 0..9);
        assert_eq!(around(&widths, 0, 35.0), 0..3);
        assert_eq!(around(&widths, 8, 35.0), 6..9);
        assert_eq!(around(&widths, 4, 30.0), 3..6);
        // Also when there is no room at all.
        assert_eq!(around(&widths, 4, 0.0), 4..5);
        assert_eq!(around(&[], 0, 30.0), 0..0);
    }
}
