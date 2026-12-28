// SPDX-License-Identifier: GPL-3.0-only

//! What stands beside the world while the player plays: the point in the middle, the line about the thing in front of him,
//! and short notes about what happened.
//!
//! It is the stand-in for the display of the original. When the menu file of the game that has the display is shown, that
//! takes the place of [`draw`], and [`front`] and [`notes`] go on saying what there is.

mod draw;
mod front;
mod let_fall;
mod notes;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use nvengine_actors::WishSystems;
use nvengine_input::declare_actions;
use nvengine_loop::{Stage, follow};
use nvengine_ui_bevy::MenuSystems;

use nvsim_world::rows::reference::ReferenceRow;

use crate::rest::rest;

pub use front::{Front, InFront, USE};
pub use let_fall::LetFallPlugin;
pub use notes::Notes;

/// Finds what is in front of the player, lets him use it, and keeps the notes. It draws nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct FrontPlugin;

impl Plugin for FrontPlugin {
    fn build(&self, app: &mut App) {
        declare_actions(app, [front::action()]);
        follow::<ReferenceRow>(app);
        app.init_resource::<InFront>()
            .init_resource::<front::Usable>()
            .init_resource::<Notes>()
            .add_systems(
                Update,
                (
                    // What the player wants to use comes after where he wants to go.
                    front::use_it.after(WishSystems).before(Stage::Step),
                    (front::keep, front::find, notes::hear, notes::pass)
                        .chain()
                        .after(rest)
                        .before(MenuSystems::Draw)
                        .in_set(Stage::Present),
                ),
            );
    }
}

/// Draws it, with the letters of the menus.
#[derive(Debug, Clone, Copy, Default)]
pub struct DrawBesidePlugin;

impl Plugin for DrawBesidePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            draw::draw.after(MenuSystems::Draw).in_set(Stage::Present),
        );
    }
}

/// What stands beside the world.
#[derive(Debug, Clone, Copy)]
pub struct BesidePlugins {
    /// Whether there is a picture to draw it in.
    pub is_drawn: bool,
}

impl PluginGroup for BesidePlugins {
    fn build(self) -> PluginGroupBuilder {
        let group = PluginGroupBuilder::start::<Self>().add(FrontPlugin);
        if self.is_drawn {
            group.add(DrawBesidePlugin)
        } else {
            group
        }
    }
}
