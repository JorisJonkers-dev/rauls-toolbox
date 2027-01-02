// SPDX-License-Identifier: GPL-3.0-only

//! The world drawn smaller than the window, and scaled up.
//!
//! Bevy draws the world into a part of the picture when the camera has `MainPassResolutionOverride`, and leaves it there. The pass
//! that makes it as large as the window is here. It comes before everything else that works on the picture, so an effect, a menu
//! and the display never know of it.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::HashMap;

use bevy::app::App;
use bevy::asset::{AssetServer, Handle, embedded_asset, load_embedded_asset};
use bevy::camera::{Camera, MainPassResolutionOverride};
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::math::UVec2;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::render_resource::binding_types::{sampler, texture_2d, uniform_buffer};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, FilterMode, FragmentState, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler,
    SamplerBindingType, SamplerDescriptor, ShaderStages, TextureFormat, TextureSampleType,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::sync_world::RenderEntity;
use bevy::render::view::{
    ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms, prepare_view_targets,
    prepare_view_uniforms,
};
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::Shader;
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{CameraNeeds, SceneCamera};

use crate::Effect;

/// How long each side of the world is, in percent of the window. Shared with the folders that read it.
pub const RENDER_SCALE: SettingKey<i64> = SettingKey::new("graphics.render-scale");

/// The name under which the pass is timed.
const PASS: &str = "render_scale";

/// Adds the setting and the systems.
pub fn add(app: &mut App) -> Effect {
    let about = "Draws the world with fewer pixels and scales it up, so that a slow graphics card shows more pictures in a \
                 second. Menus stay sharp.";
    let def = SettingDef::number(RENDER_SCALE, "Render scale", about, 50..=100, 100);
    declare(app, [def]);
    embedded_asset!(app, "upscale.wesl");
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .add_systems(RenderStartup, prepare)
            .add_systems(ExtractSchedule, ask)
            .add_systems(
                Render,
                shrink
                    .in_set(RenderSystems::PrepareViews)
                    .after(prepare_view_targets)
                    // The shaders are told of the smaller world in the same picture.
                    .before(prepare_view_uniforms),
            )
            .add_systems(
                Core3d,
                scale_up
                    .after(Core3dSystems::MainPass)
                    .before(Core3dSystems::EarlyPostProcess)
                    // The place among the passes that write the picture is named in `crate::order`.
                    .in_set(crate::order::Slot::Scale),
            );
    }
    Effect {
        switch: RENDER_SCALE.name(),
        passes: |settings| (settings.get(RENDER_SCALE) < 100).then_some(&[PASS]),
        needs: CameraNeeds::default(),
    }
}

/// On our camera in the world of the renderer: how large the world has to be drawn when it is smaller than the window.
#[derive(Component, Debug, Clone, Copy)]
// state: presentation
struct Asked(Option<UVec2>);

/// How large the world is with so many percent of a window. It is never nothing.
fn smaller(window: UVec2, percent: u32) -> UVec2 {
    (window * percent + 50).map(|side| (side / 100).max(1))
}

fn ask(
    mut commands: Commands<'_, '_>,
    cameras: Extract<'_, '_, Query<'_, '_, (RenderEntity, &Camera), With<SceneCamera>>>,
    settings: Extract<'_, '_, Res<'_, Settings>>,
) {
    let percent = u32::try_from(settings.get(RENDER_SCALE)).unwrap_or(100);
    for (camera, window) in &cameras {
        let window = window.physical_viewport_size().filter(|_| percent < 100);
        let asked = Asked(window.map(|window| smaller(window, percent)));
        commands.entity(camera).insert(asked);
    }
}

/// What the pass is made of.
#[derive(Resource)]
// state: presentation
struct Upscaler {
    layout: BindGroupLayoutDescriptor,
    bilinear: Sampler,
    shader: Handle<Shader>,
    /// One for each kind of picture: that of an effect with colours brighter than white is another one.
    pipelines: HashMap<TextureFormat, CachedRenderPipelineId>,
}

