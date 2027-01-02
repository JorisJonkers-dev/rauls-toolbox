// SPDX-License-Identifier: GPL-3.0-only

//! What the lens does to the picture besides the blur of motion, in two passes at two places.
//!
//! The flares come from what is brighter than white and are drawn before the tone curve, in light, so that a bright
//! spot throws its light before the colours are made fit for a screen. Grain, coloured fringes and dark corners are
//! drawn after the tone curve, on the colours that are seen, and before what smooths edges, so that the edges stay
//! smooth.
//!
//! Each pass names the systems it comes after and before. Two passes that both write the picture without an order
//! between them would read and write the same two textures in an order that Bevy chooses, and the frames would break.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::anti_alias::contrast_adaptive_sharpening::cas;
use bevy::anti_alias::fxaa::fxaa;
use bevy::anti_alias::smaa::smaa;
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
use bevy::render::render_resource::binding_types::{texture_2d, uniform_buffer};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, FragmentState, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages,
    TextureFormat, TextureSampleType, UniformBuffer,
};
use bevy::render::renderer::{RenderContext, RenderQueue, ViewQuery};
use bevy::render::view::ViewTarget;

use super::camera::Lens;
use super::{FLARES_PASS, PASS};

/// The picture while the camera keeps what is brighter than white.
const FORMAT: TextureFormat = TextureFormat::Rgba16Float;

/// Adds both passes to what a camera draws.
pub fn add(app: &mut App) {
    embedded_asset!(app, "lens.wesl");
    embedded_asset!(app, "flares.wesl");
    let Some(app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    // The flares in light, after the glow (two passes that both write the picture need an order, or they would flip
    // its textures in an order that Bevy chooses), and before the tone curve. The places among all the passes that
    // write the picture are named in `crate::order`.
    let flares = draw_flares
        .after(bloom)
        .before(tonemapping)
        .in_set(crate::order::Slot::Flares);
    // Grain, fringes and corners on the colours that are seen, after the tone curve and before what smooths edges.
    let after_tone = draw
        .after(tonemapping)
        .before(fxaa)
        .before(smaa)
        .before(cas)
        .in_set(crate::order::Slot::Lens);
    app.add_systems(
        Core3d,
        (flares, after_tone).in_set(Core3dSystems::PostProcess),
    );
}

/// What a pass needs to draw, from its first picture on.
#[derive(bevy::ecs::system::SystemParam)]
struct Pass<'w, 's> {
    pipelines: Res<'w, PipelineCache>,
    files: Res<'w, AssetServer>,
    triangle: Res<'w, FullscreenShader>,
    queue: Res<'w, RenderQueue>,
    pipeline: Local<'s, Option<CachedRenderPipelineId>>,
}

impl Pass<'_, '_> {
    /// Draws the picture anew with the shader of this name and the numbers of the lens. The first pictures are
    /// without it, until the shader is ready.
    fn draw(
        mut self,
        name: &'static str,
        shader: &'static str,
        lens: &Lens,
        target: &ViewTarget,
        mut ctx: RenderContext<'_, '_>,
    ) {
        // Whoever takes away `Hdr` leaves nothing to work on.
        if target.main_texture_format() != FORMAT {
            return;
        }
        let entries = BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: false }),
                uniform_buffer::<Lens>(false),
            ),
        );
        let layout = BindGroupLayoutDescriptor::new(name, &entries);
        let id = *self.pipeline.get_or_insert_with(|| {
            self.pipelines
                .queue_render_pipeline(RenderPipelineDescriptor {
                    label: Some(name.into()),
                    layout: vec![layout.clone()],
                    vertex: self.triangle.to_vertex_state(),
                    fragment: Some(FragmentState {
                        shader: self.files.load(shader),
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
        let Some(pipeline) = self.pipelines.get_render_pipeline(id) else {
            return;
        };
        let device = ctx.render_device().clone();
        let mut numbers = UniformBuffer::from(*lens);
        numbers.write_buffer(&device, &self.queue);
        let Some(numbers) = numbers.binding() else {
            return;
        };
        let write = target.post_process_write();
        let group = device.create_bind_group(
            name,
            &self.pipelines.get_bind_group_layout(&layout),
            &BindGroupEntries::sequential((write.source, numbers)),
        );
        let clock = ctx.diagnostic_recorder();
        let clock = clock.as_deref();
        let span = clock.time_span(ctx.command_encoder(), name);
        {
            let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
                label: Some(name),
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
}

/// The flares, before the tone curve, in light.
fn draw_flares(
    view: ViewQuery<'_, '_, (&Lens, &ViewTarget)>,
    pass: Pass<'_, '_>,
    ctx: RenderContext<'_, '_>,
) {
    let (lens, target) = view.into_inner();
    if lens.flares > 0.0 {
        pass.draw(
            FLARES_PASS,
            "embedded://nvengine_wgpu_screen/lens/flares.wesl",
            lens,
            target,
            ctx,
        );
    }
}

/// Grain, fringes and corners, after the tone curve.
fn draw(
    view: ViewQuery<'_, '_, (&Lens, &ViewTarget)>,
    pass: Pass<'_, '_>,
    ctx: RenderContext<'_, '_>,
) {
    let (lens, target) = view.into_inner();
    if lens.grain > 0.0 || lens.fringes > 0.0 || lens.corners > 0.0 {
        pass.draw(
            PASS,
            "embedded://nvengine_wgpu_screen/lens/lens.wesl",
            lens,
            target,
            ctx,
        );
    }
}
