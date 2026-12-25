// SPDX-License-Identifier: GPL-3.0-only

//! The backend that draws, with Bevy's renderer on wgpu.
//!
//! [`WgpuBackend`] takes the [`SceneFrame`](nvengine_render::SceneFrame) of each frame like every
//! other backend, and brings the entities that Bevy draws up to date with it. Those entities are
//! its own: no other crate sees them, or any other part of Bevy's renderer.
//!
//! What it draws is plain: one sun, one light from the whole sky, one camera, and materials with a
//! colour texture. It has no shadows and no effects, and smooths no edges.
//!
//! [`WgpuPlugins`] is this crate's one plugin group. Ask [`adapter`] first whether there is anything
//! to draw with.

#![forbid(unsafe_code)]

mod adapter;
mod backend;
mod draw;
mod picture;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, TaskPoolPlugin};
use bevy::camera::CameraPlugin;
use bevy::core_pipeline::CorePipelinePlugin;
use bevy::diagnostic::FrameCountPlugin;
use bevy::light::LightPlugin;
use bevy::pbr::PbrPlugin;
use bevy::render::RenderPlugin;
use bevy::transform::TransformPlugin;
use bevy::window::{ExitCondition, Window, WindowPlugin};
use nvengine_render::Renderer;

pub use adapter::adapter;
pub use backend::WgpuBackend;
pub use picture::Picture;

/// Where the pictures go.
#[derive(Debug, Clone)]
pub enum Target {
    /// To a window that opens when the app starts. What opens it is `WinitPlugin` of Bevy, which the
    /// program adds before this group.
    Window(Box<Window>),
    /// To the resource [`Picture`], and there is no window. That is for checks: every picture is
    /// copied, which takes time.
    Memory {
        /// Pixels from left to right.
        width: u32,
        /// Pixels from top to bottom.
        height: u32,
    },
}

/// The plugin group of this crate, with the parts of Bevy that draw. It switches [`WgpuBackend`] on.
///
/// `AssetPlugins` of `nvengine-assets` has to be in the app before it. `EnginePlugins` does not list
/// this group, because a program that draws nothing gets no renderer.
#[derive(Debug, Clone)]
pub struct WgpuPlugins(pub Target);

impl PluginGroup for WgpuPlugins {
    fn build(self) -> PluginGroupBuilder {
        let (window, exit_condition) = match &self.0 {
            Target::Window(window) => (Some((**window).clone()), ExitCondition::OnAllClosed),
            Target::Memory { .. } => (None, ExitCondition::DontExit),
        };
        let render = RenderPlugin {
            // A check gets a whole picture, and not one without the things whose shader is not ready.
            synchronous_pipeline_compilation: window.is_none(),
            ..RenderPlugin::default()
        };
        PluginGroupBuilder::start::<Self>()
            .add(TaskPoolPlugin::default())
            .add(FrameCountPlugin)
            .add(TransformPlugin)
            .add(WindowPlugin {
                primary_window: window,
                exit_condition,
                ..WindowPlugin::default()
            })
            .add(render)
            .add(CameraPlugin)
            .add(LightPlugin)
            .add(CorePipelinePlugin)
            .add(PbrPlugin::default())
            .add(BackendPlugin(self.0))
    }
}

/// Switches the backend on.
struct BackendPlugin(Target);

impl Plugin for BackendPlugin {
    fn build(&self, app: &mut App) {
        let backend = WgpuBackend::default();
        draw::add(app, &backend);
        draw::add_view(app);
        if let Target::Memory { width, height } = self.0 {
            picture::add(app, width, height);
        }
        app.init_resource::<Renderer>();
        app.world_mut()
            .resource_mut::<Renderer>()
            .switch_to(backend);
    }
}
