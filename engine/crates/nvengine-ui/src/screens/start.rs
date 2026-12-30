// SPDX-License-Identifier: GPL-3.0-only

//! The first screen, and what it asks before it goes on or ends.
//!
//! Both games have the same six entries in the same order: `[documented]`, claims C1 and C2 of
//! `specs/menus/start-pause-settings.md`. That a seventh ends the program, that this and going on ask first, and that going
//! on is there and does nothing without a saved game, is a `[hypothesis]`: C3 to C5 there. Where they stand and what is
//! behind them is one too: C7 and C8.
//!
//! The name at the upper left is ours: that of the made-up world, or of the engine. So is the entry for playing together, and
//! the panel with the last save: it says only what somebody knows about that.
//!
//! The content that was bought in addition is an entry only when the engine has a list of it.

use std::time::Duration;

use super::pause::May;
use crate::arrange::{
    Arrangement, Asked, Decor, Drawn, Dress, Letters, Paint, Picture, Placed, Side, Source, Tint,
};
use crate::host::{Did, UiAnswer};
use crate::looks::drawn as px;
use crate::model::{Branch, MenuId, Owner, UiAction, UiModel};
use crate::moment::{Moon, When};
use crate::parts::{self, Kind, Look, button, column, list, row, text};
use crate::picture::{self, Is};
use crate::places::Rect;
use crate::question;
use crate::stand_in::modern::{self, Page, quiet, strong};
use crate::stand_in::{self, Shares, StandIns};
use crate::texts::{Texts, filled, how_long};

/// How it looks where its parts stand in a card.
const PICTURE: &picture::Picture = &[("title", &[("look", Is::Word("title"))])];

/// How long a picture stays before the next one comes, and how long that takes at the end of it.
const EACH: [Duration; 2] = [Duration::from_secs(12), Duration::from_secs(2)];

/// The name of the first screen.
#[must_use]
pub fn id() -> MenuId {
    "start".into()
}

/// The name of its question.
#[must_use]
pub fn id_of_question() -> MenuId {
    "start question".into()
}

/// What the player can do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Can {
    /// Whether he can go on with the newest saved game.
    pub go_on: May,
    /// Whether he can begin a new game.
    pub new_game: May,
    /// Whether he can load a save.
    pub load: May,
    /// Whether he can play together with others.
    pub together: May,
    /// Whether there is a page with those who made this.
    pub credits: May,
    /// Whether there is a list of the content that was bought in addition. As long as there is none there is no entry for it.
    pub added_content: May,
}

/// What the first screen shows.
#[derive(Debug, Clone, Copy, Default)]
pub struct Start<'a> {
    /// The name of the world. Without one it is that of the engine.
    pub name: &'a str,
    /// A line below it. It can be empty.
    pub line: &'a str,
    /// What the player can do.
    pub can: Can,
    /// How many saves there are, when somebody counted them.
    pub saves: Option<u32>,
    /// The last save.
    pub last_save: Option<&'a LastSave>,
    /// How many mods are on, when somebody counted them.
    pub mods: Option<u32>,
}

/// What somebody knows about the last save. What he does not know is left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LastSave {
    /// Whose it is. It is empty when nobody knows.
    pub name: String,
    /// The role of a picture of the place.
    pub picture: Option<String>,
    /// Where the player is in it. It can be empty.
    pub place: String,
    /// The day and the clock of the game in it.
    pub when: Option<When>,
    /// The moon of that night.
    pub moon: Option<Moon>,
    /// The level of the player.
    pub level: Option<u32>,
    /// How long he played.
    pub played: Option<Duration>,
    /// When it was saved, by the clock of the player.
    pub saved: Option<SavedAt>,
}

/// When something was saved, by the clock of the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedAt {
    /// How many days ago. It is 0 for today.
    pub days_ago: u32,
    /// The hour and the minute.
    pub clock: [u8; 2],
}

impl SavedAt {
    fn say(self, texts: &Texts) -> String {
        let all = [texts.saved_today, texts.saved_yesterday, texts.saved_before];
        self.in_words(all)
    }

