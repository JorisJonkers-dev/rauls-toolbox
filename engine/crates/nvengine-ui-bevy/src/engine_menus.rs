// SPDX-License-Identifier: GPL-3.0-only

//! The menus of the engine itself: it opens them, does what the player wants there, and keeps them as things are now.
//!
//! What they are is in the screens of `nvengine-ui`. What only the owner of the games can do, such as to begin one or to
//! save, is an [`Answered`] like that of any menu, and he follows it.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::sync::Arc;
use std::time::Duration;

use bevy::app::AppExit;
use bevy::ecs::change_detection::{DetectChanges, DetectChangesMut};
use bevy::ecs::message::{MessageReader, MessageWriter};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::time::{Real, Time};
use nvengine_looks::Costs;
use nvengine_loop::RunningGame;
use nvengine_settings::Settings;
use nvengine_ui::looks::UNSAID;
use nvengine_ui::screens::load::Character;
use nvengine_ui::screens::loading::{self, Loading};
use nvengine_ui::screens::pause::{self, Company, Here, Leaving, Pause, Saved};
use nvengine_ui::screens::start::{self, LastSave, Start};
use nvengine_ui::screens::{MOMENT, settings};
use nvengine_ui::{
    Did, Game, MenuId, Owner, Texts, UiAction, UiAnswer, UiChange, UiModel, UiPatch, UiRequest,
    Value,
};

use crate::OptionPreview;
use crate::menus::{Answered, Menus, ask, open};
use crate::settings_page::{self, Refused};

/// What the menus of the engine say about the game and what the player can do there. Whoever has the games keeps it as things
/// are.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
// state: presentation
pub struct Playing {
    /// Which game it is. It decides the look of the menus and the options on the page for play.
    pub game: Game,
    /// The name on the first screen: that of a made-up world. When it is empty, it is that of the engine.
    pub name: String,
    /// The line below it. It can be empty.
    pub line: String,
    /// How many mods are on, when somebody counted them.
    pub mods: Option<u32>,
    /// How many saves there are, when somebody counted them.
    pub saves: Option<u32>,
    /// The characters with their saves, as the page for loading shows them.
    pub characters: Arc<[Character]>,
    /// What there is to know about the last save.
    pub last_save: Option<LastSave>,
    /// Where the player is, what he is doing and how he is. Whoever has the simulation says it, and leaves out what that does
    /// not have.
    pub here: Here,
    /// How many players there are, he among them, when somebody counted them.
    pub players: Option<u32>,
    /// With whom the player plays.
    pub company: Company,
    /// How much of what he did is saved.
    pub saved: Saved,
    /// What he can do in the first screen.
    pub at_the_start: start::Can,
    /// What he can do in the pause.
    pub in_the_pause: pause::Can,
}

impl Default for Playing {
    fn default() -> Self {
        Self {
            game: UNSAID,
            name: String::new(),
            line: String::new(),
            mods: None,
            saves: None,
            characters: Arc::default(),
            last_save: None,
            here: Here::default(),
            players: None,
            company: Company::default(),
            saved: Saved::Never,
            at_the_start: start::Can::default(),
            in_the_pause: pause::Can::default(),
        }
    }
}

/// Opens the first screen for the player at this machine.
pub fn open_start(menus: &mut Menus, playing: &Playing) {
    let texts = menus.0.texts();
    open_own(menus, start_menu(texts, playing));
}

/// Opens the pause for the player at this machine.
pub fn open_pause(menus: &mut Menus, playing: &Playing) {
    let texts = menus.0.texts();
    open_own(menus, pause_menu(texts, playing));
}

/// Shows the loading screen as it is now. Whoever loads calls it whenever there is more, and [`close_loading`] at the end.
pub fn show_loading(menus: &mut Menus, loading: &Loading) {
    let menu = loading::menu(menus.0.texts(), loading);
    if menus.0.has(&Owner::Engine, &loading::id()) {
        let patch = UiPatch(vec![UiChange::Put(menu.nodes)]);
        ask(menus, UiRequest::Update(loading::id(), patch));
    } else {
        open(menus, menu);
    }
}

/// The world is there, so the loading screen goes.
pub fn close_loading(menus: &mut Menus) {
    close(menus, loading::id());
}

