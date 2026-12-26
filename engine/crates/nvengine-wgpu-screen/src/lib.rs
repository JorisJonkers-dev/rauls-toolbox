// SPDX-License-Identifier: GPL-3.0-only

//! What is added to the picture through the camera: smoother edges, a glow, rays of light and the like.
//!
//! Each package of effects is a folder below `src/` that the build finds. It reads the settings, the scene of the frame and the
//! seam, and nothing else of the engine. There is none yet; the README says what a folder brings.
//!
//! A folder says for each [`Effect`] which passes it draws and what it needs of the camera. From that this crate equips the
//! camera, and tells [`Costs`](nvengine_looks::Costs) how long the graphics card takes.
//!
//! [`ScreenPlugins`] is this crate's one plugin group. It comes after the plugins of the backend, which mark the camera
//! and bring the seam.

#![forbid(unsafe_code)]

mod camera;
mod measure;

use bevy::app::{App, Last, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::diagnostic::DiagnosticsPlugin;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use nvengine_looks::Costs;
use nvengine_loop::Stage;
use nvengine_wgpu_seam::{CameraNeeds, PartSystems};

pub use measure::{Effect, add_folder};

include!(concat!(env!("OUT_DIR"), "/folders.rs"));

/// Adds every folder, gives the camera what they need, and measures what each of them costs.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<DiagnosticsPlugin>() {
            app.add_plugins(DiagnosticsPlugin);
        }
        if !app.is_plugin_added::<RenderDiagnosticsPlugin>() {
            app.add_plugins(RenderDiagnosticsPlugin);
        }
        app.init_resource::<Costs>()
            .init_resource::<measure::Folders>()
            .init_resource::<CameraNeeds>()
            .add_systems(
                Update,
                camera::lend.after(Stage::Present).before(PartSystems),
            )
            .add_systems(Last, measure::measure);
        for (name, effects) in register(app) {
            add_folder(app, name, effects);
        }
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScreenPlugins;

impl PluginGroup for ScreenPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(ScreenPlugin)
    }
}
