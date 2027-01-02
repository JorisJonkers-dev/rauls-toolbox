// SPDX-License-Identifier: GPL-3.0-only

//! The menus on the screen.
//!
//! `nvengine-ui` knows what is open and what has the focus, and this crate joins it to the engine: it
//! hears the player, draws the menu on top with Bevy, and shows the menus of the engine: the first
//! screen, the pause and the settings, in the look of the game that is played. A mod that
//! brings a menu file of its own gives them the look of that file, as the setting [`MENU_FILES`] says.
//!
//! [`Menus`] is where every owner of a menu asks for it. What the player does with it comes as an
//! [`Answered`].
//!
//! [`UiPlugins`] is this crate's one plugin group. It comes after the groups of `nvengine-settings` and
//! `nvengine-input`, which `EnginePlugins` has, and after something that draws, such as `WgpuPlugins` of
//! `nvengine-render-wgpu`.

#![forbid(unsafe_code)]

mod art;
mod beforehand;
mod display;
mod draw;
mod engine_menus;
mod files;
mod free;
mod hear;
mod keys;
mod letters;
mod load_menus;
mod loading;
mod measure;
mod menus;
mod pieces;
mod preview;
mod settings;
pub mod settings_page;
mod spinner;
mod tones;
mod wrist;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder};
use bevy::sprite::SpritePlugin;
use bevy::sprite_render::SpriteRenderPlugin;
use bevy::text::TextPlugin;
use bevy::ui::UiPlugin;
use bevy::ui_render::UiRenderPlugin;
use nvengine_ui::PlayerId;

pub use display::{Heading, OnDisplay};
pub use engine_menus::{Playing, close_loading, open_pause, open_start, show_loading};
pub use files::{BindingsOfMenus, ColoursOfTheGame, FontsOfTheGame, PluginsOfTheGame};
pub use free::{Fonts, Pictures};
pub use keys::named as key_name;
pub use load_menus::{close_load, open_load};
pub use loading::{Coming, DarkSystems, LoadingScreen, OwnScreen};
pub use menus::{Answered, MenuSystems, Menus, MenusPlugin, ThemeOfMenus, open};
pub use preview::OptionPreview;

pub use wrist::{Does, WithQuest, WithThing, Wrist};

pub use settings::{
    CLEAR_COLOURS, COLOUR, CROSSHAIR, HINTS, LESS_MOTION, LOOK, MENU_FILES, SIZE, SPINNER,
};

/// Draws the menu on top.
#[derive(Debug, Clone, Copy, Default)]
pub struct DrawMenusPlugin;

impl Plugin for DrawMenusPlugin {
    fn build(&self, app: &mut App) {
        draw::add(app);
    }
}

/// The plugin group of this crate, with the parts of Bevy that put boxes and text on the screen. They
/// come on top of what the camera draws.
#[derive(Debug, Clone, Copy)]
pub struct UiPlugins {
    /// Who plays at this machine.
    pub player: PlayerId,
}

impl PluginGroup for UiPlugins {
    fn build(self) -> PluginGroupBuilder {
        let player = self.player;
        PluginGroupBuilder::start::<Self>()
            .add(SpritePlugin)
            .add(SpriteRenderPlugin)
            .add(TextPlugin)
            .add(UiPlugin)
            .add(UiRenderPlugin)
            .add(MenusPlugin { player })
            .add(DrawMenusPlugin)
            .add(spinner::DrawSpinnersPlugin)
    }
}