fn prepare(
    mut commands: Commands<'_, '_>,
    device: Res<'_, RenderDevice>,
    assets: Res<'_, AssetServer>,
) {
    let entries = BindGroupLayoutEntries::sequential(
        ShaderStages::FRAGMENT,
        (
            uniform_buffer::<ViewUniform>(true),
            texture_2d(TextureSampleType::Float { filterable: true }),
            sampler(SamplerBindingType::Filtering),
        ),
    );
    let bilinear = SamplerDescriptor {
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        ..SamplerDescriptor::default()
    };
    commands.insert_resource(Upscaler {
        layout: BindGroupLayoutDescriptor::new(PASS, &entries),
        bilinear: device.create_sampler(&bilinear),
        shader: load_embedded_asset!(&*assets, "upscale.wesl"),
        pipelines: HashMap::new(),
    });
}

impl Upscaler {
    /// Has the graphics card make what it needs for such a picture.
    fn pipeline(
        &self,
        cache: &PipelineCache,
        vertex: &FullscreenShader,
        format: TextureFormat,
    ) -> CachedRenderPipelineId {
        cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(PASS.into()),
            layout: vec![self.layout.clone()],
            vertex: vertex.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..FragmentState::default()
            }),
            ..RenderPipelineDescriptor::default()
        })
    }
}

/// Has the world drawn smaller as soon as it can be scaled up. Until then it is as large as the window, and so it stays when the
/// graphics card refuses the shader.
fn shrink(
    mut commands: Commands<'_, '_>,
    mut upscaler: ResMut<'_, Upscaler>,
    cache: Res<'_, PipelineCache>,
    vertex: Res<'_, FullscreenShader>,
    asked: Query<
        '_,
        '_,
        (
            Entity,
            &ViewTarget,
            &Asked,
            Option<&MainPassResolutionOverride>,
        ),
    >,
) {
    for (camera, target, asked, now) in &asked {
        let wanted = asked.0.filter(|_| {
            let format = target.main_texture_format();
            let known = upscaler.pipelines.get(&format).copied();
            let pipeline = known.unwrap_or_else(|| {
                let new = upscaler.pipeline(&cache, &vertex, format);
                upscaler.pipelines.insert(format, new);
                new
            });
            cache.get_render_pipeline(pipeline).is_some()
        });
        if wanted == now.map(|now| now.0) {
            continue;
        }
        let mut camera = commands.entity(camera);
        match wanted {
            Some(size) => camera.insert(MainPassResolutionOverride(size)),
            None => camera.remove::<MainPassResolutionOverride>(),
        };
    }
}

/// What our camera has while the world is drawn smaller.
type Smaller = (With<Asked>, With<MainPassResolutionOverride>);

fn scale_up(
    view: ViewQuery<'_, '_, (&ViewTarget, &ViewUniformOffset), Smaller>,
    upscaler: Res<'_, Upscaler>,
    cache: Res<'_, PipelineCache>,
    views: Res<'_, ViewUniforms>,
    mut context: RenderContext<'_, '_>,
) {
    let (target, offset) = view.into_inner();
    let pipeline = upscaler.pipelines.get(&target.main_texture_format());
    let (Some(pipeline), Some(views)) = (
        pipeline.and_then(|pipeline| cache.get_render_pipeline(*pipeline)),
        views.uniforms.binding(),
    ) else {
        return;
    };
    let picture = target.post_process_write();
    let bindings = context.render_device().create_bind_group(
        PASS,
        &cache.get_bind_group_layout(&upscaler.layout),
        &BindGroupEntries::sequential((views, picture.source, &upscaler.bilinear)),
    );
    let recorder = context.diagnostic_recorder();
    let recorder = recorder.as_deref();
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some(PASS),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: picture.destination,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })],
        ..RenderPassDescriptor::default()
    });
    let span = recorder.pass_span(&mut pass, PASS);
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &bindings, &[offset.offset]);
    pass.draw(0..3, 0..1);
    span.end(&mut pass);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_world_has_its_share_of_the_window_and_is_never_nothing() {
        for (window, percent, want) in [
            ([1920, 1080], 50, [960, 540]),
            ([1920, 1080], 67, [1286, 724]),
            ([1919, 1079], 99, [1900, 1068]),
            ([1, 1], 50, [1, 1]),
        ] {
            assert_eq!(smaller(window.into(), percent).to_array(), want);
        }
    }
}
