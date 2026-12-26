// SPDX-License-Identifier: GPL-3.0-only

//! The pause, and the question before the player leaves.
//!
//! It opens at any time while playing, and saving, loading, the settings and help are reached from here: `[documented]`,
//! claims C12 and C13 of `specs/menus/start-pause-settings.md`. The order of the entries, that they stand where those of
//! the first screen stand, and that leaving asks here too, is a `[hypothesis]`: C14 and C3 there. What cannot be done now
//! keeps its place, can have the focus, and says why.
//!
//! Ours is the line above them in a session: the others play on. Alone the world stands still, and it says nothing.
//!
//! The question is a menu of its own on top of the pause. So a step back from it, or its answer to stay, leads to the
//! pause, and the pause has the focus where it was.

use std::time::Duration;

use crate::arrange::{Arrangement, Asked};
use crate::host::{Did, UiAnswer};
use crate::model::{Branch, MenuId, Owner, UiAction, UiModel};
use crate::parts::{Look, button, column, list, text};
use crate::picture::{Is, Picture};
use crate::question;
use crate::stand_in::{self, Shares, StandIns};
use crate::texts::{Texts, filled};

/// How it looks where its parts stand in a card.
const PICTURE: &Picture = &[
    ("title", &[("look", Is::Word("title"))]),
    ("world", &[("look", Is::Word("quiet"))]),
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

/// Whether an entry does something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum May {
    /// It does.
    Yes,
    /// Not now. The entry says why.
    NotNow,
    /// This engine cannot do it yet.
    #[default]
    NotBuilt,
}

impl May {
    /// The entry, which says why nothing happens with it.
    pub(crate) fn entry(self, entry: Branch, texts: &Texts, not_now: &str) -> Branch {
        match self {
            Self::Yes => entry,
            Self::NotNow => entry.locked(not_now),
            Self::NotBuilt => entry.locked(texts.not_built),
        }
    }
}

/// What the player can do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Can {
    /// Whether he can save.
    pub save: May,
    /// Whether he can load a save.
    pub load: May,
    /// Whether there is help.
    pub help: May,
    /// Whether there is a list of the content that was bought in addition.
    pub added_content: May,
}

/// Where the player goes when he leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Leaving {
    /// To the first screen.
    #[default]
    ToFirstScreen,
    /// Out of the program.
    End,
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
    /// Help.
    Help,
    /// The content that was bought in addition.
    AddedContent,
    /// He wants to leave, so the [`question`] comes up.
    Ask(Leaving),
    /// He stays after all, so the question goes and the pause is there again.
    Stay,
    /// He leaves the game.
    Leave(Leaving),
}

impl Wish {
    const ALL: [(Self, &'static str); 11] = [
        (Self::GoOn, "pause.go-on"),
        (Self::Save, "pause.save"),
        (Self::Load, "pause.load"),
        (Self::Settings, "pause.settings"),
        (Self::Help, "pause.help"),
        (Self::AddedContent, "pause.added-content"),
        (Self::Ask(Leaving::ToFirstScreen), "pause.ask-first-screen"),
        (Self::Ask(Leaving::End), "pause.ask-end"),
        (Self::Stay, "pause.stay"),
        (Self::Leave(Leaving::ToFirstScreen), "pause.first-screen"),
        (Self::Leave(Leaving::End), "pause.end"),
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
    let added = entry("added-content", texts.added_content, Wish::AddedContent);
    let to_first = Wish::Ask(Leaving::ToFirstScreen);
    let entries = [
        entry("go-on", texts.go_on, Wish::GoOn),
        can.save.entry(
            entry("save", texts.save, Wish::Save),
            texts,
            texts.cannot_save_now,
        ),
        can.load.entry(
            entry("load", texts.load, Wish::Load),
            texts,
            texts.nothing_saved,
        ),
        entry("settings", texts.settings, Wish::Settings),
        can.help
            .entry(entry("help", texts.help, Wish::Help), texts, texts.not_now),
        can.added_content.entry(added, texts, texts.not_now),
        entry("first-screen", texts.to_first_screen, to_first),
        entry("end", texts.end, Wish::Ask(Leaving::End)),
    ];
    let world = match company {
        Company::Alone => None,
        Company::Host | Company::Guest => Some(text("world", Look::Plain, texts.others_play_on)),
    };
    let all = [text("title", Look::Plain, texts.paused)];
    let entries = [list("entries", world.into_iter().chain(entries))];
    let all = column("all", all.into_iter().chain(entries));
    UiModel::new(id(), all.does(Wish::GoOn.action())).drawn_by(PICTURE)
}

/// The question before he leaves. `open_for` is how long it is there: its answers count only after a
/// [`MOMENT`](super::MOMENT), so whoever presses twice does not answer it. A step back counts at once.
#[must_use]
pub fn question(
    texts: &Texts,
    leaving: Leaving,
    company: Company,
    saved: Saved,
    open_for: Duration,
) -> UiModel {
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
    let known = [text("lost", Look::Plain, &lost)].into_iter().chain(ends);
    let leave = match leaving {
        Leaving::ToFirstScreen => texts.to_first_screen,
        Leaving::End => texts.end,
    };
    let answers = [
        ("stay", texts.stay, Wish::Stay.action()),
        ("leave", leave, Wish::Leave(leaving).action()),
    ];
    let title = texts.leave_question;
    let back = Wish::Stay.action();
    question::menu(id_of_question(), title, known, answers, back, open_for)
}

/// Where both stand in the look of a game.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), stand_in);
    all.add(id_of_question(), stand_in::question);
}

/// The entries where those of the first screen are, over the world, which is darker than in play: `[hypothesis]`, claims C14
/// and C15 of `specs/menus/start-pause-settings.md`. The title is only for who cannot see that it is the pause.
fn stand_in(menu: &Asked<'_>) -> Arrangement {
    let mut all = stand_in::entries(menu, None, "entries");
    let shares = Shares::of(menu);
    let right = stand_in::dark_at_the_right(shares, 170);
    all.decor.extend([stand_in::dark(shares, 160), right]);
    all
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
