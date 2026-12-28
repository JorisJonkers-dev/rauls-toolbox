// SPDX-License-Identifier: GPL-3.0-only

//! The mirror image in several sizes.
//!
//! Many small waves lie in one pixel of water that is far away, and each mirrors another part of the image. To see all of them a
//! pixel would have to look into the image fifty times. In an image of half the size one look sees four pixels of the whole one, so
//! with smaller ones a few looks are enough.

use bevy::app::App;
use bevy::asset::{AssetId, AssetServer, embedded_asset, load_embedded_asset};
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::upscaling::ViewUpscalingPipeline;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::image::Image;
use bevy::math::UVec2;
use bevy::render::extract_component::ExtractComponentPlugin;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::{sampler, texture_2d};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, FilterMode, FragmentState, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler,
    SamplerBindingType, SamplerDescriptor, ShaderStages, TextureFormat, TextureSampleType,
    TextureViewDescriptor,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::texture::GpuImage;
use bevy::render::view::ViewTarget;
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};

use crate::mirror::MirrorCamera;

/// What the image is made of. It keeps colours that are brighter than white.
pub const FORMAT: TextureFormat = TextureFormat::Rgba16Float;

/// In how many sizes an image of this size is there. Each is half as large as the one before, and the smallest is an eighth.
pub fn sizes(size: UVec2) -> u32 {
    (size.min_element().max(1).ilog2() + 1).min(4)
}

/// Adds what the passes need.
pub fn add(app: &mut App) {
    embedded_asset!(app, "soften.wesl");
    app.add_plugins(ExtractComponentPlugin::<MirrorCamera>::default());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .init_resource::<Paper>()
            .add_systems(RenderStartup, prepare)
            .add_systems(
                Render,
                alone
                    .after(RenderSystems::Prepare)
                    .before(RenderSystems::Render),
            );
    }
}

/// The picture that gets the image.
#[derive(Resource, Default)]
// state: presentation
pub struct Paper(pub Option<AssetId<Image>>);

/// How one size is made of the one before.
#[derive(Resource)]
// state: presentation
pub struct Half {
    layout: BindGroupLayoutDescriptor,
    between: Sampler,
    pipeline: CachedRenderPipelineId,
}

fn prepare(
    mut commands: Commands<'_, '_>,
    files: Res<'_, AssetServer>,
    device: Res<'_, RenderDevice>,
    cache: Res<'_, PipelineCache>,
    whole: Res<'_, FullscreenShader>,
) {
    let entries = BindGroupLayoutEntries::sequential(
        ShaderStages::FRAGMENT,
        (
            texture_2d(TextureSampleType::Float { filterable: true }),
            sampler(SamplerBindingType::Filtering),
        ),
    );
    let layout = BindGroupLayoutDescriptor::new("soften", &entries);
    let pipeline = cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("soften".into()),
        layout: vec![layout.clone()],
        vertex: whole.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: load_embedded_asset!(&*files, "soften.wesl"),
            targets: vec![Some(ColorTargetState {
                format: FORMAT,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..FragmentState::default()
        }),
        ..RenderPipelineDescriptor::default()
    });
    let between = device.create_sampler(&SamplerDescriptor {
        label: Some("soften"),
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        ..SamplerDescriptor::default()
    });
    commands.insert_resource(Half {
        layout,
        between,
        pipeline,
    });
}

/// Takes the last pass of the camera away, in which Bevy would put the image on the picture. It can do that in one size only.
fn alone(
    mut commands: Commands<'_, '_>,
    seconds: Query<'_, '_, Entity, (With<MirrorCamera>, With<ViewUpscalingPipeline>)>,
) {
    for second in &seconds {
        commands.entity(second).remove::<ViewUpscalingPipeline>();
    }
}

/// Puts what the second camera has drawn on the picture for the shader, in all sizes.
pub fn soften(
    view: ViewQuery<'_, '_, &ViewTarget>,
    half: Res<'_, Half>,
    paper: Res<'_, Paper>,
    cache: Res<'_, PipelineCache>,
    images: Res<'_, RenderAssets<GpuImage>>,
    mut ctx: RenderContext<'_, '_>,
) {
    let target = view.into_inner();
    let image = paper.0.and_then(|paper| images.get(paper));
    let (Some(image), Some(pipeline)) = (image, cache.get_render_pipeline(half.pipeline)) else {
        return;
    };
    let layout = cache.get_bind_group_layout(&half.layout);
    let mut larger = target.main_texture_view().clone();
    for level in 0..image.texture.mip_level_count() {
        let group = ctx.render_device().create_bind_group(
            "soften",
            &layout,
            &BindGroupEntries::sequential((&larger, &half.between)),
        );
        let smaller = image.texture.create_view(&TextureViewDescriptor {
            base_mip_level: level,
            mip_level_count: Some(1),
            ..TextureViewDescriptor::default()
        });
        {
            let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
                label: Some("soften"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &smaller,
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
        larger = smaller;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_has_no_more_sizes_than_it_can_be_halved() {
        for (size, count) in [([1920, 1080], 4), ([12, 8], 4), ([12, 7], 3), ([2, 1], 1)] {
            assert_eq!(sizes(UVec2::from(size)), count, "{size:?}");
        }
    }
}
