// SPDX-License-Identifier: GPL-3.0-only

//! Where the display stands when the player has no menu file for it, and how it looks.
//!
//! The corners are those of the original (C6 of `specs/menus/display-while-playing.md`), and everything else is ours: a line that
//! is as full as the player is well, the letters of the menus, and a soft dark ground wherever something is read, because the world
//! behind it can be as bright as the letters.

use crate::arrange::{Arrangement, Asked, Band, Decor, Drawn, Letters, Paint, Side};
use crate::looks::drawn as px;
use crate::parts::{Kind, Look};
use crate::places::Rect;
use crate::stand_in::modern::{self, Page};

/// How wide a line with an amount is, and what is seen of the compass, in the numbers of the drawings.
const WIDE: f32 = 300.0;
/// How far the lines are from the lower end.
const FROM_BELOW: f32 = 96.0;
/// How high a line with an amount is.
const HIGH: f32 = 8.0;
/// How long the compass is once around: a third of it is seen, as C12 has it.
const AROUND: f32 = 3.0 * WIDE;
/// How dark the ground is, and how far it goes over into nothing.
const GROUND: (f32, f32) = (0.42, 26.0);
/// The directions, from the north on, each an eighth of the way around further. A compass has these letters in every language that
/// this engine has.
const DIRECTIONS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
/// How large the letters of the compass are, those of most texts, and those of the thing that can be used.
const SMALL: f32 = 20.0;
const PLAIN: f32 = 22.0;
const LARGE: f32 = 28.0;

/// Puts everything where it stands.
pub fn stand_in(menu: &Asked<'_>) -> Arrangement {
    let mut all = Page::of(menu).arrangement();
    let mut on = On {
        menu,
        page: Page::of(menu),
        all: &mut all.decor,
    };
    let parts = menu.tree.parts().iter();
    for part in parts {
        match (part.id.as_str(), &part.kind) {
            ("health", Kind::Bar { text, value, most }) => {
                on.amount(text, [*value, *most], Side::Start);
            }
            ("action-points", Kind::Bar { text, value, most }) => {
                on.amount(text, [*value, *most], Side::End);
            }
            ("compass", _) => on.compass(),
            ("crosshair", Kind::Text { look, .. }) => on.crosshair(*look, !part.off),
            ("messages", Kind::Text { text, .. }) => on.messages(text),
            _ => {}
        }
    }
    on.line();
    all
}

/// The paper on which the display is drawn.
struct On<'a> {
    menu: &'a Asked<'a>,
    page: Page,
    all: &'a mut Vec<Decor>,
}

