// SPDX-License-Identifier: GPL-3.0-only

//! What is on the screen while a place is loaded: a picture, the name of the place, a tip, something that turns, and a line that
//! says how far it is.
//!
//! All of it is ours, and none of it says anything about a game: the place and the tip come from whoever loads. A picture, a text
//! and the colour of the letters can come from elsewhere, such as from a loading screen in the files of the player. Nobody can leave
//! it, so a step back does nothing, and whoever opened it closes it when the world is there.

use crate::arrange::{Arrangement, Asked, Decor, Drawn, Picture, Placed, Side, Source};
use crate::host::{Did, UiAnswer};
use crate::looks::credit_of;
use crate::model::{MenuId, Owner, UiAction, UiModel};
use crate::moment::{Moon, When};
use crate::parts::{self, Kind, Look, column, text};
use crate::picture::{self, Is};
use crate::stand_in::StandIns;
use crate::stand_in::modern::{self, Page, quiet, strong};
use crate::texts::Texts;
use crate::theme::{Colour, Theme};
use spinner::Spinner;

#[path = "loading/hints.rs"]
pub mod hints;
#[path = "loading/spinner.rs"]
pub mod spinner;

/// How it looks where its parts stand in a card.
const PICTURE: &picture::Picture = &[("title", &[("look", Is::Word("title"))])];

/// What follows when the player wants another hint.
const ANOTHER: &str = "loading.next";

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
    /// One tip, such as one of the [`hints`]. It can be empty.
    pub tip: String,
    /// The player can have another tip.
    pub has_next: bool,
    /// The day and the clock there.
    pub when: Option<When>,
    /// The moon of that night.
    pub moon: Option<Moon>,
    /// A picture from elsewhere, in its own colours: a file of the player, or a role that somebody gave it. Nothing: that of the
    /// look, in its tones.
    pub picture: Option<Source>,
    /// The colour of the letters. Nothing: that of the look.
    pub letters: Option<Colour>,
    /// What turns. It can be nothing.
    pub spinner: Option<Spinner>,
    /// How much of it is there already, from 0 to 1.
    pub share: f32,
}

/// Whether the player wants another hint with this answer of the host.
#[must_use]
pub fn is_next(answer: &UiAnswer) -> bool {
    let is_here = answer.owner == Owner::Engine && answer.menu == id();
    is_here && matches!(&answer.did, Did::Used { action, .. } if action.target == ANOTHER)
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
    let picture = (loading.picture.is_some() || loading.letters.is_some()).then(|| {
        let picture = match &loading.picture {
            Some(Source::Game(file)) => parts::picture("picture", "").with("file", file.as_str()),
            Some(Source::Free(role)) => parts::picture("picture", role),
            None => parts::picture("picture", ""),
        };
        match loading.letters {
            Some(Colour([red, green, blue, _])) => {
                let number = u32::from_be_bytes([0, red, green, blue]);
                picture.with("letters", i64::from(number))
            }
            None => picture,
        }
    });
    let spinner = loading.spinner;
    let when = loading.when;
    let all = [text("title", Look::Plain, place)]
        .into_iter()
        .chain((!tip.is_empty()).then(|| text("tip", Look::Plain, tip)))
        .chain(when.map(|when| text("clock", Look::Plain, &when.clock())))
        .chain(when.map(|when| text("day", Look::Quiet, &when.date(texts))))
        .chain(loading.moon.map(|moon| moon.part("moon", texts)))
        .chain(picture)
        .chain(spinner.map(|spinner| parts::spinner("spinner", spinner)))
        .chain([bar])
        .chain(loading.has_next.then(|| {
            // It is the only part that can have the focus, so any press on the screen is meant for it.
            parts::button("next", texts.next_hint, UiAction::new(ANOTHER))
        }));
    // Nobody can leave it: a step back is an action that nobody follows.
    let all = column("all", all).does(UiAction::new("loading.stay"));
    UiModel::new(id(), all.with("wide", true)).drawn_by(PICTURE)
}

/// Where it stands in every look but the plain one: it is no menu of the original.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), stand_in);
}

/// How far the line is from the lower end.
const LINE: f32 = 60.0;
/// How large the letters are that say who made the picture.
const CREDIT: f32 = 18.0;
/// The least room between the words and what turns.
const GAP: f32 = 40.0;
/// How wide the day may be, in our letters and in those of a game.
const DAY: [f32; 2] = [230.0, 270.0];
/// How wide the key for the next hint is with its words.
const NEXT: f32 = 220.0;

