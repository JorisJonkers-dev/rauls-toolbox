// SPDX-License-Identifier: GPL-3.0-only

//! The backend that draws, with Bevy's renderer on wgpu.
//!
//! [`WgpuBackend`] takes the [`SceneFrame`](nvengine_render::SceneFrame) of each frame like every
//! other backend, and brings the entities that Bevy draws up to date with it. Those entities are
//! its own: no other crate sees them, or any other part of Bevy's renderer.
//!
//! What it draws is plain: one light from one side, one from all sides, lamps, fog, one camera, and
//! materials with a colour texture. Under a real sky the sun and the moon throw shadows, and a lamp
//! does when it is marked for it. It has no other effects, and smooths no edges.
//!
//! [`WgpuPlugins`] is this crate's one plugin group. Ask [`adapter`] first whether there is anything
//! to draw with.

#![forbid(unsafe_code)]

mod adapter;
mod backend;
mod blocks;
mod draw;
mod figures;
mod flow;
mod ground;
mod grouped;
mod joined;
mod kept;
mod leaving;
mod light;
mod pages;
mod picture;
mod room;
mod shaders;
mod shot;
mod sky;
mod surface;
mod turns;
mod wet;
mod work;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, TaskPoolOptions, TaskPoolPlugin};
use bevy::camera::CameraPlugin;
use bevy::core_pipeline::CorePipelinePlugin;
use bevy::diagnostic::FrameCountPlugin;
use bevy::light::LightPlugin;
use bevy::pbr::PbrPlugin;
use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
use bevy::tasks::available_parallelism;
use bevy::transform::TransformPlugin;
use bevy::window::{ExitCondition, Window, WindowPlugin};
use nvengine_render::Renderer;
use nvengine_wgpu_seam::SeamPlugins;

pub use adapter::adapter;
#[doc(hidden)]
pub use adapter::{request_adapter, with_disabled_features};
pub use backend::WgpuBackend;
#[doc(hidden)]
pub use blocks::renderer_with;
pub use flow::{draw_after_the_game, draw_beside_the_game};
pub use light::{LAMP_SHADOWS, NATURAL_SHADING, SOFT_UNDER_CLOUDS};
pub use picture::Picture;
pub use room::RoomForCommands;
pub use shot::{Shot, Shots, TakesShot};
pub use sky::RAIN_AND_SNOW;
pub use wet::WET_SURFACES;
pub use work::Work;

/// Where the pictures go.
#[derive(Debug, Clone)]
pub enum Target {
    /// To a window that opens when the app starts. What opens it is `WinitPlugin` of Bevy, which the
    /// program adds before this group.
    Window(Box<Window>),
    /// To memory, and there is no window. That is for checks: nothing is drawn until
    /// [`Picture::of`] asks for it, and the picture is drawn after the frame of the game and not beside the next one
    /// ([`draw_beside_the_game`]).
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
        build_with_renderer(self.0, blocks::renderer())
    }
}

/// Builds the same plugin group as [`WgpuPlugins`] but with a renderer made
/// from other settings of the card. Used by drawing tests that simulate a card.
#[doc(hidden)]
#[must_use]
pub fn wgpu_plugins_with_renderer(
    target: Target,
    renderer: bevy::render::RenderPlugin,
) -> PluginGroupBuilder {
    build_with_renderer(target, renderer)
}

fn build_with_renderer(target: Target, renderer: bevy::render::RenderPlugin) -> PluginGroupBuilder {
    let (window, exit_condition) = match &target {
        Target::Window(window) => (Some((**window).clone()), ExitCondition::OnAllClosed),
        Target::Memory { .. } => (None, ExitCondition::DontExit),
    };
    let mut tasks = TaskPoolOptions::default();
    if window.is_none() {
        // A check waits for the shaders, and with some drivers that is most of its time. So every
        // core compiles them.
        tasks.async_compute.max_threads = usize::MAX;
        tasks.async_compute.percent = 1.0;
        // Bevy gives the systems the threads that are left, which would be a single one. They get as many as they have
        // beside a window, so a frame takes as long as it does there.
        tasks.compute.min_threads = available_parallelism().div_ceil(2);
    }
    let has_window = window.is_some();
    let group = PluginGroupBuilder::start::<WgpuPlugins>()
        .add(TaskPoolPlugin {
            task_pool_options: tasks,
        })
        .add(FrameCountPlugin)
        .add(TransformPlugin)
        .add(WindowPlugin {
            primary_window: window,
            exit_condition,
            ..WindowPlugin::default()
        })
        .add(renderer)
        // Takes the drawing out of the app at the very end, so every other plugin finds it.
        .add(PipelinedRenderingPlugin)
        .add(CameraPlugin)
        .add(LightPlugin)
        .add(CorePipelinePlugin)
        .add(PbrPlugin::default())
        .add_group(SeamPlugins)
        .add(BackendPlugin(target));
    if has_window {
        group
    } else {
        // A picture is of the frame that was just played. Whoever measures frames switches it on.
        group.disable::<PipelinedRenderingPlugin>()
    }
}

/// Switches the backend on.
struct BackendPlugin(Target);

impl Plugin for BackendPlugin {
    fn build(&self, app: &mut App) {
        let backend = WgpuBackend::default();
        pages::add(app);
        surface::add(app);
        draw::add(app, &backend);
        draw::add_view(app);
        light::add(app, &backend);
        light::add_sun(app);
        figures::add(app, &backend);
        sky::add(app, &backend);
        wet::add(app, &backend);
        ground::add(app, &backend);
        shot::add(app);
        flow::add(app);
        grouped::add(app);
        leaving::add(app);
        turns::add(app);
        shaders::add(app);
        room::add(app);
        if let Target::Memory { width, height } = self.0 {
            picture::add(app, width, height);
            // The frames cannot be handed over faster than the card draws, so their memory cannot pile up.
            flow::keep_the_card_near(app);
        }
        app.init_resource::<Renderer>();
        app.world_mut()
            .resource_mut::<Renderer>()
            .switch_to(backend);
    }

    fn finish(&self, app: &mut App) {
        light::ask_the_card(app);
        draw::ask_the_card(app);
        joined::add(app);
        kept::add(app);
        flow::draw_on_one_thread(app);
    }
}
