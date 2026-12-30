// SPDX-License-Identifier: GPL-3.0-only

//! How large the letters of a menu file are.
//!
//! A file names a font by its number, and the eight numbers of the game are `[documented]` (C31 of
//! `specs/menus/menu-files.md`). Where the player has the font, it says how wide each letter is and where a line breaks.
//! Without it the numbers here count, which are ours: a `[hypothesis]` that follows the names that the fonts have in the
//! settings file of the game, which say of each whether it is large.

use nvsim_menu::{Justify, Rect, Words};

use super::fonts::GameFont;

/// How high the letters of each font are, in the units of a menu file, from number 1 on.
const HIGH: [f32; 8] = [30.0, 30.0, 23.0, 38.0, 26.0, 38.0, 30.0, 34.0];
/// How wide a letter is, as a part of how high it is. The free fonts for the display are about so narrow.
const WIDE: f32 = 0.48;
/// How high a line is, as a part of its letters.
pub const LINE: f32 = 1.2;

/// How high the letters of a font are, or a line of the font of the game. One pixel of such a font is one unit of a menu file
/// `[hypothesis]`, as with a picture.
pub fn size(number: u16, font: Option<&GameFont>) -> f32 {
    if let Some(font) = font {
        return font.table().height();
    }
    let at = usize::from(number).saturating_sub(1);
    HIGH.get(at).copied().unwrap_or(HIGH[0])
}

/// How wide and how high a text is.
pub fn extent(words: &Words, font: Option<&GameFont>) -> [f32; 2] {
    if let Some(font) = font {
        let lacking = |letter| font.lacking(letter);
        let table = font.table();
        let lines = table.lines(&words.text, words.wrap, &lacking);
        let wide = lines.iter().map(|line| line.width).fold(0.0, f32::max);
        return [wide, counted(lines.len(), words) * table.height()];
    }
    let size = size(words.font, None);
    let widest = words.wrap.unwrap_or(f32::INFINITY);
    let (mut wide, mut lines) = (0.0_f32, 0.0_f32);
    for line in words.text.lines() {
        let letters = u16::try_from(line.chars().count()).unwrap_or(u16::MAX);
        let line = f32::from(letters) * WIDE * size;
        wide = wide.max(line.min(widest));
        lines += (line / widest).ceil().max(1.0);
    }
    let most = words.lines.and_then(|lines| u16::try_from(lines).ok());
    let lines = most.map_or(lines, |most| lines.min(most.into()));
    [wide, lines * LINE * size]
}

/// How many of these lines are shown.
fn counted(lines: usize, words: &Words) -> f32 {
    let most = words.lines.and_then(|most| usize::try_from(most).ok());
    let lines = most.map_or(lines, |most| lines.min(most));
    u16::try_from(lines).unwrap_or(u16::MAX).into()
}

/// Where a text is drawn: from the x of its tile it goes to the right, to the left or to both sides `[documented]` (C15).
/// Without a width at which it breaks there is room for all of it.
pub fn place(words: &Words, rect: Rect, font: Option<&GameFont>) -> Rect {
    let [wide, high] = extent(words, font);
    // A guess that is too narrow must not break a line that the file has in one.
    let width = words.wrap.unwrap_or(if font.is_some() {
        wide
    } else {
        2.0 * wide + 100.0
    });
    let x = match words.justify {
        Justify::Left => rect.x,
        Justify::Center => rect.x - width / 2.0,
        Justify::Right => rect.x - width,
    };
    Rect {
        x,
        width,
        height: high.max(rect.height),
        ..rect
    }
}

/// The part of [`place`] in which there are letters.
pub fn seen(words: &Words, rect: Rect, font: Option<&GameFont>) -> Rect {
    let [wide, high] = extent(words, font);
    let x = match words.justify {
        Justify::Left => rect.x,
        Justify::Center => rect.x - wide / 2.0,
        Justify::Right => rect.x - wide,
    };
    Rect {
        x,
        width: wide,
        height: high,
        ..rect
    }
}
