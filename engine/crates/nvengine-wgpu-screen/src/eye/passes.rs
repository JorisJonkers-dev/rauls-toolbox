// SPDX-License-Identifier: GPL-3.0-only

//! The two steps that Bevy does not have in this form: the tones of a film, and the last one, which hides the steps of a
//! screen. Each is one triangle over the whole picture.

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
use bevy::render::RenderApp;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::ExtractComponentPlugin;
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, FragmentState, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages,
    TextureFormat, TextureSampleType, binding_types::texture_2d,
};
use bevy::render::renderer::{RenderContext, ViewQuery};
use bevy::render::view::ViewTarget;

use super::camera::Eye;

/// Under these names the two are timed.
pub const FILM: &str = "film";
pub const DITHER: &str = "dither";

/// The picture as it is until the last step, when a camera keeps what is brighter than white.
const FORMAT: TextureFormat = TextureFormat::Rgba16Float;

/// Adds both to what a camera draws.
pub fn add(app: &mut App) {
    embedded_asset!(app, "film.wesl");
    embedded_asset!(app, "dither.wesl");
    app.add_plugins(ExtractComponentPlugin::<Eye>::default());
    let Some(app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    // Between Bevy's exposure and what is drawn over the finished picture, such as the menus.
    // The places among the passes that write the picture are named in `crate::order`.
    let film = film
        .after(tonemapping)
        // What smooths edges needs the colours that are seen.
        .before(fxaa)
        .before(smaa)
        .before(cas)
        .in_set(crate::order::Slot::Film);
    let dither = dither
        .after(fxaa)
        .after(smaa)
        .after(cas)
        .in_set(crate::order::Slot::Dither);
    let both = (film, dither).chain();
    app.add_systems(Core3d, both.in_set(Core3dSystems::PostProcess));
}

fn film(
    view: ViewQuery<'_, '_, (&Eye, &ViewTarget)>,
    pass: Pass<'_, '_>,
    ctx: RenderContext<'_, '_>,
) {
    let (eye, target) = view.into_inner();
    if eye.filmic {
        pass.draw(FILM, target, ctx);
    }
}

fn dither(
    view: ViewQuery<'_, '_, (&Eye, &ViewTarget)>,
    pass: Pass<'_, '_>,
    ctx: RenderContext<'_, '_>,
) {
    let (eye, target) = view.into_inner();
    if eye.dithers {
        pass.draw(DITHER, target, ctx);
    }
}

/// What a step needs to draw.
#[derive(bevy::ecs::system::SystemParam)]
struct Pass<'w, 's> {
    pipelines: Res<'w, PipelineCache>,
    files: Res<'w, AssetServer>,
    triangle: Res<'w, FullscreenShader>,
    /// How it is drawn, from its first picture on.
    pipeline: Local<'s, Option<CachedRenderPipelineId>>,
}

impl Pass<'_, '_> {
    /// Draws the picture anew with the shader of this name. The first pictures are without it, until the shader is ready.
    fn draw(mut self, name: &'static str, target: &ViewTarget, mut ctx: RenderContext<'_, '_>) {
        // Whoever takes away `Hdr` leaves nothing to round off and nothing to spread.
        if target.main_texture_format() != FORMAT {
            return;
        }
        let picture = texture_2d(TextureSampleType::Float { filterable: false });
        let entries = BindGroupLayoutEntries::single(ShaderStages::FRAGMENT, picture);
        let layout = BindGroupLayoutDescriptor::new(name, &entries);
        let id = *self.pipeline.get_or_insert_with(|| {
            let shader = format!("embedded://nvengine_wgpu_screen/eye/{name}.wesl");
            let colour = ColorTargetState {
                format: FORMAT,
                blend: None,
                write_mask: ColorWrites::ALL,
            };
            self.pipelines
                .queue_render_pipeline(RenderPipelineDescriptor {
                    label: Some(name.into()),
                    layout: vec![layout.clone()],
                    vertex: self.triangle.to_vertex_state(),
                    fragment: Some(FragmentState {
                        shader: self.files.load(shader),
                        targets: vec![Some(colour)],
                        ..FragmentState::default()
                    }),
                    ..RenderPipelineDescriptor::default()
                })
        });
        let Some(pipeline) = self.pipelines.get_render_pipeline(id) else {
            return;
        };
        let write = target.post_process_write();
        let group = ctx.render_device().create_bind_group(
            name,
            &self.pipelines.get_bind_group_layout(&layout),
            &BindGroupEntries::single(write.source),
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
