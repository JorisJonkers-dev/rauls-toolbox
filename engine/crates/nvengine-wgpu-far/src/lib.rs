// SPDX-License-Identifier: GPL-3.0-only

//! The far land, drawn from the edge of the near cells to the horizon.
//!
//! It is a part of the backend that draws: it reads the blocks, the far trees and what is near of the
//! [`Scene`](nvengine_render::Scene) and nothing else of the engine. Which blocks those are is not its business:
//! `nvengine-places` chooses them and has their files in memory.
//!
//! [`FarPlugins`] is this crate's one plugin group. It comes after the plugins that draw, which bring the seam with them.

#![forbid(unsafe_code)]
#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod blocks;
mod material;
mod near;
mod rim;
mod trees;
mod twins;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::asset::embedded_asset;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::pbr::MaterialPlugin;
use bevy::shader::load_shader_library;
use nvengine_wgpu_seam::PartSystems;

pub use blocks::Blocks;
pub use near::NearGround;
pub use trees::Trees;
pub use twins::NearThings;

/// Draws the far land of the scene.
#[derive(Debug, Clone, Copy, Default)]
pub struct FarPlugin;

impl Plugin for FarPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "look.wesl");
        embedded_asset!(app, "far.wesl");
        embedded_asset!(app, "before.wesl");
        app.add_plugins(MaterialPlugin::<material::FarMaterial>::default())
            .init_resource::<Blocks>()
            .init_resource::<NearGround>()
            .init_resource::<NearThings>()
            .init_resource::<Trees>()
            .add_systems(
                Update,
                (
                    near::follow,
                    twins::follow,
                    blocks::take,
                    blocks::draw,
                    trees::draw,
                )
                    .chain()
                    .in_set(PartSystems),
            );
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct FarPlugins;

impl PluginGroup for FarPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(FarPlugin)
    }
}
