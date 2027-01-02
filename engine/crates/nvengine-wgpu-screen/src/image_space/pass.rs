// SPDX-License-Identifier: GPL-3.0-only

//! The pass that gives the picture the colours of a place: one triangle over all of it.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::App;
use bevy::asset::{AssetServer, embedded_asset};
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::core_pipeline::tonemapping::tonemapping;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res};
use bevy::post_process::bloom::bloom;
use bevy::render::RenderApp;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::ExtractComponentPlugin;
use bevy::render::render_resource::binding_types::{texture_2d, uniform_buffer};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, FragmentState, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages,
    TextureFormat, TextureSampleType, UniformBuffer,
};
use bevy::render::renderer::{RenderContext, RenderQueue, ViewQuery};
use bevy::render::view::ViewTarget;

use super::Colours;

/// The name under which the pass is timed.
pub const PASS: &str = "image_space";

const SHADER: &str = "embedded://nvengine_wgpu_screen/image_space/image_space.wesl";

/// The picture while the camera keeps what is brighter than white.
const FORMAT: TextureFormat = TextureFormat::Rgba16Float;

/// Adds the pass to what a camera draws.
pub fn add(app: &mut App) {
    embedded_asset!(app, "image_space.wesl");
    app.add_plugins(ExtractComponentPlugin::<Colours>::default());
    let Some(app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    // Bevy keeps the name of the system to itself that measures the brightness for the eye. It is added before this one and so it
    // comes first, and then the eye measures the picture without the colours. A test in `drawn.rs` looks at that.
    // The place among the passes that write the picture is named in `crate::order`.
    let pass = draw
        .after(bloom)
        .before(tonemapping)
        .in_set(crate::order::Slot::ImageSpace);
    app.add_systems(Core3d, pass.in_set(Core3dSystems::PostProcess));
}

fn draw(
    view: ViewQuery<'_, '_, (&Colours, &ViewTarget)>,
    pipelines: Res<'_, PipelineCache>,
    files: Res<'_, AssetServer>,
    triangle: Res<'_, FullscreenShader>,
    queue: Res<'_, RenderQueue>,
    mut pipeline: Local<'_, Option<CachedRenderPipelineId>>,
    mut ctx: RenderContext<'_, '_>,
) {
    let (colours, target) = view.into_inner();
    // The camera gets this format in the frame in which the place gets its colours. Whoever takes it away has the picture as
    // it is.
    if target.main_texture_format() != FORMAT {
        return;
    }
    let entries = BindGroupLayoutEntries::sequential(
        ShaderStages::FRAGMENT,
        (
            texture_2d(TextureSampleType::Float { filterable: false }),
            uniform_buffer::<Colours>(false),
        ),
    );
    let layout = BindGroupLayoutDescriptor::new(PASS, &entries);
    let id = *pipeline.get_or_insert_with(|| {
        pipelines.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(PASS.into()),
            layout: vec![layout.clone()],
            vertex: triangle.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: files.load(SHADER),
                targets: vec![Some(ColorTargetState {
                    format: FORMAT,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..FragmentState::default()
            }),
            ..RenderPipelineDescriptor::default()
        })
    });
    let Some(pipeline) = pipelines.get_render_pipeline(id) else {
        return;
    };
    let device = ctx.render_device().clone();
    let mut numbers = UniformBuffer::from(*colours);
    numbers.write_buffer(&device, &queue);
    let Some(numbers) = numbers.binding() else {
        return;
    };
    let write = target.post_process_write();
    let group = device.create_bind_group(
        PASS,
        &pipelines.get_bind_group_layout(&layout),
        &BindGroupEntries::sequential((write.source, numbers)),
    );
    let clock = ctx.diagnostic_recorder();
    let clock = clock.as_deref();
    let span = clock.time_span(ctx.command_encoder(), PASS);
    {
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some(PASS),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: write.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            ..RenderPassDescriptor::default()
        });
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
    span.end(ctx.command_encoder());
}
