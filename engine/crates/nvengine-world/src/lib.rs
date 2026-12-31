// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins place in the world, as entities.
//!
//! Every placed reference of the simulation has an entity with a [`PlacedReference`] and with
//! [`Stands`], which is between the last two places of the reference, and between its last two
//! turns. It has nothing to see of its own.
//!
//! [`Cells`] has the land of the cells, and [`Near`] says which cells and which things are near the camera. [`Portion`]
//! says how much of a new place one frame takes in.
//!
//! [`WorldPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

pub mod axes;
mod camera;
mod cells;
mod near;
mod portion;
mod reference;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use nvengine_loop::Stage;
use nvengine_mirror::{ApplySystems, MirrorPlugin};
use nvengine_settings::declare;

pub use camera::CameraSystems;
pub use cells::Cells;
pub use near::{CELLS_AROUND, CameraSpace, Near, Spot, Things};
pub use portion::{Portion, Taking};
pub use reference::{PlacedReference, ReferenceMirror, Stands};

/// Keeps the [`Cells`] of the game, and declares how far the camera sees. What draws moves [`Near`] to where the camera
/// is, because it knows that.
#[derive(Debug, Clone, Copy, Default)]
pub struct CellsPlugin;

impl Plugin for CellsPlugin {
    fn build(&self, app: &mut App) {
        declare(app, near::defs());
        let camera = CameraSystems.after(Stage::Mirror).before(Stage::Present);
        app.init_resource::<Cells>()
            .init_resource::<CameraSpace>()
            .init_resource::<Near>()
            .init_resource::<Portion>()
            .configure_sets(Update, camera)
            .add_systems(
                Update,
                cells::ask.in_set(Stage::Mirror).before(ApplySystems),
            );
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorldPlugins;

impl PluginGroup for WorldPlugins {
    fn build(self) -> PluginGroupBuilder {
        // One line for each mirror.
        PluginGroupBuilder::start::<Self>()
            .add(MirrorPlugin::<ReferenceMirror>::default())
            .add(CellsPlugin)
    }
}
