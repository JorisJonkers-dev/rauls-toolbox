// SPDX-License-Identifier: GPL-3.0-only

//! The menus in the app: what the player does reaches the menu on top, and the engine follows what the
//! player does with its own menus.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::sync::Arc;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::message::{Message, MessageWriter};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::ui::UiScale;
use nvengine_input::{ActionDef, ActionId, Controls, InputContext, MenuStep, declare_actions};
use nvengine_loop::Stage;
use nvengine_settings::{Settings, declare};
use nvengine_ui::tiles::FileMenus;
use nvengine_ui::{Owner, PlayerId, StandIns, Theme, UiAnswer, UiHost, UiModel, UiRequest};

use crate::engine_menus::{self, Playing};
use crate::files::{self, BindingsOfMenus, ColoursOfTheGame, FontsOfTheGame, PluginsOfTheGame};
use crate::keys::{apply_action, preview_action, put_back_action};
use crate::loading::{self, LoadingScreen};
use crate::{OptionPreview, hear, load_menus, settings, wrist};

/// The menus of the player at this machine. Whoever has one gives it a [`UiRequest`], and hears in an
/// [`Answered`] what the player did.
///
/// The second part has those of the engine out of the files of a game, when there are any.
#[derive(Resource, Debug)]
// state: presentation
pub struct Menus(pub UiHost, pub(crate) Option<Arc<FileMenus>>);

/// The player did something with a menu. Whoever owns the menu follows it.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct Answered(pub UiAnswer);

/// How the menus look now: the look of the game, or the one that the player chose. What is drawn beside the world looks like that
/// too. It is up to date in [`MenuSystems::Draw`].
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct ThemeOfMenus(pub Theme);

/// What happens with the menus in [`Stage::Present`], in this order. An owner that is a system is one of those that follow. Whoever
/// asks which menu is open, as the pause of the game does, comes after [`MenuSystems::Settle`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuSystems {
    /// The menu on top gets what the player did, and the [`Answered`] are written.
    Hear,
    /// The engine follows with its own menus: the first screen, the pause and the settings.
    Engine,
    /// The other owners follow.
    Follow,
    /// The loading screen comes or goes. From here on the menu that is open stays the same in this frame.
    Settle,
    /// The menu on top is drawn.
    Draw,
}

/// Has the menus, and those of the engine itself: the first screen, the pause and the settings. It draws nothing.
#[derive(Debug, Clone, Copy)]
pub struct MenusPlugin {
    /// Who plays at this machine.
    pub player: PlayerId,
}

impl Plugin for MenusPlugin {
    fn build(&self, app: &mut App) {
        let order = (
            MenuSystems::Hear,
            MenuSystems::Engine,
            MenuSystems::Follow,
            MenuSystems::Settle,
            MenuSystems::Draw,
        );
        let mut menus = UiHost::new(self.player);
        menus.use_faces(Arc::new(StandIns::default()));
        app.insert_resource(Menus(menus, None))
            .init_resource::<ThemeOfMenus>()
            .init_resource::<Playing>()
            .insert_resource(OptionPreview::new())
            .init_resource::<BindingsOfMenus>()
            .init_resource::<FontsOfTheGame>()
            .init_resource::<PluginsOfTheGame>()
            .init_resource::<ColoursOfTheGame>()
            .init_resource::<LoadingScreen>()
            .init_resource::<wrist::Wrist>()
            .add_message::<wrist::WithThing>()
            .add_message::<wrist::WithQuest>()
            // What draws has it too. Without that the menus work all the same.
            .init_resource::<UiScale>()
            .add_message::<Answered>()
            .configure_sets(Update, order.chain().in_set(Stage::Present))
            .add_systems(
                Update,
                (
                    (
                        files::follow_the_files,
                        hear::hear,
                        wrist::hear,
                        hear::name_the_keys,
                        answer,
                    )
                        .chain()
                        .in_set(MenuSystems::Hear),
                    (engine_menus::follow, load_menus::follow, wrist::follow)
                        .chain()
                        .in_set(MenuSystems::Engine),
                    (
                        choose_theme,
                        files::follow_the_tiles,
                        loading::follow,
                        enter,
                    )
                        .chain()
                        .in_set(MenuSystems::Settle),
                ),
            );
        declare(app, settings::defs());
        let actions = [
            open_menu(),
            put_back_action(),
            preview_action(),
            apply_action(),
        ];
        declare_actions(app, actions);
        declare_actions(app, wrist::actions());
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

/// Makes the menus look as the player chose. While the mouse holds a slider they stay as they are, or
/// the slider for the size would run away from it.
fn choose_theme(
    settings: Res<'_, Settings>,
    playing: Res<'_, Playing>,
    colours: Res<'_, ColoursOfTheGame>,
    menus: Res<'_, Menus>,
    mut theme: ResMut<'_, ThemeOfMenus>,
) {
    if !menus.0.is_held() {
        let new = settings::theme(&settings, playing.game, colours.0);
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

#[cfg(test)]
mod tests;
