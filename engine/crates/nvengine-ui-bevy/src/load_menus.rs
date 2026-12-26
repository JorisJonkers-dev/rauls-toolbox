// SPDX-License-Identifier: GPL-3.0-only

//! The pages with the saved games and the one for a new character: which of them is open, and for whom.
//!
//! What they are is in [`nvengine_ui::screens::load`], and [`Playing`] has the characters. To load, to delete, to name a save and to
//! begin a game are for whoever has the games: he hears the same [`Answered`].

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::time::Duration;

use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::message::MessageReader;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::time::{Real, Time};
use nvengine_loop::RunningGame;
use nvengine_ui::screens::load::{self, Character, Save, Wish};
use nvengine_ui::screens::pause::{self, Saved};
use nvengine_ui::screens::{MOMENT, start};
use nvengine_ui::{MenuId, Owner, Texts, UiAnswer, UiModel};

use crate::engine_menus::{Playing, close, open_own, update};
use crate::menus::{Answered, Menus, open};

/// Which of them are open, besides the page with the characters.
#[derive(Debug, Default)]
pub struct Shown {
    /// Whose saves are shown.
    character: Option<String>,
    /// The save that was chosen.
    save: Option<Question<String>>,
    /// What is asked about it, or about a character.
    top: Option<Question<Top>>,
}

/// A question that is open. Its answers count after a [`MOMENT`].
#[derive(Debug)]
struct Question<T> {
    about: T,
    /// When it came up, by the time of the app.
    since: Duration,
    counts: bool,
}

#[derive(Debug)]
enum Top {
    DeleteSave(String),
    DeleteCharacter(String),
    /// The save, and what is written as its name.
    Name(String, String),
    /// A new character, and what is written as its name.
    New(String),
}

impl<T> Question<T> {
    const fn new(about: T, since: Duration) -> Self {
        Self {
            about,
            since,
            counts: false,
        }
    }

    const fn open_for(&self) -> Duration {
        if self.counts { MOMENT } else { Duration::ZERO }
    }

    /// Whether its answers count from now on, and did not before.
    fn ripens(&mut self, now: Duration) -> bool {
        // Without a time nobody presses twice.
        let counts = now == Duration::MAX || now.saturating_sub(self.since) >= MOMENT;
        counts && !std::mem::replace(&mut self.counts, counts)
    }
}

/// What the pages are made from.
struct Known<'a> {
    texts: &'static Texts,
    all: &'a [Character],
    /// How much of the game that runs is saved. Nothing when none runs.
    saved: Option<Saved>,
}

impl<'a> Known<'a> {
    fn character(&self, key: &str) -> Option<&'a Character> {
        self.all.iter().find(|character| character.key == key)
    }

    fn save(&self, key: &str) -> Option<(&'a Character, &'a Save)> {
        self.all.iter().find_map(|character| {
            let save = character.saves.iter().find(|save| save.key == key)?;
            Some((character, save))
        })
    }

    /// The menu of a save, while that is there.
    fn menu_of(&self, save: &Question<String>) -> Option<UiModel> {
        let (character, one) = self.save(&save.about)?;
        let open_for = save.open_for();
        Some(load::save(self.texts, character, one, self.saved, open_for))
    }

    fn question(&self, top: &Question<Top>) -> Option<UiModel> {
        let (texts, open_for) = (self.texts, top.open_for());
        Some(match &top.about {
            Top::DeleteSave(key) => load::delete_save(texts, self.save(key)?.1, open_for),
            Top::DeleteCharacter(key) => {
                load::delete_character(texts, self.character(key)?, open_for)
            }
            Top::Name(key, written) => load::name(texts, self.save(key)?.1, written, open_for),
            Top::New(written) => load::new_character(texts, written, open_for),
        })
    }
}

impl Top {
    fn id(&self) -> MenuId {
        match self {
            Self::DeleteSave(_) | Self::DeleteCharacter(_) => load::id_of_question(),
            Self::Name(..) => load::id_of_name(),
            Self::New(_) => load::id_of_new(),
        }
    }
}

/// Closes every one of these pages, because a game begins.
pub fn close_load(menus: &mut Menus) {
    let all = [
        load::id_of_question(),
        load::id_of_name(),
        load::id_of_new(),
        load::id_of_save(),
        load::id_of_saves(),
        load::id(),
    ];
    for menu in all {
        close(menus, menu);
    }
}

/// Opens the page with the characters.
pub fn open_load(menus: &mut Menus, playing: &Playing) {
    let menu = load::characters(menus.0.texts(), &playing.characters);
    open_own(menus, menu);
}