/// Opens a menu that can come from a file.
pub(crate) fn open_own(menus: &mut Menus, menu: UiModel) {
    let menu = menus.begins(menu);
    open(menus, menu);
}

fn start_menu(texts: &Texts, playing: &Playing) -> UiModel {
    let start = Start {
        name: &playing.name,
        line: &playing.line,
        can: playing.at_the_start,
        saves: playing.saves,
        last_save: playing.last_save.as_ref(),
        mods: playing.mods,
    };
    start::menu(texts, &start)
}

pub(crate) fn pause_menu(texts: &Texts, playing: &Playing) -> UiModel {
    let pause = Pause {
        company: playing.company,
        can: playing.in_the_pause,
        saves: playing.saves,
        players: playing.players,
        saved: playing.saved,
        here: &playing.here,
    };
    pause::menu(texts, &pause)
}

/// A question that is open.
#[derive(Debug, Clone)]
pub struct Question {
    about: About,
    /// When it came up, by the time of the app.
    since: Duration,
    /// Whether its answers count.
    counts: bool,
}

#[derive(Debug, Clone)]
enum About {
    Start(start::About),
    Leaving(Leaving),
    /// The defaults of the page of the settings with this name.
    Defaults(String),
}

impl Question {
    const fn new(about: About, now: Duration) -> Self {
        Self {
            about,
            since: now,
            counts: false,
        }
    }

    fn id(&self) -> MenuId {
        match self.about {
            About::Start(_) => start::id_of_question(),
            About::Leaving(_) => pause::id_of_question(),
            About::Defaults(_) => settings::id_of_question(),
        }
    }

    fn menu(&self, texts: &Texts, playing: &Playing) -> UiModel {
        let open_for = if self.counts { MOMENT } else { Duration::ZERO };
        match &self.about {
            About::Start(about) => start::question(texts, *about, open_for),
            About::Leaving(leaving) => {
                pause::question(texts, *leaving, playing.company, playing.saved, open_for)
            }
            About::Defaults(page) => settings_page::question(texts, page, open_for),
        }
    }
}

/// What the settings show: the [`Settings::revision`], what was refused, and whether a game runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    revision: u64,
    refused: Option<Refused>,
    game_runs: bool,
    preview: OptionPreview,
}

