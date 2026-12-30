// SPDX-License-Identifier: GPL-3.0-only

//! Fire, smoke, steam, sparks and dust, drawn by the graphics card.
//!
//! It is a part of the backend that draws: it reads the emitters of the [`Scene`](nvengine_render::Scene) and nothing else of
//! the engine. Where the particles are is worked out by `nvengine-particles`, on every core. Here each becomes a square that
//! faces the camera. Those that are added to the light and those that are mixed with what is behind them are drawn with one
//! buffer and the same few meshes, so many of one kind are drawn at once. Fog, sun and lamps are those of every other thing.
//!
//! | File | Holds |
//! | --- | --- |
//! | `file.rs` | The systems of a model, and how each gets into the picture |
//! | `batch.rs` | The particles of one system in the world, as the shader reads them |
//! | `draw.rs` | The systems that are seen now, with what they share |
//! | `material.rs`, `particles.wesl` | How they are drawn |
//! | `settings.rs` | Particle density and soft particles |
//!
//! [`ParticlesPlugins`] is this crate's one plugin group. It comes after the plugins that draw, which bring the seam with them.

#![forbid(unsafe_code)]
#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod batch;
mod draw;
mod file;
mod material;
mod settings;

#[cfg(test)]
#[allow(dead_code, reason = "each test uses some of them")]
#[path = "../../nvengine-particles/tests/effects/mod.rs"]
mod effects;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::asset::embedded_asset;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::pbr::MaterialPlugin;
use nvengine_assets::ConverterPlugin;
use nvengine_wgpu_seam::PartSystems;

pub use draw::Drawn;
pub use file::Effects;
pub use settings::{PARTICLE_DENSITY, SOFT_PARTICLES};

/// Draws the particles of the scene.
#[derive(Debug, Clone, Copy, Default)]
pub struct ParticlesPlugin;

impl Plugin for ParticlesPlugin {
    fn build(&self, app: &mut App) {
        settings::add(app);
        embedded_asset!(app, "particles.wesl");
        app.add_plugins(MaterialPlugin::<material::ParticleMaterial>::default())
            .add_plugins(ConverterPlugin::<file::EffectsConverter>::default())
            .init_resource::<Drawn>()
            .init_resource::<draw::Shared>()
            .add_systems(
                Update,
                (draw::follow, draw::equip, draw::draw)
                    .chain()
                    .in_set(PartSystems),
            );
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct ParticlesPlugins;

impl PluginGroup for ParticlesPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(ParticlesPlugin)
    }
}
