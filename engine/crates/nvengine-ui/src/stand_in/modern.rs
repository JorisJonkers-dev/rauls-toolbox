// SPDX-License-Identifier: GPL-3.0-only

//! What the modern menus of this project share: how far everything stays from the edges, the title, the entries on the left, the
//! line of keys at the lower end, and what makes the picture behind them dark enough to read on.
//!
//! The numbers are those of the drawings of the menus, which are 1080 high, and [`px`] turns them into the unit of a theme.
//! When the player makes the menus larger, there is less room in that unit: the title gets smaller first, then a list
//! scrolls, and what stands beside the entries is left out.

use crate::arrange::{Arrangement, Asked, Decor, Drawn, Hint, Letters, Paint, Placed, Side, Tint};
use crate::looks::drawn as px;
use crate::outfit::Outfit;
use crate::places::Rect;
use crate::stand_in::Shares;
use crate::theme::{Colour, Theme};

/// How high an entry is, with the room to the next one.
pub const ENTRY: f32 = 65.0;
/// How high a line of the settings is. There is no room between them.
pub const ROW: f32 = 62.0;
/// How wide the entries are.
const ENTRIES: f32 = 480.0;
/// How far the words of an entry are from the end of its bar, which stands out to the left by so much.
pub const INSIDE: f32 = 24.0;

/// The screen, in the numbers of the drawings.
#[derive(Debug, Clone, Copy)]
pub struct Page {
    shares: Shares,
    /// How wide it is.
    pub wide: f32,
    /// How high it is.
    pub high: f32,
    /// How far everything stays away from the left and the right side.
    pub side: f32,
    /// How large everything is that shrinks on a low screen, as a part of 1.
    pub low: f32,
}

impl Page {
    pub fn of(menu: &Asked<'_>) -> Self {
        Self::on(menu.screen)
    }

    /// A screen of this size, in the unit of a theme.
    pub fn on(screen: [f32; 2]) -> Self {
        let shares = Shares::on(screen);
        let [wide, high] = screen.map(|length| length / px(1.0));
        Self {
            shares,
            wide,
            high,
            side: (0.067 * wide).min(96.0),
            low: (high / 1080.0).min(1.0),
        }
    }

    /// An arrangement of nothing on this screen.
    pub fn arrangement(self) -> Arrangement {
        self.shares.arrangement()
    }

    /// All of the screen.
    pub const fn all(self) -> Rect {
        self.shares.all()
    }

    /// The upper end of the title.
    pub fn top(self) -> f32 {
        88.0 * self.low * self.low
    }

    /// The upper end of the line with the keys.
    pub fn foot(self) -> f32 {
        self.high - 34.0 - 48.0 * self.low
    }

    /// Where the entries end. Below them is the sentence about the one with the focus.
    pub fn end_of_entries(self) -> f32 {
        self.foot() - 54.0
    }

    /// How wide the entries are.
    pub fn entries(self) -> f32 {
        ENTRIES.min(self.wide - 2.0 * self.side + 2.0 * INSIDE)
    }

    /// What is free to the right of the entries.
    pub fn beside(self) -> f32 {
        /// The least room between the two.
        const GAP: f32 = 60.0;
        self.wide - 2.0 * self.side + INSIDE - self.entries() - GAP
    }

    /// The words of the part with this name.
    pub fn words(menu: &Asked<'_>, id: &str) -> Option<String> {
        let part = menu.tree.find(&id.into())?;
        Some(menu.tree.parts()[part].kind.text().to_owned())
    }

    /// A place, in the numbers of the drawings.
    pub fn at(left: f32, top: f32, wide: f32, high: f32) -> Rect {
        Rect {
            left: px(left),
            top: px(top),
            width: px(wide.max(0.0)),
            height: px(high.max(0.0)),
        }
    }
}

/// Letters as the theme has them, this large.
pub fn letters(theme: &Theme, size: f32) -> Letters {
    Letters {
        font: theme.font,
        size: px(size * theme.letter),
        paint: ours(theme.letters),
        set: Side::Start,
        lines: 1,
    }
}

/// The same ones, less bright.
pub fn quiet(theme: &Theme, size: f32) -> Letters {
    Letters {
        paint: ours(theme.quiet_letters),
        ..letters(theme, size)
    }
}

/// Heavier ones, for a name or a value.
pub fn strong(theme: &Theme, size: f32) -> Letters {
    Letters {
        font: theme.strong,
        ..letters(theme, size)
    }
}

