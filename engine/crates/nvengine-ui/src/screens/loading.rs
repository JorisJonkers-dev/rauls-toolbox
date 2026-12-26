// SPDX-License-Identifier: GPL-3.0-only

//! What is on the screen while a place is loaded: a picture, the name of the place, a tip, and a line that says how far it is.
//!
//! All of it is ours, and none of it says anything about a game: the place and the tip come from whoever loads. Nobody can
//! leave it, so a step back does nothing, and whoever opened it closes it when the world is there.

use crate::arrange::{Arrangement, Asked, Decor, Drawn, Picture, Placed, Side};
use crate::looks::credit_of;
use crate::model::{MenuId, UiAction, UiModel};
use crate::moment::{Moon, When};
use crate::parts::{self, Kind, Look, column, text};
use crate::picture::{self, Is};
use crate::stand_in::StandIns;
use crate::stand_in::modern::{self, Page, quiet, strong};
use crate::texts::Texts;

/// How it looks where its parts stand in a card.
const PICTURE: &picture::Picture = &[("title", &[("look", Is::Word("title"))])];

/// What the line counts to.
const ALL: i64 = 1_000;

/// The name of the loading screen.
#[must_use]
pub fn id() -> MenuId {
    "loading".into()
}

/// What somebody knows about what is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Loading {
    /// The name of the place. It can be empty.
    pub place: String,
    /// One tip. It can be empty.
    pub tip: String,
    /// The day and the clock there.
    pub when: Option<When>,
    /// The moon of that night.
    pub moon: Option<Moon>,
    /// The role of a picture. Nothing: that of the look.
    pub picture: Option<String>,
    /// How much of it is there already, from 0 to 1.
    pub share: f32,
}

/// The loading screen.
#[must_use]
pub fn menu(texts: &Texts, loading: &Loading) -> UiModel {
    let place = match loading.place.trim() {
        "" => texts.loading,
        place => place,
    };
    let tip = loading.tip.trim();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "it is from 0 to a thousand"
    )]
    let share = (loading.share.clamp(0.0, 1.0) * ALL as f32) as i64;
    // Whoever sees the bar needs no number. The plain look and a screen reader have this one.
    let bar = parts::bar("progress", texts.loading, share, ALL);
    let bar = bar.noted(&format!("{} %", share * 100 / ALL));
    let picture = loading.picture.as_deref();
    let when = loading.when;
    let all = [text("title", Look::Plain, place)]
        .into_iter()
        .chain((!tip.is_empty()).then(|| text("tip", Look::Plain, tip)))
        .chain(when.map(|when| text("clock", Look::Plain, &when.clock())))
        .chain(when.map(|when| text("day", Look::Quiet, &when.date(texts))))
        .chain(loading.moon.map(|moon| moon.part("moon", texts)))
        .chain(picture.map(|role| parts::picture("picture", role)))
        .chain([bar]);
    // Nobody can leave it: a step back is an action that nobody follows.
    let all = column("all", all).does(UiAction::new("loading.stay"));
    UiModel::new(id(), all.with("wide", true)).drawn_by(PICTURE)
}

/// Where it stands in every look but the plain one: it is no menu of the original.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), stand_in);
}

fn stand_in(menu: &Asked<'_>) -> Arrangement {
    /// How far the line is from the lower end.
    const LINE: f32 = 60.0;
    /// How large the letters are that say who made the picture.
    const CREDIT: f32 = 18.0;
    let page = Page::of(menu);
    let theme = menu.theme;
    let mut all = page.arrangement();
    let part = |id: &str| {
        let part = menu.tree.find(&id.into())?;
        Some(&menu.tree.parts()[part].kind)
    };
    let role = match part("picture") {
        Some(Kind::Picture { role }) => role,
        _ => theme.look.while_loading(),
    };
    let wide = page.wide - 2.0 * page.side;
    let line = page.high - LINE - 6.0;
    let has_clock = part("clock").is_some();
    // The clock is at the right, when both have room.
    let clock = if has_clock && wide > 760.0 {
        230.0
    } else {
        0.0
    };
    let words = (wide - clock).min(900.0);
    let tip = match Page::words(menu, "tip") {
        None => 0.0,
        Some(tip) if modern::about_as_wide(&tip, 28.0) < words => 39.0,
        Some(_) => 78.0,
    };
    let below = line - 36.0;
    let name = Page::words(menu, "title").unwrap_or_default();
    let most = [wide.min(1200.0), 0.42 * page.high];
    let title = modern::title_in(theme, &name, 128.0 * page.low, most);
    // Some small letters go further down than any capital.
    let high = if theme.modern {
        title.high
    } else {
        1.25 * title.high
    };
    let gap = if tip > 0.0 { 14.0 } else { 0.0 };
    let top = below - tip - gap - high;
    let mut place = |id: &str, placed: Placed| all.placed.insert(id.into(), placed);
    let rect = Page::at(page.side, top, most[0], high);
    place("title", Placed::at(rect).with(title.letters));
    let rect = Page::at(page.side, below - tip, words, tip);
    let letters = crate::Letters {
        lines: 2,
        ..modern::letters(theme, 28.0)
    };
    place("tip", Placed::at(rect).with(letters));
    if clock > 0.0 {
        let from = page.wide - page.side - clock;
        let at_the_right = |letters| crate::Letters {
            set: Side::End,
            ..letters
        };
        let rect = Page::at(from, below - 72.0, clock, 36.0);
        let letters = at_the_right(strong(theme, 26.0));
        place("clock", Placed::at(rect).with(letters));
        let rect = Page::at(from, below - 36.0, clock, 31.0);
        let letters = at_the_right(quiet(theme, 22.0));
        place("day", Placed::at(rect).with(letters));
        if let Some(Kind::Moon { moon, .. }) = part("moon") {
            // A day is a little shorter than its letters say.
            let day = Page::words(menu, "day").unwrap_or_default();
            let day = 0.85 * modern::about_as_wide(&day, 22.0);
            let from = page.wide - page.side - day.min(clock);
            let rect = Page::at(from - 76.0, below - 64.0, 54.0, 54.0);
            all.decor.push(Decor::among(rect, Drawn::Moon(*moon)));
        }
    }
    #[expect(clippy::cast_precision_loss, reason = "both are small")]
    let share = match part("progress") {
        Some(&Kind::Bar { value, .. }) => value as f32 / ALL as f32,
        _ => 0.0,
    };
    let rect = Page::at(page.side, line, wide, 6.0);
    // It is only a line, and whoever hears the screen hears how far it is.
    all.placed
        .insert("progress".into(), Placed::shown_by_decor(rect));
    // Each line of a long name is on something dark.
    let from = top / page.high;
    let dark = [
        [0.0, 0.0],
        [(from - 0.26).max(0.0), 0.0],
        [from, 0.62],
        [1.0, 0.95],
    ];
    let decor = [
        Decor::below(page.all(), Drawn::Fill(modern::ours(theme.ink))),
        Decor::below(page.all(), Drawn::Picture(Picture::toned(role))),
        modern::shade(menu, &dark, false),
        Decor::among(rect, Drawn::Track(share)),
    ];
    all.decor.splice(0..0, decor);
    if let Some(credit) = credit_of(role) {
        let rect = Page::at(page.side, line + 16.0, wide, 1.4 * CREDIT);
        let letters = crate::Letters {
            set: Side::End,
            ..quiet(theme, CREDIT)
        };
        all.decor
            .push(Decor::among(rect, Drawn::Words(credit.to_owned(), letters)));
    }
    all
}

#[cfg(test)]
#[path = "loading/tests.rs"]
mod tests;
