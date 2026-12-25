// SPDX-License-Identifier: GPL-3.0-only

//! The menus in the app: what the player does reaches the menu on top, and the engine follows what the
//! player does with its own menus.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, AppExit, Plugin, Update};
use bevy::ecs::message::{Message, MessageReader, MessageWriter};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::ui::UiScale;
use nvengine_input::{ActionDef, ActionId, Controls, InputContext, MenuStep, declare_actions};
use nvengine_loop::{RunningGame, Stage};
use nvengine_settings::{Settings, declare};
use nvengine_ui::{Did, Owner, PlayerId, Theme, UiAnswer, UiHost, UiModel, UiPatch, UiRequest};

use crate::settings_page::Refused;
use crate::{hear, pause, settings, settings_page};

/// The menus of the player at this machine. Whoever has one gives it a [`UiRequest`], and hears in an
/// [`Answered`] what the player did.
#[derive(Resource, Debug)]
// state: presentation
pub struct Menus(pub UiHost);

/// The player did something with a menu. Whoever owns the menu follows it.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct Answered(pub UiAnswer);

/// How the menus look now.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct ThemeOfMenus(pub Theme);

/// What happens with the menus in [`Stage::Present`], in this order. An owner that is a system comes
/// between the first and the last.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuSystems {
    /// The menu on top gets what the player did, and the [`Answered`] are written.
    Hear,
    /// The owners follow.
    Follow,
    /// The menu on top is drawn.
    Draw,
}

/// Has the menus, and the pause menu and the settings page of the engine. It draws nothing.
#[derive(Debug, Clone, Copy)]
pub struct MenusPlugin {
    /// Who plays at this machine.
    pub player: PlayerId,
}

impl Plugin for MenusPlugin {
    fn build(&self, app: &mut App) {
        let order = (MenuSystems::Hear, MenuSystems::Follow, MenuSystems::Draw);
        app.insert_resource(Menus(UiHost::new(self.player)))
            .init_resource::<ThemeOfMenus>()
            // What draws has it too. Without that the menus work all the same.
            .init_resource::<UiScale>()
            .add_message::<Answered>()
            .configure_sets(Update, order.chain().in_set(Stage::Present))
            .add_systems(
                Update,
                (
                    (hear::hear, answer).chain().in_set(MenuSystems::Hear),
                    follow.in_set(MenuSystems::Follow),
                    (choose_theme.before(MenuSystems::Draw), enter)
                        .after(MenuSystems::Follow)
                        .in_set(Stage::Present),
                ),
            );
        declare(app, settings::defs());
        declare_actions(app, [open_menu()]);
    }
}

/// Opens the pause menu while the player plays. It is a step back like that in a menu, and with no menu
/// open that is what it means.
fn open_menu() -> ActionDef {
    let id = ActionId::new("ui.menu");
    let about = "Opens the menu of the game.";
    ActionDef::button(
        id,
        InputContext::Play,
        "Menu",
        about,
        "key:Escape pad:Start",
    )
    .steps(MenuStep::Back)
}

/// Hands on what the player did.
fn answer(mut menus: ResMut<'_, Menus>, mut answers: MessageWriter<'_, Answered>) {
    answers.write_batch(menus.0.answers().into_iter().map(Answered));
}

/// Asks for a menu of the engine. One that is refused is a fault in the engine.
pub fn ask(menus: &mut Menus, request: UiRequest) {
    if let Err(why) = menus.0.handle(&Owner::Engine, request) {
        let why = why.to_string();
        tracing::error!(why, "a menu of the engine is not shown");
    }
}

/// Opens a menu of the engine for the player at this machine.
pub fn open(menus: &mut Menus, menu: UiModel) {
    let player = menus.0.player();
    ask(menus, UiRequest::Open(player, menu));
}

/// What the settings page shows: the [`Settings::revision`], what was refused, and whether a game
/// runs.
type Page = (u64, Option<Refused>, bool);

/// Follows what the player did in the menus of the engine.
fn follow(
    mut answers: MessageReader<'_, '_, Answered>,
    mut menus: ResMut<'_, Menus>,
    mut settings: ResMut<'_, Settings>,
    game: Option<Res<'_, RunningGame>>,
    mut page: Local<'_, Option<Page>>,
    mut exit: MessageWriter<'_, AppExit>,
) {
    let texts = menus.0.texts();
    let game_runs = game.is_some();
    let mut refused = None;
    let mut touched = false;
    for Answered(answer) in answers.read() {
        let (Owner::Engine, Did::Used { action, value, .. }) = (&answer.owner, &answer.did) else {
            continue;
        };
        match action.target.as_str() {
            pause::GO_ON => ask(&mut menus, UiRequest::Close(pause::id())),
            pause::SETTINGS => {
                *page = Some((settings.revision(), None, game_runs));
                open(
                    &mut menus,
                    settings_page::menu(&settings, texts, None, game_runs),
                );
            }
            pause::LEAVE => {
                exit.write(AppExit::Success);
            }
            settings_page::BACK => ask(&mut menus, UiRequest::Close(settings_page::id())),
            _ => {
                refused = settings_page::follow(&mut settings, action, value.as_ref());
                touched = true;
            }
        }
    }
    if !menus.0.has(&Owner::Engine, &settings_page::id()) {
        *page = None;
        return;
    }
    // A setting can be changed from elsewhere while the page is open.
    let is_known = page.is_some();
    let (revision, before, ran) = page.get_or_insert((settings.revision(), None, game_runs));
    if is_known && !touched && *revision == settings.revision() && *ran == game_runs {
        return;
    }
    if touched {
        *before = refused;
    }
    (*revision, *ran) = (settings.revision(), game_runs);
    let menu = settings_page::menu(&settings, texts, before.as_ref(), game_runs);
    let patch = UiPatch(vec![nvengine_ui::UiChange::Put(menu.nodes)]);
    ask(&mut menus, UiRequest::Update(settings_page::id(), patch));
}

/// Makes the menus look as the player chose. While the mouse holds a slider they stay as they are, or
/// the slider for the size would run away from it.
fn choose_theme(
    settings: Res<'_, Settings>,
    menus: Res<'_, Menus>,
    mut theme: ResMut<'_, ThemeOfMenus>,
) {
    if !menus.0.is_held() {
        let new = settings::theme(&settings);
        if theme.0 != new {
            theme.0 = new;
        }
    }
}

/// Tells the input what the player does now: playing, going through a menu or writing.
fn enter(
    menus: Res<'_, Menus>,
    mut controls: ResMut<'_, Controls>,
    mut last: Local<'_, Option<InputContext>>,
) {
    let now = if menus.0.takes_letters() {
        InputContext::Text
    } else if menus.0.is_open() {
        InputContext::Menu
    } else {
        InputContext::Play
    };
    if last.replace(now) != Some(now) {
        controls.enter(now);
    }
}

/// Opens the pause menu.
pub fn pause(menus: &mut Menus) {
    let texts = menus.0.texts();
    open(menus, pause::menu(texts));
}

#[cfg(test)]
mod tests;