    /// The same without the word for saving, as beside a list.
    pub(crate) fn day(self, texts: &Texts) -> String {
        self.in_words([texts.today, texts.yesterday, texts.days_ago])
    }

    fn in_words(self, [today, yesterday, before]: [&str; 3]) -> String {
        let [hour, minute] = self.clock;
        let clock = format!("{hour:02}:{minute:02}");
        let text = match self.days_ago {
            0 => today,
            1 => yesterday,
            _ => before,
        };
        let days = self.days_ago.to_string();
        filled(text, &[("clock", &clock), ("days", &days)])
    }
}

/// What the player at this machine wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wish {
    /// The [`question`] about this comes up.
    Ask(About),
    /// The question goes, and nothing happens.
    Stay,
    /// He plays on in the newest saved game.
    GoOn,
    /// A new game begins.
    NewGame,
    /// The list of saves.
    Load,
    /// Playing together with others.
    Together,
    /// The settings.
    Settings,
    /// Those who made this.
    Credits,
    /// The content that was bought in addition.
    AddedContent,
    /// The program ends.
    End,
}

/// What a question is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum About {
    /// Going on with the newest saved game.
    GoOn,
    /// The end of the program.
    End,
}

impl Wish {
    const ALL: [(Self, &'static str); 11] = [
        (Self::Ask(About::GoOn), "start.ask-go-on"),
        (Self::Ask(About::End), "start.ask-end"),
        (Self::Stay, "start.stay"),
        (Self::GoOn, "start.go-on"),
        (Self::NewGame, "start.new-game"),
        (Self::Load, "start.load"),
        (Self::Together, "start.together"),
        (Self::Settings, "start.settings"),
        (Self::Credits, "start.credits"),
        (Self::AddedContent, "start.added-content"),
        (Self::End, "start.end"),
    ];

    /// What the player wanted with this answer of the host, or nothing when it is about another menu.
    #[must_use]
    pub fn of(answer: &UiAnswer) -> Option<Self> {
        let Did::Used { action, .. } = &answer.did else {
            return None;
        };
        let is_here = answer.menu == id() || answer.menu == id_of_question();
        if answer.owner != Owner::Engine || !is_here {
            return None;
        }
        let mut all = Self::ALL.into_iter();
        let wish = all.find(|(_, name)| *name == action.target)?;
        Some(wish.0)
    }

    fn action(self) -> UiAction {
        let mut all = Self::ALL.iter();
        let name = all.find(|(wish, _)| *wish == self);
        UiAction::new(name.map_or("", |(_, name)| name))
    }
}

/// The first screen. A step back asks whether the program shall end.
#[must_use]
pub fn menu(texts: &Texts, start: &Start<'_>) -> UiModel {
    let can = start.can;
    let entry = |id: &str, on_it: &str, wish: Wish| button(id, on_it, wish.action());
    let may = |may: May, id: &str, on_it: &str, wish: Wish| {
        let why = match wish {
            Wish::Ask(About::GoOn) | Wish::Load => texts.nothing_saved,
            _ => texts.not_now,
        };
        may.entry(entry(id, on_it, wish), texts, why)
    };
    let load = may(can.load, "load", texts.load_game, Wish::Load);
    let load = match start.saves {
        Some(saves) if can.load == May::Yes => load.noted(&saves.to_string()),
        _ => load,
    };
    let added = texts.added_content;
    let added = may(
        can.added_content,
        "added-content",
        added,
        Wish::AddedContent,
    );
    let first = [
        may(can.go_on, "go-on", texts.go_on, Wish::Ask(About::GoOn)),
        may(can.new_game, "new-game", texts.new_game, Wish::NewGame),
        load,
        may(
            can.together,
            "multiplayer",
            texts.multiplayer,
            Wish::Together,
        ),
        entry("settings", texts.settings, Wish::Settings),
        may(can.credits, "credits", texts.credits, Wish::Credits),
    ];
    let entries = first
        .into_iter()
        .chain((can.added_content != May::NotBuilt).then_some(added))
        .chain([entry("end", texts.end, Wish::Ask(About::End))]);
    let name = if start.name.trim().is_empty() {
        texts.engine
    } else {
        start.name
    };
    let line = start.line.trim();
    let line = (!line.is_empty()).then(|| text("line", Look::Quiet, line).beside());
    let mods = start.mods.map(|mods| {
        let number = mods.to_string();
        let mods = if mods == 1 {
            texts.one_mod_is_on.to_owned()
        } else {
            filled(texts.mods_are_on, &[("number", &number)])
        };
        text("mods", Look::Quiet, &mods)
    });
    let all = [text("title", Look::Plain, name)]
        .into_iter()
        .chain(line)
        .chain([list("entries", entries)])
        .chain(start.last_save.map(|save| last_save(texts, save)))
        .chain(mods.map(Branch::beside));
    let all = column("all", all).does(Wish::Ask(About::End).action());
    UiModel::new(id(), all).drawn_by(PICTURE)
}

/// What there is to know about the last save.
fn last_save(texts: &Texts, save: &LastSave) -> Branch {
    let picture = save.picture.as_deref();
    let when = save.when.map(|when| when.date_and_clock(texts));
    let level = save
        .level
        .map(|level| filled(texts.level, &[("number", &level.to_string())]));
    let played = save
        .played
        .map(|played| filled(texts.played, &[("time", &how_long(texts, played))]));
    let saved = save.saved.map(|saved| saved.say(texts));
    let facts = [
        ("save-level", level),
        ("save-played", played),
        ("save-saved", saved),
    ];
    let facts: Vec<_> = facts
        .into_iter()
        .filter_map(|(id, fact)| Some(text(id, Look::Quiet, &fact?)))
        .collect();
    // Whose it is stands above the place, and alone there is only one of them.
    let heads = [("save-name", &save.name), ("save-place", &save.place)];
    let heads = heads.into_iter().filter(|(_, words)| !words.is_empty());
    let all = picture
        .map(|role| parts::picture("save-picture", role))
        .into_iter()
        .chain(heads.map(|(id, words)| text(id, Look::Plain, words)))
        .chain(when.map(|when| text("save-when", Look::Quiet, &when)))
        .chain(save.moon.map(|moon| moon.part("save-moon", texts)))
        .chain((!facts.is_empty()).then(|| row("save-facts", facts)));
    column("save", all).beside()
}

/// The question before it goes on, or before the program ends. `open_for` is how long it is there: its answers count only
/// after a [`MOMENT`](super::MOMENT), so whoever presses twice does not answer it. A step back counts at once.
#[must_use]
pub fn question(texts: &Texts, about: About, open_for: Duration) -> UiModel {
    let stay = Wish::Stay.action();
    let (title, answers) = match about {
        About::GoOn => (
            texts.go_on_question,
            [
                ("go-on", texts.go_on, Wish::GoOn.action()),
                ("stay", texts.cancel_go_on, stay.clone()),
            ],
        ),
        About::End => (
            texts.end_question,
            [
                ("stay", texts.stay, stay.clone()),
                ("end", texts.end, Wish::End.action()),
            ],
        ),
    };
    question::menu(id_of_question(), title, [], answers, stay, open_for)
}

/// Where both stand in the look of a game.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), stand_in);
    all.add(id_of_question(), stand_in::question);
}

