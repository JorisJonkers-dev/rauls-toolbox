// SPDX-License-Identifier: GPL-3.0-only

//! Measures a text, breaks it into lines and sets it, letter by letter.
//!
//! A letter that the font lacks comes from another one, which this crate does not know. So everything here asks for the
//! width of such a letter, in pixels of this font.

use std::ops::Range;

use crate::font::{Font, Letter};

/// One line of a text.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// The part of the text in it, without the blanks at its end.
    pub text: Range<usize>,
    /// How wide that is.
    pub width: f32,
}

/// What stands in a line, from the left to the right.
#[derive(Debug, Clone, PartialEq)]
pub enum Set<'a> {
    /// A letter of the font.
    Letter {
        /// Where its left edge is.
        left: f32,
        /// What it looks like.
        letter: &'a Letter,
    },
    /// Letters after each other that the font lacks.
    Lacking {
        /// Where the first one begins.
        left: f32,
        /// How wide they are together.
        width: f32,
        /// The letters.
        text: &'a str,
    },
}

impl Font {
    fn advance(&self, letter: char, lacking: &impl Fn(char) -> f32) -> f32 {
        self.letter(letter)
            .map_or_else(|| lacking(letter), Letter::advance)
    }

    /// How wide a text is that stays in one line.
    #[must_use]
    pub fn width(&self, text: &str, lacking: &impl Fn(char) -> f32) -> f32 {
        text.chars().map(|one| self.advance(one, lacking)).sum()
    }

    /// The lines of a text of which none is wider than `most`, unless it has a single letter. It breaks at blanks, and
    /// within a word only when that alone is too wide `[hypothesis]` (C14).
    #[must_use]
    pub fn lines(
        &self,
        text: &str,
        most: Option<f32>,
        lacking: &impl Fn(char) -> f32,
    ) -> Vec<Line> {
        // What comes out of adding up widths can be a little more than the room.
        let most = most.map_or(f32::INFINITY, |most| most + 0.01);
        let mut lines = Vec::new();
        let mut start = 0;
        for all in text.split('\n') {
            self.broken(text, start..start + all.len(), most, lacking, &mut lines);
            start += all.len() + 1;
        }
        lines
    }

    fn broken(
        &self,
        text: &str,
        all: Range<usize>,
        most: f32,
        lacking: &impl Fn(char) -> f32,
        lines: &mut Vec<Line>,
    ) {
        let mut push = |line: Range<usize>| {
            let line = line.start..line.start + text[line].trim_end().len();
            lines.push(Line {
                width: self.width(&text[line.clone()], lacking),
                text: line,
            });
        };
        let mut start = all.start;
        // Where the line may break, and how wide it is up to here.
        let mut last_blank = None;
        let mut width = 0.0;
        for (at, letter) in text[all.clone()].char_indices() {
            let at = all.start + at;
            let next = at + letter.len_utf8();
            let is_blank = letter.is_whitespace() && letter != '\u{a0}';
            width += self.advance(letter, lacking);
            if is_blank {
                last_blank = Some(next);
            } else if width > most && at > start {
                let end = last_blank.take().unwrap_or(at);
                push(start..end);
                start = end;
                width = self.width(&text[start..next], lacking);
            }
        }
        push(start..all.end);
    }

    /// Where each letter of a line stands. Its first letter begins at 0.
    #[must_use]
    pub fn set<'a>(&'a self, line: &'a str, lacking: &impl Fn(char) -> f32) -> Vec<Set<'a>> {
        let mut all = Vec::new();
        let mut from = 0.0;
        // Where the letters begin that the font lacks.
        let mut gap: Option<(usize, f32)> = None;
        let close = |gap: &mut Option<(usize, f32)>, at: usize, to: f32, all: &mut Vec<_>| {
            if let Some((start, left)) = gap.take() {
                all.push(Set::Lacking {
                    left,
                    width: to - left,
                    text: &line[start..at],
                });
            }
        };
        for (at, one) in line.char_indices() {
            let Some(letter) = self.letter(one) else {
                gap.get_or_insert((at, from));
                from += lacking(one);
                continue;
            };
            close(&mut gap, at, from, &mut all);
            if letter.is_seen() {
                let left = from + letter.before;
                all.push(Set::Letter { left, letter });
            }
            from += letter.advance();
        }
        close(&mut gap, line.len(), from, &mut all);
        all
    }
}
