// SPDX-License-Identifier: GPL-3.0-only

//! The menus on the screen.
//!
//! `nvengine-ui` knows what is open and what has the focus, and this crate joins it to the engine: it
//! hears the player, draws the menu on top with Bevy, and has the two menus of the engine, the pause
//! menu and the settings page.
//!
//! [`Menus`] is where every owner of a menu asks for it. What the player does with it comes as an
//! [`Answered`].
//!
//! [`UiPlugins`] is this crate's one plugin group. It comes after the groups of `nvengine-settings` and
//! `nvengine-input`, which `EnginePlugins` has, and after something that draws, such as `WgpuPlugins` of
//! `nvengine-render-wgpu`.

#![forbid(unsafe_code)]

mod draw;
mod hear;
mod menus;
pub mod pause;
mod pieces;
mod settings;
pub mod settings_page;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder};
use bevy::sprite::SpritePlugin;
use bevy::sprite_render::SpriteRenderPlugin;
use bevy::text::TextPlugin;
use bevy::ui::UiPlugin;
use bevy::ui_render::UiRenderPlugin;
use nvengine_ui::PlayerId;

pub use menus::{Answered, MenuSystems, Menus, MenusPlugin, open, pause as open_pause};
pub use settings::{CLEAR_COLOURS, SIZE};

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
    }
}
