// SPDX-License-Identifier: GPL-3.0-only

//! The pause, and the question before the player leaves.
//!
//! The original has save, load, settings and quit here: `[documented]`, `ui_menus.game_menus` in
//! `docs/research/engine-map-interface-and-mods-2026-12-24.md`. That they stand in this order, with going on before them,
//! and that quitting asks here too, is a `[hypothesis]`. What cannot be done now keeps its place and is off.
//!
//! Ours is the line below them: alone the world rests, and in a session the others play on.
//!
//! The question is a menu of its own on top of the pause. So a step back from it, or its answer to stay, leads to the
//! pause, and the pause has the focus where it was.

use std::time::Duration;

use super::MOMENT;
use crate::host::{Did, UiAnswer};
use crate::model::{Branch, MenuId, Owner, UiAction, UiModel};
use crate::parts::{Look, button, column, text};
use crate::picture::{Is, Picture};
use crate::texts::{Texts, filled};

/// Where both stand and how they look.
const PICTURE: &Picture = &[
    (
        "all",
        &[("across", Is::Word("middle")), ("down", Is::Word("middle"))],
    ),
    ("title", &[("look", Is::Word("title"))]),
    ("world", &[("look", Is::Word("quiet"))]),
    ("lost", &[("look", Is::Word("plain"))]),
    ("ends", &[("look", Is::Word("warning"))]),
];

/// The name of the pause.
#[must_use]
pub fn id() -> MenuId {
    "pause".into()
}

/// The name of the question.
#[must_use]
pub fn id_of_question() -> MenuId {
    "pause leave".into()
}

/// With whom the player plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Company {
    /// With nobody, so the world rests.
    #[default]
    Alone,
    /// With others, on this machine. The session ends when he leaves (D36 in `docs/design/README.md`).
    Host,
    /// With others, on the machine of one of them.
    Guest,
}

/// What the player can do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Can {
    /// Whether he can save.
    pub save: bool,
    /// Whether he can load a save.
    pub load: bool,
}

/// How much of what the player did is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saved {
    /// All of it.
    All,
    /// What he did up to this long ago.
    Until(Duration),
    /// Nothing.
    Never,
}

/// What the player at this machine wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wish {
    /// The pause ends.
    GoOn,
    /// The page with which he saves.
    Save,
    /// The list of saves.
    Load,
    /// The settings.
    Settings,
    /// He wants to leave, so the [`question`] comes up.
    Ask,
    /// He stays after all, so the question goes and the pause is there again.
    Stay,
    /// He leaves the game.
    Leave,
}

impl Wish {
    const ALL: [(Self, &'static str); 7] = [
        (Self::GoOn, "pause.go-on"),
        (Self::Save, "pause.save"),
        (Self::Load, "pause.load"),
        (Self::Settings, "pause.settings"),
        (Self::Ask, "pause.ask"),
        (Self::Stay, "pause.stay"),
        (Self::Leave, "pause.leave"),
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

/// The pause.
#[must_use]
pub fn menu(texts: &Texts, company: Company, can: Can) -> UiModel {
    let entry = |id: &str, on_it: &str, wish: Wish| button(id, on_it, wish.action());
    let may = |id: &str, on_it: &str, wish: Wish, can: bool| {
        let entry = entry(id, on_it, wish);
        if can { entry } else { entry.off() }
    };
    let world = match company {
        Company::Alone => texts.world_rests,
        Company::Host | Company::Guest => texts.others_play_on,
    };
    let all = [
        text("title", Look::Plain, texts.paused),
        entry("go-on", texts.go_on, Wish::GoOn),
        may("save", texts.save, Wish::Save, can.save),
        may("load", texts.load, Wish::Load, can.load),
        entry("settings", texts.settings, Wish::Settings),
        entry("leave", texts.leave, Wish::Ask),
        text("world", Look::Plain, world),
    ];
    let all = column("all", all).does(Wish::GoOn.action());
    UiModel::new(id(), all).drawn_by(PICTURE)
}

/// The question before he leaves. `open_for` is how long it is there: its answers count only after a [`MOMENT`], so
/// whoever presses twice does not answer it. A step back counts at once.
#[must_use]
pub fn question(texts: &Texts, company: Company, saved: Saved, open_for: Duration) -> UiModel {
    let answer = |id: &str, on_it: &str, wish: Wish| {
        if open_for < MOMENT {
            Branch::new(id, "button", on_it)
        } else {
            button(id, on_it, wish.action())
        }
    };
    let lost = match saved {
        Saved::All => texts.all_is_saved.to_owned(),
        Saved::Until(ago) => filled(texts.saved_until, &[("time", &how_long(texts, ago))]),
        Saved::Never => texts.never_saved.to_owned(),
    };
    let ends = match company {
        Company::Alone => None,
        Company::Host => Some(text("ends", Look::Plain, texts.session_ends)),
        Company::Guest => Some(text("world", Look::Plain, texts.play_on_without_you)),
    };
    let title = text("title", Look::Plain, texts.leave_question);
    let lost = text("lost", Look::Plain, &lost);
    let stay = answer("stay", texts.stay, Wish::Stay);
    let leave = answer("leave", texts.leave, Wish::Leave);
    let all = [title, lost].into_iter().chain(ends).chain([stay, leave]);
    let all = column("all", all).does(Wish::Stay.action());
    UiModel::new(id_of_question(), all).drawn_by(PICTURE)
}

/// A time in the words of the player. It changes once in a minute, so the menu does not change in every frame.
fn how_long(texts: &Texts, time: Duration) -> String {
    let minutes = time.as_secs() / 60;
    let (hours, rest) = (minutes / 60, minutes % 60);
    match (hours, rest) {
        (0, 0) => texts.no_minute.to_owned(),
        (0, _) => filled(texts.minutes, &[("minutes", &rest.to_string())]),
        _ => {
            let (hours, minutes) = (hours.to_string(), rest.to_string());
            filled(texts.hours, &[("hours", &hours), ("minutes", &minutes)])
        }
    }
}

#[cfg(test)]
#[path = "pause/tests.rs"]
mod tests;