/// The name at the upper left, the entries at the right, and a picture that fills the screen. In New Vegas one stays, and in
/// Fallout 3 it gives way to the next one.
///
/// That is the look like the original. The modern one is [`modern`].
fn stand_in(menu: &Asked<'_>) -> Arrangement {
    if menu.theme.modern {
        return modern(menu);
    }
    let mut all = stand_in::entries(menu, Some("title"), "entries");
    let shares = Shares::of(menu);
    let picture = |role: &&str| Picture {
        tint: Some(Paint::new(Tint::FirstScreen, 88)),
        ..Picture::free(role)
    };
    let pictures = match menu.theme.look.first_screen() {
        [one] => Drawn::Picture(picture(one)),
        all => Drawn::Turns(all.iter().map(picture).collect(), EACH[0], EACH[1]),
    };
    all.decor.extend(without_a_picture(shares));
    all.decor.push(Decor::below(shares.all(), pictures));
    // The letters are light, so the picture is darker below them: from the middle to the right, and at the upper end.
    let upper = Rect {
        height: 0.4 * shares.high,
        ..shares.all()
    };
    let upper = Decor::below(
        upper,
        Drawn::Fade {
            from: Paint::dark(150),
            to: Paint::dark(0),
            across: false,
        },
    );
    all.decor
        .extend([stand_in::dark_at_the_right(shares, 205), upper]);
    all
}