impl On<'_> {
    fn put(&mut self, rect: Rect, what: Drawn) {
        self.all.push(Decor::among(rect, what));
    }

    /// Something soft and dark behind what is read.
    fn ground(&mut self, rect: Rect) {
        let (dark, soft) = GROUND;
        let paint = modern::dark(self.menu.theme, dark);
        // Two of them are so near to each other that one would lie over what the other is for.
        self.all
            .push(Decor::below(rect, Drawn::Soft(paint, px(soft))));
    }

    fn words(&mut self, rect: Rect, text: &str, letters: Letters) {
        self.put(rect, Drawn::Words(text.to_owned(), letters));
    }

    /// The colour of a text, which is another one when it warns of something.
    fn paint(&self, look: Look) -> Paint {
        let theme = self.menu.theme;
        modern::ours(if look == Look::Warning {
            theme.warning
        } else {
            theme.letters
        })
    }

    /// How high a line of letters of this size is, in the numbers of the drawings.
    fn line_of(&self, size: f32) -> f32 {
        1.36 * size * self.menu.theme.letter
    }

    fn left(&self, side: Side) -> f32 {
        if side == Side::End {
            self.page.wide - self.page.side - WIDE
        } else {
            self.page.side
        }
    }

    /// The name of something, a line that is so full, and how much it is. It fills towards the middle of the screen.
    fn amount(&mut self, name: &str, [now, most]: [i64; 2], side: Side) {
        let theme = self.menu.theme;
        let (left, line) = (self.left(side), self.page.high - FROM_BELOW);
        let high = self.line_of(PLAIN);
        let top = line - high - 5.0;
        self.ground(Page::at(left, top, WIDE, high + 5.0 + HIGH));
        let above = Page::at(left, top, WIDE, high);
        let other = if side == Side::End {
            Side::Start
        } else {
            Side::End
        };
        let set = |letters: Letters, set| Letters { set, ..letters };
        self.words(above, name, set(modern::strong(theme, PLAIN), side));
        let number = set(modern::quiet(theme, PLAIN), other);
        self.words(above, &now.to_string(), number);
        let share = share(now, most);
        let track = Paint {
            solid: 160,
            ..modern::ours(theme.track)
        };
        self.put(Page::at(left, line, WIDE, HIGH), Drawn::Fill(track));
        let begins = if side == Side::End {
            left + (1.0 - share) * WIDE
        } else {
            left
        };
        if share > 0.0 {
            let full = Page::at(begins, line, share * WIDE, HIGH);
            self.put(full, Drawn::Fill(modern::ours(theme.accent)));
        }
    }

    /// The directions, below the line for health.
    fn compass(&mut self) {
        let theme = self.menu.theme;
        let (left, top) = (self.page.side, self.page.high - FROM_BELOW + HIGH);
        let high = self.line_of(SMALL);
        let window = Page::at(left, top, WIDE, 10.0 + high);
        self.ground(window);
        let step = AROUND / 8.0;
        let at = |number: usize| step * f32::from(u8::try_from(number).unwrap_or(0));
        let words = DIRECTIONS.iter().enumerate().map(|(number, direction)| {
            let letters = Letters {
                set: Side::Middle,
                ..modern::strong(theme, SMALL)
            };
            let place = Page::at(at(number), 9.0, step, high);
            (place, Drawn::Words((*direction).to_owned(), letters))
        });
        let ticks = (0..8).map(|number| {
            let place = Page::at(at(number) + step - 1.0, 14.0, 2.0, 12.0);
            (place, Drawn::Fill(modern::ours(theme.quiet_letters)))
        });
        let band = Band {
            things: words.chain(ticks).collect(),
            whole: px(AROUND),
            // North is in the middle of the first place.
            ahead: px((WIDE - step) / 2.0),
        };
        self.all.push(Decor {
            clip: Some(window),
            ..Decor::among(window, Drawn::Band(band))
        });
        let mark = Page::at(left + WIDE / 2.0 - 1.5, top + 1.0, 3.0, 8.0);
        self.put(mark, Drawn::Fill(modern::ours(theme.accent)));
    }

    /// A point in the middle, with a frame around it when something there can be used.
    fn crosshair(&mut self, look: Look, can_be_used: bool) {
        let paint = Paint {
            solid: 210,
            ..self.paint(look)
        };
        let around = |size: f32| {
            Page::at(
                (self.page.wide - size) / 2.0,
                (self.page.high - size) / 2.0,
                size,
                size,
            )
        };
        let (dot, frame) = (around(5.0), around(26.0));
        self.put(dot, Drawn::Fill(paint));
        if can_be_used {
            self.put(frame, Drawn::Frame(paint, px(2.0)));
        }
    }

    /// What can be used: the key with what it does, and the name below it.
    fn line(&mut self) {
        let of = |id: &str| {
            let part = &self.menu.tree.parts()[self.menu.tree.find(&id.into())?];
            match &part.kind {
                Kind::Text { text, look } => Some((text.clone(), *look)),
                _ => None,
            }
        };
        let Some((does, look)) = of("use") else {
            return;
        };
        let first = match of("key") {
            Some((key, _)) => format!("{key} {does}"),
            None => does,
        };
        let name = of("name").map(|(name, _)| name);
        let letters = |letters: Letters, paint: Paint| Letters {
            set: Side::Middle,
            paint,
            ..letters
        };
        let theme = self.menu.theme;
        let top = 0.80 * self.page.high;
        let longest = [Some(first.as_str()), name.as_deref()]
            .into_iter()
            .flatten();
        let wide = longest.map(|text| modern::about_as_wide(theme, text, LARGE));
        let wide = wide.fold(0.0, f32::max);
        let [first_high, name_high] = [PLAIN, LARGE].map(|size| self.line_of(size));
        let high = first_high + name.as_ref().map_or(0.0, |_| name_high);
        self.ground(Page::at((self.page.wide - wide) / 2.0, top, wide, high));
        let side = self.page.side;
        let place = |top: f32, high| Page::at(side, top, self.page.wide - 2.0 * side, high);
        let paint = self.paint(look);
        let small = if look == Look::Warning {
            paint
        } else {
            modern::ours(theme.accent)
        };
        let upper = place(top, first_high);
        let lower = place(top + first_high, name_high);
        self.words(upper, &first, letters(modern::strong(theme, PLAIN), small));
        if let Some(name) = name {
            self.words(lower, &name, letters(modern::strong(theme, LARGE), paint));
        }
    }

    /// Below each other in the upper left corner.
    fn messages(&mut self, all: &str) {
        let theme = self.menu.theme;
        let line = self.line_of(PLAIN);
        let most = 0.45 * self.page.wide;
        for (number, message) in all.lines().enumerate() {
            let down = 1.15 * line * f32::from(u8::try_from(number).unwrap_or(0));
            let wide = modern::about_as_wide(theme, message, PLAIN).min(most);
            let at = |wide: f32| Page::at(self.page.side, 60.0 + down, wide, line);
            let (ground, words) = (at(wide), at(most));
            self.ground(ground);
            self.words(words, message, modern::letters(theme, PLAIN));
        }
    }
}

/// How much of the most something is, from 0 to 1.
#[expect(
    clippy::cast_precision_loss,
    reason = "it is the length of a line on the screen"
)]
fn share(now: i64, most: i64) -> f32 {
    (now as f32 / most.max(1) as f32).clamp(0.0, 1.0)
}
