// SPDX-License-Identifier: GPL-3.0-only

//! Water, drawn by the graphics card.
//!
//! It is a part of the backend that draws: it reads the water of the [`Scene`](nvengine_render::Scene) and nothing else of
//! the engine. Each level water is one surface. Its colour goes from shallow to deep by how much water is below, so at the
//! shore it is clear and has no edge. Waves go over it by the time of the scene, and they mirror the sky and the sun.
//! The water that takes most of the picture mirrors all that stands there, because the scene is drawn once more for it.
//! Who is in the water sees its colour and its fog, and the surface from below.
//!
//! [`WaterPlugins`] is this crate's one plugin group. It comes after the plugins that draw, which bring the seam with them.

#![forbid(unsafe_code)]
#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod arrive;
mod below;
mod eye;
mod mirror;
mod noise;
mod numbers;
mod seen;
mod settings;
mod sky;
mod soften;
mod surface;
mod waves;

pub use noise::WavePicture;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, PostUpdate, Update};
use bevy::asset::embedded_asset;
use bevy::camera::CameraUpdateSystems;
use bevy::camera::visibility::VisibilitySystems;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::pbr::collect_gpu_culled_meshes;
use bevy::render::{ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::shader::load_shader_library;
use bevy::transform::TransformSystems;
use nvengine_assets::ConverterPlugin;
use nvengine_wgpu_seam::{CameraNeeds, PartSystems, ReadyMaterialPlugin};

/// Draws the water of the scene.
#[derive(Debug, Clone, Copy, Default)]
pub struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        settings::add(app);
        seen::add(app);
        soften::add(app);
        load_shader_library!(app, "sky.wesl");
        load_shader_library!(app, "water.wesl");
        embedded_asset!(app, "below.wesl");
        embedded_asset!(app, "surface.wesl");
        app.world_mut().get_resource_or_init::<CameraNeeds>().depths = true;
        app.add_plugins(ConverterPlugin::<noise::WaveConverter>::default())
            .add_plugins(ReadyMaterialPlugin::<surface::SurfaceMaterial>::default())
            .add_plugins(ReadyMaterialPlugin::<below::BelowMaterial>::default())
            .init_resource::<sky::SkyBuffer>()
            .init_resource::<mirror::Mirror>()
            .init_resource::<arrive::HasAll>()
            .init_resource::<surface::Waters>()
            .add_systems(
                Update,
                (sky::send, (surface::lay, surface::hide).chain()).in_set(PartSystems),
            )
            .add_systems(
                PostUpdate,
                (
                    // The first camera is where it stays in this frame, and the second one is seen by all that comes after.
                    (
                        (mirror::equip, (mirror::ask, mirror::look).chain()),
                        (mirror::follow, surface::hold),
                    )
                        .chain()
                        .before(CameraUpdateSystems)
                        .before(TransformSystems::Propagate),
                    below::follow.before(VisibilitySystems::VisibilityPropagate),
                    mirror::leave_out.after(VisibilitySystems::CheckVisibility),
                ),
            );
        let has_all = app.world().resource::<arrive::HasAll>().clone();
        if let Some(app) = app.get_sub_app_mut(RenderApp) {
            app.init_resource::<mirror::Draws>()
                .init_resource::<arrive::Arrivals>()
                .insert_resource(has_all)
                .add_systems(ExtractSchedule, mirror::hand_over)
                .add_systems(
                    Render,
                    (
                        arrive::begin.before(collect_gpu_culled_meshes),
                        arrive::arrive.after(collect_gpu_culled_meshes),
                    )
                        .in_set(RenderSystems::PrepareMeshes),
                )
                .add_systems(mirror::MirrorImage, mirror::draw);
        }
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
