// SPDX-License-Identifier: GPL-3.0-only

//! The real picture beside each option of the picture: what the player had, and what he would get.
//!
//! The engine draws it with everything that draws the game, and with the value itself. While the settings are open the camera of
//! the scene draws into a picture as large as its place on the page, so each pixel of it is a pixel of the screen. The menus
//! get a camera of their own meanwhile. So there is never more than one picture of the world in a frame.
//!
//! The picture with the value from before is drawn until everything of it is there, and is kept. From then on the one with the new
//! value is drawn. In a game that is the world around the player, which stands still behind the pause. Without a game it is
//! [`landing`], a small made-up place, seen as [`views`] says for each option.
//!
//! [`PreviewPlugins`] is this crate's one plugin group. It comes after those of the backend, of its plants and its particles, and of
//! the menus.

#![forbid(unsafe_code)]

mod cost;
mod landing;
mod show;
pub mod views;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder};

pub use show::{MeasuredFor, PreviewSystems, SWING_FRAMES, Swing};

/// Draws the preview while the settings are open.
#[derive(Debug, Clone, Copy, Default)]
pub struct PreviewPlugin;

impl Plugin for PreviewPlugin {
    fn build(&self, app: &mut App) {
        cost::add(app);
        show::add(app);
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct PreviewPlugins;

impl PluginGroup for PreviewPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(PreviewPlugin)
    }
}