/// How the modern one stands: the name in large letters and the entries on the left, over a photograph that is dark there, and
/// at the lower right a panel with the last save.
fn modern(menu: &Asked<'_>) -> Arrangement {
    let page = Page::of(menu);
    let theme = menu.theme;
    let mut all = page.arrangement();
    let entries = menu.tree.find(&"entries".into());
    let entries = entries.map_or(0, |list| menu.tree.parts()[list].children.len());
    let highest = page.end_of_entries() - modern::height_of(entries) - 40.0;
    let line = Page::words(menu, "line");
    let below = if line.is_some() { 56.0 } else { 0.0 };
    let room = (highest - page.top() - below).max(0.12 * page.high);
    let wide = 760.0_f32.min(page.wide - 2.0 * page.side);
    let name = Page::words(menu, "title").unwrap_or_default();
    let title = modern::title_in(theme, &name, 156.0 * page.low, [wide, room]);
    let high = title.high;
    let mut place = |id: &str, placed: Placed| all.placed.insert(id.into(), placed);
    place(
        "title",
        Placed::at(Page::at(page.side, page.top(), wide, high)).with(title.letters),
    );
    let mut top = page.top() + high;
    // How far to the right there is something that is less bright than the name.
    let mut of_entries = page.entries() - modern::INSIDE;
    if let Some(line) = line {
        let wide = wide.min(620.0);
        let rect = Page::at(page.side, top + 18.0, wide, 39.0);
        place("line", Placed::at(rect).with(quiet(theme, 28.0)));
        top += 56.0;
        of_entries = of_entries.max(modern::about_as_wide(theme, &line, 28.0).min(wide));
    }
    let top = (top + 40.0).max(highest + 40.0);
    place("entries", modern::entries(menu, top, Side::End));
    place("mods", modern::at_the_foot(menu));
    // It is dark as far to the right as the entries and the name go. A name in one line can be wide.
    let of_entries = (page.side + of_entries) / page.wide;
    let of_name = (page.side + title.wide) / page.wide;
    let end = of_name.max(of_entries + 0.06);
    let light = (end + 0.24).min(0.97);
    let picture = |role: &&str| Picture::toned(role);
    let pictures = match theme.look.first_screen() {
        [one] => Drawn::Picture(picture(one)),
        all => Drawn::Turns(all.iter().map(picture).collect(), EACH[0], EACH[1]),
    };
    let from_the_left = [
        [0.0, 1.0],
        [of_entries, 0.84],
        [end, 0.62],
        [light, 0.12],
        [1.0, 0.30],
    ];
    all.decor.extend([
        Decor::below(page.all(), Drawn::Fill(modern::ours(theme.ink))),
        Decor::below(page.all(), pictures),
        modern::shade(menu, &from_the_left, true),
        modern::shade_of_the_foot(menu, [0.66, 0.94]),
        modern::hints(
            menu,
            &[
                (&[&menu.keys.confirm], menu.texts.key_choose),
                (&[&menu.keys.up, &menu.keys.down], menu.texts.key_move),
            ],
        ),
    ]);
    all.about = Some(modern::about(menu));
    panel_of_the_save(menu, page, &mut all);
    all
}