/// Follows what the player did in the menus of the engine, and shows there what is other than before.
#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "what the menus of the engine show comes from many sides"
)]
pub fn follow(
    mut answers: MessageReader<'_, '_, Answered>,
    mut menus: ResMut<'_, Menus>,
    mut settings: ResMut<'_, Settings>,
    (playing, mut preview): (Res<'_, Playing>, ResMut<'_, OptionPreview>),
    game: Option<Res<'_, RunningGame>>,
    costs: Option<Res<'_, Costs>>,
    time: Option<Res<'_, Time<Real>>>,
    mut page: Local<'_, Option<Page>>,
    mut question: Local<'_, Option<Question>>,
    mut exit: MessageWriter<'_, AppExit>,
) {
    let texts = menus.0.texts();
    // Without a time nobody presses twice, and the answers count at once.
    let now = time.map_or(Duration::MAX, |time| time.elapsed());
    let mut asks = None;
    let mut opens_settings = false;
    let mut refused = None;
    let mut touched = false;
    for Answered(answer) in answers.read() {
        // A tile that a mod adds is one that only its file follows.
        if menus.press(answer) {
            continue;
        }
        if let Some(wish) = start::Wish::of(answer) {
            match wish {
                start::Wish::Ask(about) => asks = Some(About::Start(about)),
                start::Wish::Stay | start::Wish::GoOn => close(&mut menus, start::id_of_question()),
                start::Wish::Settings => opens_settings = true,
                start::Wish::End => {
                    exit.write(AppExit::Success);
                }
                start::Wish::NewGame
                | start::Wish::Load
                | start::Wish::Together
                | start::Wish::Credits
                | start::Wish::AddedContent => {}
            }
        } else if let Some(wish) = pause::Wish::of(answer) {
            match wish {
                pause::Wish::GoOn => close(&mut menus, pause::id()),
                pause::Wish::Settings => opens_settings = true,
                pause::Wish::Ask(leaving) => asks = Some(About::Leaving(leaving)),
                pause::Wish::Stay => close(&mut menus, pause::id_of_question()),
                pause::Wish::Leave(Leaving::ToFirstScreen) => {
                    close(&mut menus, pause::id_of_question());
                    close(&mut menus, pause::id());
                    open_start(&mut menus, &playing);
                }
                pause::Wish::Leave(Leaving::End) => {
                    exit.write(AppExit::Success);
                }
                pause::Wish::Save
                | pause::Wish::Load
                | pause::Wish::Help
                | pause::Wish::Together
                | pause::Wish::AddedContent => {}
            }
        } else if let Some(action) = put_back(answer) {
            settings_page::put_back(&mut settings, action, preview.is_drawn);
            touched = true;
        } else if let Some((action, value)) = in_the_settings(answer) {
            match follow_settings(&mut menus, &mut settings, &mut preview, action, value) {
                Then::Asks(about) => asks = Some(about),
                Then::Closed => {}
                Then::Shows(why) => (refused, touched) = (why, true),
            }
        }
    }
    if let Some(about) = asks {
        let new = Question::new(about, now);
        open(&mut menus, new.menu(texts, &playing));
        *question = Some(new);
    }
    let is_changed = playing.is_changed() && !playing.is_added();
    follow_playing(&mut menus, &playing, is_changed);
    follow_question(&mut menus, &playing, &mut question, now, is_changed);
    let game_runs = game.is_some();
    let menu = |settings: &Settings, refused: Option<&Refused>| {
        settings_page::menu(
            settings,
            texts,
            playing.game,
            refused,
            game_runs,
            costs.as_deref(),
            &preview,
        )
    };
    if opens_settings {
        settings.drop_tried();
        open_own(&mut menus, menu(&settings, None));
    }
    if !menus.0.has(&Owner::Engine, &settings::id()) {
        if page.take().is_some() {
            // Whoever leaves without applying what he tried has everything as it was.
            settings.drop_tried();
        }
        follow_preview(&mut menus, &settings, &mut preview);
        return;
    }
    // A setting can be changed from elsewhere while they are open.
    let before = page.take();
    let refused = if touched {
        refused
    } else {
        before.as_ref().and_then(|page| page.refused.clone())
    };
    let new = Page {
        revision: settings.revision(),
        refused,
        game_runs,
        preview: preview.clone(),
    };
    let is_other = before.as_ref() != Some(&new) || touched || is_changed;
    if !opens_settings && (is_other || menus.has_other_buttons(&settings::id())) {
        update(&mut menus, &settings::id(), || {
            menu(&settings, new.refused.as_ref())
        });
    }
    *page = Some(new);
    follow_preview(&mut menus, &settings, &mut preview);
}

/// Shows the preview on the whole screen as it is now, and tells whoever draws it which option it is about: none when the settings
/// are closed.
fn follow_preview(menus: &mut Menus, settings: &Settings, preview: &mut ResMut<'_, OptionPreview>) {
    let is_open = menus.0.has(&Owner::Engine, &settings::id());
    if is_open && preview.is_whole {
        let texts = menus.0.texts();
        update(menus, &settings::id_of_the_preview(), || {
            settings_page::whole_preview(settings, texts, preview)
        });
    }
    let now = OptionPreview {
        is_open,
        is_whole: is_open && menus.0.has(&Owner::Engine, &settings::id_of_the_preview()),
        option: shown_option(menus, preview).filter(|_| is_open),
        ..preview.clone()
    };
    preview.set_if_neq(now);
}

/// The option beside which the preview is: that with the focus, and the last one while the focus is on the preview itself.
fn shown_option(menus: &Menus, preview: &OptionPreview) -> Option<String> {
    let last = || preview.option.clone();
    if menus.0.top() != Some((&Owner::Engine, &settings::id())) {
        return last();
    }
    let focus = menus.0.focus()?.as_str();
    if focus.starts_with("preview ") {
        return last();
    }
    settings::is_seen(focus).then(|| focus.to_owned())
}

