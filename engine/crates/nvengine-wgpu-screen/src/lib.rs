// SPDX-License-Identifier: GPL-3.0-only

//! What is added to the picture through the camera: smoother edges, a glow, rays of light and the like.
//!
//! Each package of effects is a folder below `src/` that the build finds. It reads the settings, the scene of the frame and the
//! seam, and nothing else of the engine. There is none yet; the README says what a folder brings.
//!
//! A folder says for each [`Effect`] which passes it draws and what it needs of the camera. From that this crate equips the
//! camera, and tells [`Costs`](nvengine_looks::Costs) how long the graphics card takes. The card writes the times down only
//! when a program asks for them with [`PassTimesPlugin`], because they cost a little in every frame.
//!
//! [`ScreenPlugins`] is this crate's one plugin group. It comes after the plugins of the backend, which mark the camera
//! and bring the seam.

#![forbid(unsafe_code)]

mod camera;
mod measure;
pub mod order;

use bevy::app::{App, Last, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::diagnostic::DiagnosticsPlugin;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use nvengine_looks::Costs;
use nvengine_loop::Stage;
use nvengine_wgpu_seam::{CameraNeeds, PartSystems};

pub use measure::{Ask, Asks, Effect, add_ask, add_folder};

include!(concat!(env!("OUT_DIR"), "/folders.rs"));

/// Adds every folder, gives the camera what they need, and tells [`Costs`](nvengine_looks::Costs) what each of them costs
/// of the times that [`PassTimesPlugin`] makes the card write down.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<DiagnosticsPlugin>() {
            app.add_plugins(DiagnosticsPlugin);
        }
        order::add(app);
        app.init_resource::<Costs>()
            .init_resource::<measure::Folders>()
            .init_resource::<CameraNeeds>()
            .add_systems(
                Update,
                camera::lend.after(Stage::Present).before(PartSystems),
            )
            .add_systems(
                Last,
                (measure::warn_of_the_same_name_twice, measure::measure).chain(),
            );
        for (name, effects) in register(app) {
            add_folder(app, name, effects);
        }
    }
}

/// Makes the graphics card write down the time of every pass in every frame, through the recorder of Bevy. Nothing else
/// measures, and a page that shows the times says `not measured` without it.
///
/// Nothing is written down unless somebody looks: the times cost a little on the card in every frame, also when nobody
/// reads them, and a player who never opens the page of settings should not pay for it. Bevy cannot switch its recorder
/// off and on again while the program runs, so this is asked for before the program starts. A bench or a tool that wants
/// the times adds this plugin; a program of a player does not.
#[derive(Debug, Clone, Copy, Default)]
pub struct PassTimesPlugin;

impl Plugin for PassTimesPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<DiagnosticsPlugin>() {
            app.add_plugins(DiagnosticsPlugin);
        }
        if !app.is_plugin_added::<RenderDiagnosticsPlugin>() {
            app.add_plugins(RenderDiagnosticsPlugin);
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