/// Opens what the player wants, and shows the pages that are open as things are now.
pub fn follow(
    mut answers: MessageReader<'_, '_, Answered>,
    mut menus: ResMut<'_, Menus>,
    playing: Res<'_, Playing>,
    game: Option<Res<'_, RunningGame>>,
    time: Option<Res<'_, Time<Real>>>,
    mut shown: Local<'_, Shown>,
) {
    let known = Known {
        texts: menus.0.texts(),
        all: &playing.characters,
        saved: game.is_some().then_some(playing.saved),
    };
    let now = time.map_or(Duration::MAX, |time| time.elapsed());
    for Answered(answer) in answers.read() {
        let is_new = start::Wish::of(answer) == Some(start::Wish::NewGame);
        let is_load = start::Wish::of(answer) == Some(start::Wish::Load)
            || pause::Wish::of(answer) == Some(pause::Wish::Load);
        if is_load {
            open_load(&mut menus, &playing);
        } else if is_new {
            let there_are = known.all.iter().filter(|one| !one.key.is_empty());
            let name = load::next_name(known.texts, there_are.count());
            asks(&mut menus, &known, &mut shown, Top::New(name), now);
        } else if let Some(wish) = Wish::of(answer) {
            does(&mut menus, &known, &mut shown, (answer, wish), now);
        }
    }
    show(&mut menus, &known, &mut shown, now, playing.is_changed());
}

/// Does what the player wants in one of the pages.
fn does(
    menus: &mut Menus,
    known: &Known<'_>,
    shown: &mut Shown,
    (answer, wish): (&UiAnswer, Wish),
    now: Duration,
) {
    match wish {
        Wish::Open(key) => {
            if let Some(character) = known.character(&key) {
                open_own(menus, load::saves(known.texts, character));
                shown.character = Some(key);
            }
        }
        Wish::Choose(key) => {
            let save = Question::new(key, now);
            if let Some(menu) = known.menu_of(&save) {
                open(menus, menu);
                shown.save = Some(save);
            }
        }
        Wish::AskName(key) => {
            let name = known.save(&key).map(|(_, save)| save.called(known.texts));
            let name = name.unwrap_or_default();
            instead(menus, shown);
            asks(menus, known, shown, Top::Name(key, name), now);
        }
        Wish::AskDelete(key) => {
            instead(menus, shown);
            asks(menus, known, shown, Top::DeleteSave(key), now);
        }
        Wish::AskDeleteCharacter(key) => {
            asks(menus, known, shown, Top::DeleteCharacter(key), now);
        }
        Wish::Written(text) => {
            let top = shown.top.as_mut();
            if let Some(Top::Name(_, written) | Top::New(written)) = top.map(|top| &mut top.about) {
                *written = text;
                show_top(menus, known, shown);
            }
        }
        Wish::Name(..) | Wish::Delete(_) | Wish::DeleteCharacter(_) | Wish::Back => {
            close(menus, answer.menu.clone());
        }
        // Whoever has the games closes them all when the game is there.
        Wish::Load(_) | Wish::Begin(_) => {}
    }
}

/// Closes the menu of a save, because what is asked about the save comes in its place. Two boxes would lie one on the other.
fn instead(menus: &mut Menus, shown: &mut Shown) {
    close(menus, load::id_of_save());
    shown.save = None;
}

fn asks(menus: &mut Menus, known: &Known<'_>, shown: &mut Shown, about: Top, now: Duration) {
    let top = Question::new(about, now);
    if let Some(menu) = known.question(&top) {
        open(menus, menu);
        shown.top = Some(top);
    }
}

fn show_top(menus: &mut Menus, known: &Known<'_>, shown: &Shown) {
    if let Some(top) = &shown.top {
        shows(menus, &top.about.id(), true, || known.question(top));
    }
}

/// Shows every page as things are now, when something is other than before, and closes those about something that is gone.
fn show(menus: &mut Menus, known: &Known<'_>, shown: &mut Shown, now: Duration, is_changed: bool) {
    let page = load::id();
    let is_other = is_changed || menus.has_other_buttons(&page);
    shows(menus, &page, is_other, || {
        (!known.all.is_empty()).then(|| load::characters(known.texts, known.all))
    });
    if let Some(key) = &shown.character {
        let page = load::id_of_saves();
        let is_other = is_changed || menus.has_other_buttons(&page);
        shows(menus, &page, is_other, || {
            Some(load::saves(known.texts, known.character(key)?))
        });
        shown.character.take_if(|_| !is_open(menus, &page));
    }
    if let Some(save) = &mut shown.save {
        let page = load::id_of_save();
        let is_other = save.ripens(now) || is_changed;
        shows(menus, &page, is_other, || known.menu_of(save));
        shown.save.take_if(|_| !is_open(menus, &page));
    }
    if let Some(top) = &mut shown.top {
        let page = top.about.id();
        if top.ripens(now) || is_changed {
            show_top(menus, known, shown);
        }
        shown.top.take_if(|_| !is_open(menus, &page));
    }
}

/// Shows a page as it is now when it is open and other than before, and closes it when there is nothing to show any more.
fn shows(menus: &mut Menus, page: &MenuId, is_other: bool, menu: impl FnOnce() -> Option<UiModel>) {
    if !is_other || !is_open(menus, page) {
        return;
    }
    match menu() {
        Some(menu) => update(menus, page, || menu),
        None => close(menus, page.clone()),
    }
}

fn is_open(menus: &Menus, page: &MenuId) -> bool {
    menus.0.has(&Owner::Engine, page)
}

#[cfg(test)]
mod tests;
