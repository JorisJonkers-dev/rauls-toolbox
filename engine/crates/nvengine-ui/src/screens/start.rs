// SPDX-License-Identifier: GPL-3.0-only

//! The first screen, and what it asks before it goes on or ends.
//!
//! Both games have the same six entries in the same order: `[documented]`, claims C1 and C2 of
//! `specs/menus/start-pause-settings.md`. That a seventh ends the program, that this and going on ask first, and that going
//! on is there and does nothing without a saved game, is a `[hypothesis]`: C3 to C5 there. Where they stand and what is
//! behind them is one too: C7 and C8.
//!
//! The name at the upper left is ours: that of the made-up world, or of the engine.

use std::time::Duration;

use super::pause::May;
use crate::arrange::{Arrangement, Asked, Cut, Decor, Drawn, Paint, Picture, Source, Tint};
use crate::host::{Did, UiAnswer};
use crate::model::{MenuId, Owner, UiAction, UiModel};
use crate::parts::{Look, button, column, list, text};
use crate::picture::{self, Is};
use crate::places::Rect;
use crate::question;
use crate::stand_in::{self, Shares, StandIns};
use crate::texts::Texts;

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
    /// Whether there is a page with those who made this.
    pub credits: May,
    /// Whether there is a list of the content that was bought in addition.
    pub added_content: May,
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
    const ALL: [(Self, &'static str); 10] = [
        (Self::Ask(About::GoOn), "start.ask-go-on"),
        (Self::Ask(About::End), "start.ask-end"),
        (Self::Stay, "start.stay"),
        (Self::GoOn, "start.go-on"),
        (Self::NewGame, "start.new-game"),
        (Self::Load, "start.load"),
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

/// The first screen of the world with this name. Without a name it is that of the engine. A step back asks whether the
/// program shall end.
#[must_use]
pub fn menu(texts: &Texts, name: &str, can: Can) -> UiModel {
    let entry = |id: &str, on_it: &str, wish: Wish| button(id, on_it, wish.action());
    let may = |may: May, id: &str, on_it: &str, wish: Wish| {
        let why = match wish {
            Wish::Ask(About::GoOn) | Wish::Load => texts.nothing_saved,
            _ => texts.not_now,
        };
        may.entry(entry(id, on_it, wish), texts, why)
    };
    let added = texts.added_content;
    let entries = [
        may(can.go_on, "go-on", texts.go_on, Wish::Ask(About::GoOn)),
        may(can.new_game, "new-game", texts.new_game, Wish::NewGame),
        may(can.load, "load", texts.load, Wish::Load),
        entry("settings", texts.settings, Wish::Settings),
        may(can.credits, "credits", texts.credits, Wish::Credits),
        may(
            can.added_content,
            "added-content",
            added,
            Wish::AddedContent,
        ),
        entry("end", texts.end, Wish::Ask(About::End)),
    ];
    let name = if name.trim().is_empty() {
        texts.engine
    } else {
        name
    };
    let all = [text("title", Look::Plain, name), list("entries", entries)];
    let all = column("all", all).does(Wish::Ask(About::End).action());
    UiModel::new(id(), all).drawn_by(PICTURE)
}

/// The question before it goes on, or before the program ends. `open_for` is how long it is there: its answers count only
/// after a [`MOMENT`](super::MOMENT), so whoever presses twice does not answer it. A step back counts at once.
#[must_use]
pub fn question(texts: &Texts, about: About, open_for: Duration) -> UiModel {
    let stay = Wish::Stay.action();
    let (title, known, answers) = match about {
        About::GoOn => (
            texts.go_on_question,
            Some(text("lost", Look::Plain, texts.go_on_from)),
            [
                ("go-on", texts.go_on, Wish::GoOn.action()),
                ("stay", texts.cancel_go_on, stay.clone()),
            ],
        ),
        About::End => (
            texts.end_question,
            None,
            [
                ("stay", texts.stay, stay.clone()),
                ("end", texts.end, Wish::End.action()),
            ],
        ),
    };
    question::menu(id_of_question(), title, known, answers, stay, open_for)
}

/// Where both stand in the look of a game.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), stand_in);
    all.add(id_of_question(), stand_in::question);
}

/// The name at the upper left, the entries at the right, and a picture that fills the screen. In New Vegas one stays, and in
/// Fallout 3 it gives way to the next one.
fn stand_in(menu: &Asked<'_>) -> Arrangement {
    let mut all = stand_in::entries(menu, Some("title"), "entries");
    let shares = Shares::of(menu);
    let picture = |role: &&str| Picture {
        from: Source::Free((*role).to_owned()),
        cut: Cut::Cover([0.5, 0.5]),
        tint: Some(Paint::new(Tint::FirstScreen, 88)),
        solid: 255,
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
