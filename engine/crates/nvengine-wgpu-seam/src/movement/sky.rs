// SPDX-License-Identifier: GPL-3.0-only

//! The movement of the pixels on which nothing is but the sky.
//!
//! Bevy has a pass for them. Its shader leaves out the division by the last number of a place in the last picture. When the camera
//! turns by 2 degrees from one picture to the next, that is wrong by up to a sixtieth of the picture, or 30 pixels of 1,920. This
//! gives Bevy's pass a shader of ours, so no pass is added.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::App;
use bevy::asset::{AssetServer, Handle, embedded_asset, load_embedded_asset};
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT;
use bevy::core_pipeline::prepass::{
    BackgroundMotionVectorsPipelineId, NormalPrepass, PreviousViewData, prepass_target_descriptors,
};
use bevy::ecs::query::Has;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::render::render_resource::binding_types::uniform_buffer;
use bevy::render::render_resource::{
    BindGroupLayoutDescriptor, BindGroupLayoutEntries, ColorWrites, CompareFunction,
    DepthBiasState, DepthStencilState, FragmentState, MultisampleState, PipelineCache,
    RenderPipelineDescriptor, ShaderStages, SpecializedRenderPipeline, SpecializedRenderPipelines,
    StencilState,
};
use bevy::render::view::{Msaa, ViewUniform};
use bevy::render::{GpuResourceAppExt, Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::Shader;

/// Adds the shader and the system that gives it to Bevy's pass.
pub fn add(app: &mut App) {
    embedded_asset!(app, "sky.wesl");
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .init_gpu_resource::<SpecializedRenderPipelines<Behind>>()
            .add_systems(RenderStartup, prepare)
            .add_systems(
                Render,
                // Bevy writes its own shader down anew for every picture.
                draw_with_ours
                    .after(RenderSystems::Prepare)
                    .before(RenderSystems::Render),
            );
    }
}

/// What is behind everything.
#[derive(Resource)]
// state: presentation
struct Behind {
    layout: BindGroupLayoutDescriptor,
    whole: FullscreenShader,
    shader: Handle<Shader>,
}

fn prepare(
    mut commands: Commands<'_, '_>,
    whole: Res<'_, FullscreenShader>,
    assets: Res<'_, AssetServer>,
) {
    // Bevy's pass brings these two.
    let entries = BindGroupLayoutEntries::sequential(
        ShaderStages::FRAGMENT,
        (
            uniform_buffer::<ViewUniform>(true),
            uniform_buffer::<PreviousViewData>(true),
        ),
    );
    commands.insert_resource(Behind {
        layout: BindGroupLayoutDescriptor::new("movement_of_the_sky", &entries),
        whole: whole.clone(),
        shader: load_embedded_asset!(&*assets, "sky.wesl"),
    });
}

impl SpecializedRenderPipeline for Behind {
    /// How many samples a pixel has, and whether the normals are drawn in the same pass.
    type Key = (u32, bool);

    fn specialize(&self, (count, has_normals): Self::Key) -> RenderPipelineDescriptor {
        let mut targets = prepass_target_descriptors(has_normals, true, false);
        // The sky has no normal.
        if let Some(Some(normals)) = targets.first_mut() {
            normals.write_mask = ColorWrites::empty();
        }
        RenderPipelineDescriptor {
            label: Some("movement_of_the_sky".into()),
            layout: vec![self.layout.clone()],
            vertex: self.whole.to_vertex_state(),
            // Only where nothing is nearer than nothing.
            depth_stencil: Some(DepthStencilState {
                format: CORE_3D_DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(CompareFunction::GreaterEqual),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState {
                count,
                ..MultisampleState::default()
            },
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                targets,
                ..FragmentState::default()
            }),
            ..RenderPipelineDescriptor::default()
        }
    }
}

type Camera<'a> = (
    &'a Msaa,
    Has<NormalPrepass>,
    &'a mut BackgroundMotionVectorsPipelineId,
);

fn draw_with_ours(
    behind: Res<'_, Behind>,
    cache: Res<'_, PipelineCache>,
    mut pipelines: ResMut<'_, SpecializedRenderPipelines<Behind>>,
    mut cameras: Query<'_, '_, Camera<'_>>,
) {
    for (samples, has_normals, mut pipeline) in &mut cameras {
        pipeline.0 = pipelines.specialize(&cache, &behind, (samples.samples(), has_normals));
    }
}