/// Lets the answers of the question that is open count after a moment, and forgets it when it is closed.
fn follow_question(
    menus: &mut Menus,
    playing: &Playing,
    question: &mut Option<Question>,
    now: Duration,
    is_changed: bool,
) {
    let texts = menus.0.texts();
    let Some(open) = question else { return };
    let counts = open.counts || now == Duration::MAX || now.saturating_sub(open.since) >= MOMENT;
    if counts != open.counts || is_changed {
        open.counts = counts;
        update(menus, &open.id(), || open.menu(texts, playing));
    }
    if !menus.0.has(&Owner::Engine, &open.id()) {
        *question = None;
    }
}

/// Shows the first screen and the pause as they are now, when what is played is other than before or their files have other
/// buttons.
fn follow_playing(menus: &mut Menus, playing: &Playing, is_changed: bool) {
    let texts = menus.0.texts();
    if is_changed || menus.has_other_buttons(&start::id()) {
        update(menus, &start::id(), || start_menu(texts, playing));
    }
    if is_changed || menus.has_other_buttons(&pause::id()) {
        update(menus, &pause::id(), || pause_menu(texts, playing));
    }
}

/// What comes after something that the player did in the settings.
enum Then {
    /// This question.
    Asks(About),
    /// Nothing, because the menu in which he did it is closed.
    Closed,
    /// The settings as they are now, and why one of them did not take a value.
    Shows(Option<Refused>),
}

/// Does what the player wants in the settings or in their question.
fn follow_settings(
    menus: &mut Menus,
    settings: &mut Settings,
    preview: &mut OptionPreview,
    action: &UiAction,
    value: Option<&Value>,
) -> Then {
    if let Some(page) = settings_page::asks_about(action) {
        return Then::Asks(About::Defaults(page.to_owned()));
    }
    match action.target.as_str() {
        settings_page::SPLIT => {
            if let Some(Value::Int(split)) = value {
                preview.split = *split;
            }
            return Then::Shows(None);
        }
        settings_page::WHOLE => {
            let texts = menus.0.texts();
            if preview.option.is_some() {
                preview.is_whole = true;
                open(
                    menus,
                    settings_page::whole_preview(settings, texts, preview),
                );
            }
            return Then::Closed;
        }
        settings_page::NOT_WHOLE => {
            close(menus, settings::id_of_the_preview());
            return Then::Closed;
        }
        settings_page::APPLY => {
            settings.take_tried();
            return Then::Shows(None);
        }
        _ => {}
    }
    let closes = match action.target.as_str() {
        settings_page::BACK => Some(settings::id()),
        settings_page::STAY | settings_page::RESET => Some(settings::id_of_question()),
        _ => None,
    };
    if let Some(menu) = closes {
        close(menus, menu);
    }
    if [settings_page::BACK, settings_page::STAY].contains(&action.target.as_str()) {
        return Then::Closed;
    }
    let has_preview = preview.is_drawn;
    Then::Shows(settings_page::follow(settings, action, value, has_preview))
}

/// What the player did in the settings or in their question.
fn in_the_settings(answer: &UiAnswer) -> Option<(&UiAction, Option<&Value>)> {
    let Did::Used { action, value, .. } = &answer.did else {
        return None;
    };
    let ours = [
        settings::id(),
        settings::id_of_question(),
        settings::id_of_the_preview(),
    ];
    let is_here = ours.contains(&answer.menu);
    let is_here = is_here && answer.owner == Owner::Engine;
    is_here.then_some((action, value.as_ref()))
}

/// The setting that the player wants to be as it was at first.
fn put_back(answer: &UiAnswer) -> Option<&UiAction> {
    let is_here = answer.menu == settings::id() && answer.owner == Owner::Engine;
    match &answer.did {
        Did::PutBack { action, .. } if is_here => Some(action),
        _ => None,
    }
}

/// Closes a menu of the engine, when it is open.
pub(crate) fn close(menus: &mut Menus, menu: MenuId) {
    if menus.0.has(&Owner::Engine, &menu) {
        ask(menus, UiRequest::Close(menu));
    }
}

/// Shows a menu of the engine as it is now, when it is open.
pub(crate) fn update(menus: &mut Menus, id: &MenuId, menu: impl FnOnce() -> UiModel) {
    if menus.0.has(&Owner::Engine, id) {
        let menu = menus.with_added(menu());
        let patch = UiPatch(vec![UiChange::Put(menu.nodes)]);
        ask(menus, UiRequest::Update(id.clone(), patch));
    }
}

#[cfg(test)]
pub(crate) mod tests;
