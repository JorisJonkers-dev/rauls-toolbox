// SPDX-License-Identifier: GPL-3.0-only

//! How large the letters of a menu file are, as long as no reader of the fonts of the game says it.
//!
//! A file names a font by its number, and the eight numbers of the game are `[documented]` (C31 of
//! `specs/menus/menu-files.md`). How high the letters of each are is a `[hypothesis]`: the numbers here are ours. They follow
//! the names that the fonts have in the settings file of the game, which say of each whether it is large.

use nvsim_menu::{Justify, Rect, Words};

/// How high the letters of each font are, in the units of a menu file, from number 1 on.
const HIGH: [f32; 8] = [30.0, 30.0, 23.0, 38.0, 26.0, 38.0, 30.0, 34.0];
/// How wide a letter is, as a part of how high it is. The free fonts for the display are about so narrow.
const WIDE: f32 = 0.48;
/// How high a line is, as a part of its letters.
pub const LINE: f32 = 1.2;

/// How high the letters of a font are.
pub fn size(font: u16) -> f32 {
    let at = usize::from(font).saturating_sub(1);
    HIGH.get(at).copied().unwrap_or(HIGH[0])
}

/// How wide and how high a text is, from the number of its letters.
pub fn extent(words: &Words) -> [f32; 2] {
    let size = size(words.font);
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

/// Where a text is drawn: from the x of its tile it goes to the right, to the left or to both sides `[documented]` (C15).
/// Without a width at which it breaks there is room for all of it.
pub fn place(words: &Words, rect: Rect) -> Rect {
    let [wide, high] = extent(words);
    // A guess that is too narrow must not break a line that the file has in one.
    let width = words.wrap.unwrap_or(2.0 * wide + 100.0);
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
pub fn seen(words: &Words, rect: Rect) -> Rect {
    let [wide, high] = extent(words);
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
