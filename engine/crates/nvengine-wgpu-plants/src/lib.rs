// SPDX-License-Identifier: GPL-3.0-only

//! Grass and trees, drawn by the graphics card and moved by the wind.
//!
//! It is a part of the backend that draws: it reads the grass, the trees and the wind of the [`Scene`](nvengine_render::Scene)
//! and nothing else of the engine. All plants of a kind are drawn together. The wind of the weather runs over them in gusts, each
//! blade bends from its root, and grass gets thinner with the distance instead of ending at a line.
//!
//! What stands at a place (`shape.rs`) is apart from where it stands and how it moves (`stand.wesl`), and the wind (`wind.rs` and
//! `wind.wesl`) needs neither of them.
//!
//! [`PlantsPlugins`] is this crate's one plugin group. It comes after the plugins that draw, which bring the seam with them.

#![forbid(unsafe_code)]
#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod field;
mod material;
mod settings;
mod shape;
mod stand;
mod thin;
mod wind;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::asset::embedded_asset;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::pbr::MaterialPlugin;
use bevy::shader::load_shader_library;
use nvengine_wgpu_seam::PartSystems;

pub use field::Field;
pub use settings::{FOLIAGE_QUALITY, GRASS_DENSITY, GRASS_DISTANCE};
pub use wind::Wind;

/// Draws the grass and the trees of the scene.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlantsPlugin;

impl Plugin for PlantsPlugin {
    fn build(&self, app: &mut App) {
        settings::add(app);
        load_shader_library!(app, "wind.wesl");
        load_shader_library!(app, "stand.wesl");
        embedded_asset!(app, "plants.wesl");
        embedded_asset!(app, "before.wesl");
        app.add_plugins(MaterialPlugin::<material::PlantMaterial>::default())
            .init_resource::<Field>()
            .add_systems(
                Update,
                (field::take, field::find, field::lay, field::blow)
                    .chain()
                    .in_set(PartSystems),
            );
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlantsPlugins;

impl PluginGroup for PlantsPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(PlantsPlugin)
    }
}