/// Those of a title or of a large number.
pub fn title(theme: &Theme, size: f32) -> Letters {
    Letters {
        font: theme.title_font,
        ..letters(theme, size)
    }
}

/// How a title stands in a place.
pub struct Title {
    pub letters: Letters,
    /// How far to the right its letters go, about.
    pub wide: f32,
    pub high: f32,
}

/// A title in a place that is so wide and so high at most. It is as large as it can be, up to this size, and has at most three
/// lines.
pub fn title_in(theme: &Theme, text: &str, most: f32, [wide, high]: [f32; 2]) -> Title {
    /// How wide a letter is, as a part of how high it is. Few are wider.
    const WIDEST: f32 = 0.385;
    /// The same for most of them.
    const LETTER: f32 = 0.34;
    /// How high a line is, as the letters are.
    const LINE: f32 = 0.95;
    const LEAST: f32 = 40.0;
    // The capitals of a game are wider `[observed]`, in pictures of its menus that this engine drew.
    let (widest, usual, line) = if theme.worn {
        (0.68, 0.62, theme.letter)
    } else {
        (WIDEST, LETTER, LINE)
    };
    let words: Vec<_> = text
        .split_whitespace()
        .map(|word| word.chars().count())
        .collect();
    // How many lines there are with room for so many letters in each.
    let lines = |room: usize| {
        let mut lines = 1;
        let mut long = 0;
        for word in &words {
            if long > 0 && long + 1 + word > room {
                lines += 1;
                long = *word;
            } else {
                long += word + usize::from(long > 0);
            }
        }
        lines
    };
    let longest = words.iter().copied().max().unwrap_or_default();
    let letters = |count: usize| f32::from(u16::try_from(count).unwrap_or(u16::MAX));
    let mut size = most;
    let lines_of = loop {
        let room = wide / (widest * size);
        let fits = |count: usize| letters(count) <= room;
        let room = (longest..200).take_while(|count| fits(*count)).last();
        let lines = room.map(lines);
        match lines {
            Some(lines) if lines <= 3 && letters(lines) * line * size <= high => break lines,
            // A word that is longer than a line is cut there.
            _ if size <= LEAST => break lines.unwrap_or(1).min(3),
            _ => size -= 2.0,
        }
    };
    // What draws makes the lines about as long as each other.
    let longest = (longest..200).find(|room| lines(*room) <= lines_of);
    let longest = letters(longest.unwrap_or(200)) * usual * size;
    Title {
        letters: Letters {
            lines: u16::try_from(lines_of).unwrap_or(1),
            ..title(theme, size)
        },
        wide: longest.min(wide),
        high: letters(lines_of) * line * size,
    }
}

/// One of the colours of the theme.
pub const fn ours(colour: Colour) -> Paint {
    Paint::new(Tint::Own(colour), 100)
}

/// So solid that this share of the light that the eye sees is gone, as in the drawings. What draws mixes light itself, where
/// half of it looks like three quarters.
pub fn dark(theme: &Theme, share: f32) -> Paint {
    let left = (1.0 - share.clamp(0.0, 1.0)).powf(2.2);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to 255"
    )]
    let solid = (255.0 * (1.0 - left)).round() as u8;
    Paint {
        solid,
        ..ours(theme.ink)
    }
}

/// Something dark over the whole screen.
pub fn veil(menu: &Asked<'_>, share: f32) -> Decor {
    Decor::below(Page::of(menu).all(), Drawn::Fill(dark(menu.theme, share)))
}

/// What lies between a page that fills the screen and what is behind it.
pub fn veil_of_a_page(menu: &Asked<'_>) -> Decor {
    let paint = paint_of_a_veil(menu.theme);
    Decor::below(Page::of(menu).all(), Drawn::Veil(paint))
}

/// How dark it is behind such a page.
pub fn paint_of_a_veil(theme: &Theme) -> Paint {
    if theme.worn {
        Outfit::veil(theme)
    } else {
        dark(theme, 0.90)
    }
}