fn part<'a>(menu: &'a Asked<'_>, id: &str) -> Option<&'a Kind> {
    let part = menu.tree.find(&id.into())?;
    Some(&menu.tree.parts()[part].kind)
}

fn stand_in(menu: &Asked<'_>) -> Arrangement {
    let page = Page::of(menu);
    let mut all = page.arrangement();
    let (picture, letters) = behind(menu);
    let theme = &Theme {
        letters: letters.unwrap_or(menu.theme.letters),
        ..*menu.theme
    };
    let wide = page.wide - 2.0 * page.side;
    let line = page.high - LINE - 6.0;
    let below = line - 36.0;
    // The clock is at the right, when both have room, and so is what turns.
    let is_wide = wide > 760.0;
    let has_clock = is_wide && part(menu, "clock").is_some();
    let [mut clock, mut day] = [0.0; 2];
    if has_clock {
        clock = DAY[usize::from(theme.worn)];
        day = moment(menu, theme, &page, below, &mut all);
    }
    // The middle of what turns is over that of the moon and the day, as far as the side of the screen leaves room.
    let turns = turning(menu, &page).map(|(spinner, size)| {
        let from_the_right = f32::midpoint(day, size[0]).max(size[0]);
        (spinner, size, from_the_right)
    });
    let beside = match turns {
        Some((_, _, from_the_right)) if is_wide => from_the_right + GAP,
        _ => 0.0,
    };
    let words = (wide - beside.max(clock)).min(900.0);
    let lines = Page::words(menu, "tip").map_or(0, |tip| lines(theme, &tip, words));
    let tip = 39.0 * f32::from(lines);
    let gap = if tip > 0.0 { 14.0 } else { 0.0 };
    // What turns has no room beside the words of a narrow screen, so it is above them.
    let above = match turns {
        Some((_, [_, high], _)) if !is_wide => high + 20.0,
        _ => 0.0,
    };
    let name = Page::words(menu, "title").unwrap_or_default();
    let room = below - tip - gap - above - 20.0;
    let most = [(wide - beside).min(1200.0), (0.42 * page.high).min(room)];
    let title = modern::title_in(theme, &name, 128.0 * page.low, most);
    // Some small letters go further down than any capital.
    let high = if theme.modern {
        title.high
    } else {
        1.25 * title.high
    };
    let top = below - tip - gap - high;
    let mut place = |id: &str, placed: Placed| all.placed.insert(id.into(), placed);
    let rect = Page::at(page.side, top, most[0], high);
    place("title", Placed::at(rect).with(title.letters));
    let rect = Page::at(page.side, below - tip, words, tip);
    let letters = crate::Letters {
        lines,
        ..modern::letters(theme, 28.0)
    };
    place("tip", Placed::at(rect).with(letters));
    let share = share_of(menu);
    if let Some((spinner, [wide, high], from_the_right)) = turns {
        let end = match (is_wide, has_clock) {
            (true, true) => below - 72.0 - 18.0,
            (true, false) => below,
            (false, _) => top - 20.0,
        };
        let from = page.wide - page.side - from_the_right;
        let rect = Page::at(from, end - high, wide, high);
        all.decor
            .push(Decor::among(rect, Drawn::Spinner(spinner, share)));
    }
    let rect = Page::at(page.side, line, wide, 6.0);
    // It is only a line, and whoever hears the screen hears how far it is.
    all.placed
        .insert("progress".into(), Placed::shown_by_decor(rect));
    let decor = [
        Decor::below(page.all(), Drawn::Fill(modern::ours(theme.ink))),
        Decor::below(page.all(), Drawn::Picture(picture.clone())),
        modern::shade(menu, &shade_from(top / page.high), false),
        Decor::among(rect, Drawn::Track(share)),
    ];
    all.decor.splice(0..0, decor);
    let credit = match &picture.from {
        Source::Free(role) => credit_of(role),
        Source::Game(_) => None,
    };
    foot(menu, theme, &page, credit, &mut all);
    all
}

/// Below the line: at the left the key for the next hint, and at the right who made the picture.
fn foot(menu: &Asked<'_>, theme: &Theme, page: &Page, credit: Option<&str>, all: &mut Arrangement) {
    let line = page.high - LINE;
    let mut from = page.side;
    if part(menu, "next").is_some() {
        let rect = Page::at(from, line + 7.0, NEXT, 34.0);
        from += NEXT + 20.0;
        all.placed
            .insert("next".into(), Placed::shown_by_decor(rect));
        let next = [(&[&menu.keys.confirm][..], menu.texts.next_hint)];
        all.decor.push(modern::hints_at(menu, rect, &next));
    }
    if let Some(credit) = credit {
        let wide = page.wide - page.side - from;
        // All of it has to be there, also beside the key on a narrow screen. Then it is a little smaller.
        let size = (CREDIT * wide / modern::about_as_wide(theme, credit, CREDIT)).min(CREDIT);
        let rect = Page::at(from, line + 10.0, wide, 1.4 * CREDIT);
        let letters = at_the_right(quiet(theme, size));
        all.decor
            .push(Decor::among(rect, Drawn::Words(credit.to_owned(), letters)));
    }
}

