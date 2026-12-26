// SPDX-License-Identifier: GPL-3.0-only

//! Water, drawn by the graphics card.
//!
//! It is a part of the backend that draws: it reads the water of the [`Scene`](nvengine_render::Scene) and nothing else of
//! the engine. Each level water is one surface. Its colour goes from shallow to deep by how much water is below, so at the
//! shore it is clear and has no edge.
//!
//! [`WaterPlugins`] is this crate's one plugin group. It comes after the plugins that draw and after `SeamPlugins`.

#![forbid(unsafe_code)]

mod numbers;
mod surface;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::pbr::MaterialPlugin;
use bevy::shader::load_shader_library;
use nvengine_wgpu_seam::{CameraNeeds, PartSystems};

/// Draws the water of the scene.
#[derive(Debug, Clone, Copy, Default)]
pub struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "water.wesl");
        bevy::asset::embedded_asset!(app, "surface.wesl");
        app.world_mut().get_resource_or_init::<CameraNeeds>().depths = true;
        app.add_plugins(MaterialPlugin::<surface::SurfaceMaterial>::default())
            .init_resource::<surface::Waters>()
            .add_systems(Update, surface::lay.in_set(PartSystems));
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct WaterPlugins;

impl PluginGroup for WaterPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(WaterPlugin)
    }
}