/// It gets darker and lighter over the whole screen: at each share of the way so much of the light is gone.
pub fn shade(menu: &Asked<'_>, stops: &[[f32; 2]], across: bool) -> Decor {
    /// What draws goes straight from one stop to the next, and the eye sees a curve.
    const BETWEEN: u8 = 6;
    let mut all = Vec::new();
    for pair in stops.windows(2) {
        let [[from, dark_from], [to, dark_to]] = [pair[0], pair[1]];
        for step in 0..BETWEEN {
            let way = f32::from(step) / f32::from(BETWEEN);
            let share = dark_from + way * (dark_to - dark_from);
            all.push((from + way * (to - from), dark(menu.theme, share)));
        }
    }
    if let Some([at, share]) = stops.last() {
        all.push((*at, dark(menu.theme, *share)));
    }
    let stops = all;
    Decor::below(Page::of(menu).all(), Drawn::Shade { stops, across })
}

/// It gets darker towards the lower end: how dark it is where the sentence about an entry is, above the line of keys, and at
/// the end.
pub fn shade_of_the_foot(menu: &Asked<'_>, [there, last]: [f32; 2]) -> Decor {
    let page = Page::of(menu);
    let foot = (page.end_of_entries() + 11.0) / page.high;
    let stops = [[0.0, 0.0], [foot - 0.2, 0.0], [foot, there], [1.0, last]];
    shade(menu, &stops, false)
}

/// Keys and what they do, at the lower left end. Those that have no name are left out. Two that are one letter each, such as
/// two arrows, are one key.
pub fn hints(menu: &Asked<'_>, all: &[(&[&String], &str)]) -> Decor {
    let page = Page::of(menu);
    let rect = Page::at(page.side, page.foot(), page.wide - 2.0 * page.side, 34.0);
    hints_at(menu, rect, all)
}

/// The same at another place.
pub fn hints_at(menu: &Asked<'_>, rect: Rect, all: &[(&[&String], &str)]) -> Decor {
    let hints = all.iter().filter_map(|(keys, does)| {
        let keys = keys.iter().filter(|key| !key.is_empty());
        let keys: Vec<_> = keys.map(|key| (*key).clone()).collect();
        let is_short = |key: &String| key.chars().count() == 1;
        let keys = match &keys[..] {
            [] => return None,
            [one, other] if is_short(one) && is_short(other) => vec![format!("{one} {other}")],
            _ => keys,
        };
        let does = (*does).to_owned();
        Some(Hint { keys, does })
    });
    let hints = hints.collect();
    Decor::among(rect, Drawn::Hints(hints, quiet(menu.theme, 21.0)))
}

/// The place of a few words at the lower right end, beside the keys.
pub fn at_the_foot(menu: &Asked<'_>) -> Placed {
    let page = Page::of(menu);
    // The keys take up to this much.
    let left = page.side + 500.0_f32.min(0.5 * page.wide);
    let rect = Page::at(left, page.foot() + 3.0, page.wide - page.side - left, 30.0);
    Placed::at(rect).with(Letters {
        set: Side::End,
        ..quiet(menu.theme, 21.0)
    })
}

/// The place of the sentence about the entry with the focus: right below the entries.
pub fn about(menu: &Asked<'_>) -> Placed {
    let page = Page::of(menu);
    let wide = page.wide - 2.0 * page.side;
    let rect = Page::at(page.side, page.end_of_entries() + 11.0, wide, 30.0);
    Placed::at(rect).with(quiet(menu.theme, 21.0))
}

/// The entries of the first screen and of the pause, on the left: between this height and the line of keys, at this end of it.
/// They scroll when there is not enough room.
pub fn entries(menu: &Asked<'_>, top: f32, at: Side) -> Placed {
    let page = Page::of(menu);
    let rect = Page::at(
        page.side - INSIDE,
        top,
        page.entries(),
        page.end_of_entries() - top,
    );
    let letters = Letters {
        lines: 0,
        ..strong(menu.theme, 34.0)
    };
    Placed::at(rect).with(letters).snug(at)
}

/// How high so many entries are together.
pub fn height_of(entries: usize) -> f32 {
    let entries = f32::from(u8::try_from(entries).unwrap_or(u8::MAX));
    ENTRY * entries - 3.0
}

/// How wide a text is about, when nobody measured it: never less than it is with the letters of this project, and with those of
/// a game about `[observed]`, in pictures of its menus that this engine drew.
pub fn about_as_wide(theme: &Theme, text: &str, size: f32) -> f32 {
    let letters = text.chars().count();
    let wide = if theme.worn { 0.65 } else { 0.52 };
    wide * size * f32::from(u16::try_from(letters).unwrap_or(u16::MAX))
}

#[cfg(test)]
#[path = "modern/tests.rs"]
mod tests;
