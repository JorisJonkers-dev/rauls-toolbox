// SPDX-License-Identifier: GPL-3.0-only

//! Where the parts of a menu stand when no file of the game says it: in a made-up world, in a test, and for a menu that the
//! game does not have.
//!
//! The first screen, the pause, the settings and a question have a function of their own beside their screen, by the shares
//! of the screen that `specs/menus/start-pause-settings.md` names. Every place there is a `[hypothesis]` until request
//! `menu-layout-start-pause-settings` is answered, so the shares are here in one place. Any other menu is a box with a thin
//! frame. The plain look has no arrangement.
//!
//! That is how the look like the original stands. The [`modern`] one of this project has places of its own, and they are no claim
//! about any game.

pub mod modern;

use crate::arrange::{
    Around, Arrangement, Asked, Decor, Drawn, Faces, Font, Letters, Paint, Placed, Side, Tint,
};
use crate::keyboard;
use crate::looks::{GameLook, REST};
use crate::model::{MenuId, Owner};
use crate::parts::Kind;
use crate::places::Rect;
use crate::screens;

/// Says where the parts of one menu stand.
pub type StandIn = fn(&Asked<'_>) -> Arrangement;

/// The stand-ins of this engine: every menu whose parts stand like those of the game played, in its look.
#[derive(Debug)]
pub struct StandIns {
    own: Vec<(MenuId, StandIn)>,
}

impl Default for StandIns {
    fn default() -> Self {
        let mut all = Self { own: Vec::new() };
        screens::stand_ins(&mut all);
        all.add(keyboard::id(), of_the_keyboard);
        all
    }
}

impl StandIns {
    /// This menu of the engine is no box but stands like this.
    pub(crate) fn add(&mut self, menu: MenuId, stand_in: StandIn) {
        self.own.push((menu, stand_in));
    }
}

impl Faces for StandIns {
    fn arrange(&self, menu: &Asked<'_>) -> Option<Arrangement> {
        // The display has places in every look, because it is no box in the middle of the screen.
        if menu.theme.look == GameLook::Plain && *menu.menu != screens::display::id() {
            return None;
        }
        let mut own = self.own.iter();
        // A menu of a mod can have any name.
        let own = own.find(|(id, _)| id == menu.menu && *menu.owner == Owner::Engine);
        let mut all = own.map_or_else(|| a_box(menu), |(_, stand_in)| stand_in(menu));
        // Many a part is only there when somebody knows what it says.
        all.placed.retain(|id, _| menu.tree.find(id).is_some());
        Some(all)
    }
}

/// The screen in shares.
#[derive(Debug, Clone, Copy)]
pub struct Shares {
    /// How wide it is.
    pub wide: f32,
    /// How high it is.
    pub high: f32,
}

impl Shares {
    /// Where the column of entries begins, from the left: it stands in the right third.
    const COLUMN: f32 = 2.0 / 3.0;
    /// How wide a box with a question is.
    const BOX: f32 = 1.0 / 3.0;
    /// How far everything stays away from the sides, as a share of the width.
    const SIDE: f32 = 0.05;
    /// The same for the upper and the lower end, as a share of the height.
    const END: f32 = 0.065;

    pub const fn of(menu: &Asked<'_>) -> Self {
        Self::on(menu.screen)
    }

    /// A screen of this size.
    pub const fn on([wide, high]: [f32; 2]) -> Self {
        Self { wide, high }
    }

    pub const fn all(self) -> Rect {
        Rect {
            left: 0.0,
            top: 0.0,
            width: self.wide,
            height: self.high,
        }
    }

    /// An arrangement of nothing on this screen.
    pub fn arrangement(self) -> Arrangement {
        Arrangement {
            units: [self.wide, self.high],
            ..Arrangement::default()
        }
    }

    /// How far everything stays away from the sides.
    pub fn side(self) -> f32 {
        Self::SIDE * self.wide
    }

    /// How far everything stays away from the upper and from the lower end.
    pub fn end(self) -> f32 {
        Self::END * self.high
    }

    /// The right third, without what stays free at its edges. When the letters are large and the screen is narrow, it is
    /// wider than that.
    pub fn column(self) -> Rect {
        /// Below this no entry fits any more.
        const LEAST: f32 = 240.0;
        let most = self.wide - 2.0 * self.side();
        let share = (1.0 - Self::COLUMN) * self.wide - self.side();
        let width = share.max(LEAST).min(most);
        Rect {
            left: self.wide - self.side() - width,
            top: self.end(),
            width,
            height: self.high - 2.0 * self.end(),
        }
    }

    /// What is left of the column, up to a gap before it.
    pub fn beside_the_column(self) -> Rect {
        let column = self.column();
        let left = self.side();
        Rect {
            left,
            width: (column.left - 1.6 * left).max(0.0),
            ..column
        }
    }

    /// The middle of the screen, this wide.
    fn middle(self, width: f32) -> Rect {
        /// Below this a sentence has too many lines.
        const LEAST: f32 = 440.0;
        let most = self.wide - 2.0 * self.side();
        let width = width.max(LEAST).min(most);
        Rect {
            left: (self.wide - width) / 2.0,
            top: self.end(),
            width,
            height: self.high - 2.0 * self.end(),
        }
    }
}

/// How high the letters of an entry in the column are.
pub const ENTRY: f32 = 28.0;

/// The letters of the first screen and of the pause, which have a tint of their own: `[documented]`, claim C10 of
/// `specs/menus/start-pause-settings.md`.
pub const fn letters(size: f32, light: u8, set: Side) -> Letters {
    Letters {
        font: Font::Display,
        size,
        paint: Paint::new(Tint::FirstScreen, light),
        set,
        lines: 0,
    }
}

/// The letters of the entries in the column. That they stand at the right is a `[hypothesis]`.
pub const fn of_an_entry() -> Letters {
    letters(ENTRY, REST, Side::End)
}

/// How high a line of this many units is that can be used, with the room to the next one.
pub fn line(menu: &Asked<'_>, size: f32) -> f32 {
    menu.theme.row * size / menu.theme.plain + menu.theme.gap
}

/// Something dark over the whole screen. Half of the light is gone at 128, which the eye sees as a quarter less.
pub const fn dark(shares: Shares, solid: u8) -> Decor {
    Decor::below(shares.all(), Drawn::Fill(Paint::dark(solid)))
}

/// Something dark between a page and what is behind it, over the whole screen.
pub const fn veil(shares: Shares, paint: Paint) -> Decor {
    Decor::below(shares.all(), Drawn::Veil(paint))
}

/// It gets dark towards the right, where light letters stand.
pub fn dark_at_the_right(shares: Shares, solid: u8) -> Decor {
    let right = Rect {
        left: 0.4 * shares.wide,
        width: 0.6 * shares.wide,
        ..shares.all()
    };
    let fade = Drawn::Fade {
        from: Paint::dark(0),
        to: Paint::dark(solid),
        across: true,
    };
    Decor::below(right, fade)
}

/// Where the sentence about the entry with the focus stands: at the lower left end, beside the column.
pub fn about(menu: &Asked<'_>, lines: f32) -> Placed {
    let beside = Shares::of(menu).beside_the_column();
    let size = menu.theme.quiet;
    let height = (1.25 * lines * size).min(beside.height);
    let rect = Rect {
        top: beside.bottom() - height,
        height,
        ..beside
    };
    Placed::at(rect)
        .with(letters(size, 78, Side::Start))
        .snug(Side::End)
}

/// The first screen and the pause: the title at the upper left, a line at the top of the entries, and the entries in the
/// lower half of the right third. They grow upward when there are more, and scroll when the screen is full.
pub fn entries(menu: &Asked<'_>, title: Option<&str>, list: &str) -> Arrangement {
    let shares = Shares::of(menu);
    let mut all = shares.arrangement();
    let column = shares.column();
    if let Some(title) = title {
        let beside = shares.beside_the_column();
        let size = 0.105 * shares.high.min(0.62 * shares.wide);
        let rect = Rect {
            height: 2.6 * size,
            ..beside
        };
        let letters = Letters {
            font: Font::Heading,
            ..letters(size, 100, Side::Start)
        };
        all.placed
            .insert(title.into(), Placed::at(rect).with(letters));
    }
    let entries = Placed::at(column).with(of_an_entry()).snug(Side::End);
    all.placed.insert(list.into(), entries);
    all.about = Some(about(menu, 3.0));
    all
}

/// A box with a question or a message: in the middle, with a thin frame, only as high as what is in it, and its lines in the
/// middle. What was on the screen stays visible around it.
pub fn question(menu: &Asked<'_>) -> Arrangement {
    let shares = Shares::of(menu);
    let mut all = shares.arrangement();
    all.around = Around::Everything;
    if menu.theme.modern {
        let middle = shares.middle(menu.theme.narrow);
        let placed = Placed::in_a_box(middle).snug(Side::Middle);
        all.placed.insert(menu.tree.parts()[0].id.clone(), placed);
        all.decor.push(modern::veil(menu, 0.66));
        return all;
    }
    let letters = letters(menu.theme.plain, REST + 8, Side::Middle);
    let placed = Placed::in_a_box(shares.middle(Shares::BOX * shares.wide))
        .with(letters)
        .snug(Side::Middle);
    all.placed.insert(menu.tree.parts()[0].id.clone(), placed);
    all.decor.push(dark(shares, 150));
    all
}

/// The keyboard on the screen: at the lower end, with the menu in which the player writes around it.
fn of_the_keyboard(menu: &Asked<'_>) -> Arrangement {
    Arrangement {
        around: Around::Everything,
        ..boxed(menu, Side::End, 150)
    }
}

/// A box in the middle for a menu that has no places of its own, as wide as such a menu is in every look.
fn a_box(menu: &Asked<'_>) -> Arrangement {
    boxed(menu, Side::Middle, 190)
}

/// A box in the middle or at the upper or lower end, and this dark around it.
pub fn boxed(menu: &Asked<'_>, stands: Side, solid: u8) -> Arrangement {
    let shares = Shares::of(menu);
    let parts = menu.tree.parts();
    let is_wide = matches!(
        parts[0].kind,
        Kind::Column { wide: true } | Kind::List { wide: true }
    );
    let theme = menu.theme;
    let width = if is_wide { theme.wide } else { theme.narrow };
    let width = width.min(shares.wide - 2.0 * shares.side());
    let most = shares.high - 2.0 * shares.end();
    // A menu with pages is as high on each of them, so what is below the pages stays where it is.
    let has_pages = parts
        .iter()
        .any(|part| matches!(part.kind, Kind::Tabs { .. }));
    let height = if has_pages {
        theme.high.min(most)
    } else {
        most
    };
    let rect = Rect {
        left: (shares.wide - width) / 2.0,
        top: (shares.high - height) / 2.0,
        width,
        height,
    };
    let placed = Placed::in_a_box(rect);
    let placed = if has_pages {
        placed
    } else {
        placed.snug(stands)
    };
    let mut all = shares.arrangement();
    all.placed.insert(parts[0].id.clone(), placed);
    let paint = if menu.theme.modern {
        // As dark for the eye as in the look like the original.
        modern::dark(menu.theme, f32::from(solid) / 290.0)
    } else {
        Paint::dark(solid)
    };
    all.decor.push(veil(shares, paint));
    all.around = Around::Backdrop;
    all
}

#[cfg(test)]
mod tests;