/// The picture behind it, and the colour of the letters when it brings one.
fn behind(menu: &Asked<'_>) -> (Picture, Option<Colour>) {
    let ours = Picture::toned(menu.theme.look.while_loading());
    match part(menu, "picture") {
        Some(Kind::Picture { from, letters }) => match from {
            Source::Free(role) if role.is_empty() => (ours, *letters),
            Source::Free(role) => (Picture::free(role), *letters),
            Source::Game(_) => {
                let from = from.clone();
                let own = Picture {
                    from,
                    ..Picture::free("")
                };
                (own, *letters)
            }
        },
        _ => (ours, None),
    }
}

/// How many lines a text needs in this room, six at most. A text of ours has two, and the longest in the files of the two games has
/// 248 letters `[observed]`, by a count of all their loading screens.
pub(crate) fn lines(theme: &Theme, text: &str, wide: f32) -> u16 {
    let mut lines = 1;
    let mut line = String::new();
    for word in text.split_whitespace() {
        let longer = format!("{line} {word}").trim_start().to_owned();
        if line.is_empty() || modern::about_as_wide(theme, &longer, 28.0) <= wide {
            line = longer;
        } else {
            word.clone_into(&mut line);
            lines += 1;
        }
    }
    lines.min(6)
}

/// How much is loaded, from 0 to 1.
#[expect(clippy::cast_precision_loss, reason = "both are small")]
fn share_of(menu: &Asked<'_>) -> f32 {
    match part(menu, "progress") {
        Some(&Kind::Bar { value, .. }) => value as f32 / ALL as f32,
        _ => 0.0,
    }
}

/// What turns, and how wide and high it is.
fn turning(menu: &Asked<'_>, page: &Page) -> Option<(Spinner, [f32; 2])> {
    let Kind::Spinner { spinner } = part(menu, "spinner")? else {
        return None;
    };
    // What is seen of it is about a tenth of the picture, and never so small that nobody knows what it is.
    let high = (0.135 * page.high).max(90.0);
    Some((*spinner, [spinner.shape() * high, high]))
}

/// How dark it is behind the words, from top to bottom. Each line of a long name is on something dark.
fn shade_from(top: f32) -> [[f32; 2]; 4] {
    [
        [0.0, 0.0],
        [(top - 0.26).max(0.0), 0.0],
        [top, 0.62],
        [1.0, 0.95],
    ]
}

fn at_the_right(letters: crate::Letters) -> crate::Letters {
    crate::Letters {
        set: Side::End,
        ..letters
    }
}

/// The clock, the day and the moon at the right, down to there. Says how wide the day and the moon are together.
fn moment(menu: &Asked<'_>, theme: &Theme, page: &Page, below: f32, all: &mut Arrangement) -> f32 {
    let most = DAY[usize::from(theme.worn)];
    let from = page.wide - page.side - most;
    let mut place = |id: &str, placed: Placed| all.placed.insert(id.into(), placed);
    let rect = Page::at(from, below - 72.0, most, 36.0);
    let letters = at_the_right(strong(theme, 26.0));
    place("clock", Placed::at(rect).with(letters));
    let rect = Page::at(from, below - 36.0, most, 31.0);
    let letters = at_the_right(quiet(theme, 22.0));
    place("day", Placed::at(rect).with(letters));
    // A day is a little shorter than its letters say, but not where each letter is as wide as every other one.
    let day = Page::words(menu, "day").unwrap_or_default();
    let shorter = if theme.worn { 1.0 } else { 0.85 };
    let day = (shorter * modern::about_as_wide(theme, &day, 22.0)).min(most);
    let Some(Kind::Moon { moon, .. }) = part(menu, "moon") else {
        return day;
    };
    let wide = day + 76.0;
    let from = page.wide - page.side - wide;
    let rect = Page::at(from, below - 64.0, 54.0, 54.0);
    all.decor.push(Decor::among(rect, Drawn::Moon(*moon)));
    wide
}

#[cfg(test)]
#[path = "loading/tests.rs"]
mod tests;