/// The panel with the last save, where there is room for it beside the entries.
fn panel_of_the_save(menu: &Asked<'_>, page: Page, all: &mut Arrangement) {
    const WIDE: f32 = 560.0;
    /// How far what is in it is from its sides.
    const INSIDE: f32 = 26.0;
    let theme = menu.theme;
    let kind = |id: &str| {
        let part = menu.tree.find(&id.into())?;
        Some(&menu.tree.parts()[part].kind)
    };
    let has = |id: &str| kind(id).is_some();
    if !has("save") || page.beside() < WIDE {
        return;
    }
    // The first line has large letters. Below it is the place, when that has a line of its own.
    let has_both = has("save-name") && has("save-place");
    let lower = if has_both { 34.0 } else { 0.0 };
    let picture = match kind("save-picture") {
        Some(Kind::Picture {
            from: Source::Free(role),
            ..
        }) if page.high > 800.0 => Some(role),
        _ => None,
    };
    let of_picture = if picture.is_some() { 236.0 } else { 0.0 };
    let facts = has("save-facts");
    let below = if facts { 183.0 } else { 116.0 };
    let below = if has("save-when") {
        below
    } else {
        below - 32.0
    };
    let below = below + lower;
    let high = of_picture + below;
    let left = page.wide - page.side - WIDE;
    let top = page.foot() - 46.0 - high;
    let decor = |rect, what| Decor::among(rect, what);
    all.decor.push(decor(
        Page::at(left, top, WIDE, high),
        Drawn::Panel(px(8.0)),
    ));
    if let Some(role) = picture {
        let picture = Picture {
            round: [px(7.0), 0.0],
            ..Picture::free(role)
        };
        let rect = Page::at(left + 1.0, top + 1.0, WIDE - 2.0, of_picture - 1.0);
        all.decor.push(decor(rect, Drawn::Picture(picture)));
    }
    let top = top + of_picture;
    let wide = WIDE - 2.0 * INSIDE;
    let mut words = wide;
    if let Some(Kind::Moon { moon, .. }) = kind("save-moon") {
        const MOON: f32 = 44.0;
        let down = 33.0 + 0.5 * lower;
        let rect = Page::at(left + WIDE - INSIDE - MOON, top + down, MOON, MOON);
        all.decor.push(decor(rect, Drawn::Moon(*moon)));
        words -= MOON + 20.0;
    }
    let mut place = |id: &str, from: f32, wide: f32, high: f32, letters: Letters| {
        let rect = Page::at(left + INSIDE, top + from, wide, high);
        all.placed.insert(id.into(), Placed::at(rect).with(letters));
    };
    place("save-name", 22.0, words, 42.0, strong(theme, 30.0));
    let (from, high, letters) = if has_both {
        (64.0, 31.0, quiet(theme, 22.0))
    } else {
        (22.0, 42.0, strong(theme, 30.0))
    };
    place("save-place", from, words, high, letters);
    place("save-when", 64.0 + lower, words, 31.0, quiet(theme, 22.0));
    if facts {
        let from = below - 54.0;
        place("save-facts", from, wide, 31.0, quiet(theme, 22.0));
        let rule = Page::at(left + INSIDE, top + from - 17.0, wide, 1.0);
        all.decor
            .push(decor(rule, Drawn::Fill(modern::ours(theme.line))));
        let dress = Dress {
            letters: None,
            gap: Some(px(25.0)),
        };
        all.dress.insert("save-facts".into(), dress);
        for (id, letters) in [
            ("save-level", strong(theme, 22.0)),
            ("save-played", quiet(theme, 22.0)),
            ("save-saved", quiet(theme, 22.0)),
        ] {
            let dress = Dress {
                letters: Some(letters),
                gap: None,
            };
            all.dress.insert(id.into(), dress);
        }
    }
}

/// What is there where no picture is: the light over a dark plain, from fills alone.
fn without_a_picture(shares: Shares) -> [Decor; 3] {
    /// Where the plain begins, from the top.
    const HORIZON: f32 = 0.68;
    let band = |top: f32, height: f32, lights: [u8; 2]| {
        let rect = Rect {
            top: top * shares.high,
            height: height * shares.high,
            ..shares.all()
        };
        let [from, to] = lights.map(|light| Paint::new(Tint::FirstScreen, light));
        let across = false;
        Decor::below(rect, Drawn::Fade { from, to, across })
    };
    [
        band(0.0, HORIZON - 0.2, [3, 14]),
        band(HORIZON - 0.2, 0.2, [14, 46]),
        band(HORIZON, 1.0 - HORIZON, [9, 2]),
    ]
}

#[cfg(test)]
#[path = "start/tests.rs"]
mod tests;
