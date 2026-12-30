// SPDX-License-Identifier: GPL-3.0-only

//! What is seen through is mixed by its numbers.
//!
//! A picture has light, and the graphics card mixes what is in it. A tenth of white over black is a tenth of the light then, and a
//! screen shows that with a number of 0.35 and not of 0.1. So thin smoke would be thick, and every layer of it more so. `[hypothesis]`:
//! the games mix the numbers.
//!
//! So the picture has numbers while such things are drawn: one pass turns it before them and one after. That is right for any number
//! of layers, and nothing has to be known of what is behind. A picture in which nothing is seen through has neither pass.
//!
//! **Which cameras.** Those with [`Hdr`](bevy::camera::Hdr) and without several samples for a pixel. With the others light is mixed as
//! before. The camera of the scene has it in every place, because [`add`] asks for it: a place without colours of its own needs nothing
//! else that is brighter than white, and smoke and beams of light were far too strong there.
//!
//! **What a material does.** It calls [`draw`] in its `specialize`, and its shader gives its colour through `mixed` or `added`. What
//! is drawn before the first pass, such as water that bends what is behind it, does neither.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::App;
use bevy::asset::{AssetServer, embedded_asset, load_embedded_asset};
use bevy::camera::MainPassResolutionOverride;
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::core_3d::{Transparent3d, main_transparent_pass_3d};
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::pbr::{MeshPipelineKey, main_transmissive_pass_3d};
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::render_phase::{SortedRenderPhase, ViewSortedRenderPhases};
use bevy::render::render_resource::binding_types::texture_2d;
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, FragmentState, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages,
    TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::texture::{CachedTexture, TextureCache};
use bevy::render::view::{ExtractedView, Msaa, RetainedViewEntity, ViewTarget};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::load_shader_library;
use std::collections::HashMap;

use crate::CameraNeeds;
use crate::own_light::reads_the_mark;

/// The names under which the two passes are timed, in their order.
pub const PASSES: [&str; 2] = ["to_numbers", "to_light_again"];

/// The picture of a camera with `Hdr`.
const FORMAT: TextureFormat = TextureFormat::Rgba16Float;
/// The numbers of the picture before the first pass. They can be more than 1 where the sky is brighter than white, and what
/// shines by itself is told apart from them by how much it differs from them.
const FORMAT_BEFORE: TextureFormat = TextureFormat::Rgba16Float;

/// The pass that gives the picture its light back. What draws into the picture after everything that is seen through comes after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IsLightAgain;

/// Adds the two passes and the shader for the materials, and asks for the camera that they need.
pub fn add(app: &mut App) {
    app.world_mut()
        .get_resource_or_init::<CameraNeeds>()
        .brighter_than_white = true;
    load_shader_library!(app, "mixture.wesl");
    load_shader_library!(app, "soft.wesl");
    embedded_asset!(app, "turn.wesl");
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    let to_light = turn::<false>.in_set(IsLightAgain);
    render
        .init_resource::<Waits>()
        .add_systems(RenderStartup, prepare)
        .add_systems(Render, equip.in_set(RenderSystems::PrepareResources))
        .add_systems(
            Core3d,
            (
                turn::<true>
                    .after(main_transmissive_pass_3d)
                    .before(main_transparent_pass_3d),
                to_light.after(main_transparent_pass_3d),
            )
                .in_set(Core3dSystems::MainPass),
        );
}

/// Has a material that one sees through give numbers to a picture that has numbers.
pub fn draw(descriptor: &mut RenderPipelineDescriptor, key: MeshPipelineKey) {
    let blend = key.intersection(MeshPipelineKey::BLEND_RESERVED_BITS);
    let is_mixed = [
        MeshPipelineKey::BLEND_ALPHA,
        MeshPipelineKey::BLEND_PREMULTIPLIED_ALPHA,
        MeshPipelineKey::BLEND_MULTIPLY,
    ]
    .contains(&blend);
    if !is_mixed || descriptor.multisample.count != 1 {
        return;
    }
    if let Some(fragment) = &mut descriptor.fragment {
        let mut mixtures = fragment.targets.iter().flatten().filter_map(|t| t.blend);
        debug_assert!(
            !mixtures.any(|mixture| reads_the_mark(&mixture)),
            "a material asks for the alpha of the picture, and that is the mark of what shines by itself"
        );
        let mut targets = fragment.targets.iter().flatten();
        if targets.any(|target| target.format == FORMAT) {
            fragment.shader_defs.push("BY_NUMBERS".into());
        }
    }
}

/// What the passes are made of: the one to numbers and the one to light. Each reads one picture more than the one before it.
#[derive(Resource)]
// state: presentation
struct Turns {
    layouts: [BindGroupLayoutDescriptor; 2],
    pipelines: [CachedRenderPipelineId; 2],
}

/// The numbers of the picture of a camera before the first pass.
#[derive(Component)]
// state: presentation
struct Before(CachedTexture);

fn prepare(
    mut commands: Commands<'_, '_>,
    whole: Res<'_, FullscreenShader>,
    cache: Res<'_, PipelineCache>,
    assets: Res<'_, AssetServer>,
) {
    let picture = || texture_2d(TextureSampleType::Float { filterable: false });
    let of = |name, entries: &[_]| BindGroupLayoutDescriptor::new(name, entries);
    let one = BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (picture(),));
    let two = BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (picture(), picture()));
    let layouts = [of(PASSES[0], &one), of(PASSES[1], &two)];
    let targets = [&[FORMAT, FORMAT_BEFORE][..], &[FORMAT]];
    let pipeline = |number: usize| {
        let targets = targets[number].iter().map(|format| {
            Some(ColorTargetState {
                format: *format,
                blend: None,
                write_mask: ColorWrites::ALL,
            })
        });
        cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(PASSES[number].into()),
            layout: vec![layouts[number].clone()],
            vertex: whole.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: load_embedded_asset!(&*assets, "turn.wesl"),
                entry_point: Some(PASSES[number].into()),
                targets: targets.collect(),
                ..FragmentState::default()
            }),
            ..RenderPipelineDescriptor::default()
        })
    };
    let pipelines = [0, 1].map(pipeline);
    commands.insert_resource(Turns { layouts, pipelines });
}

/// Whether the picture of a camera has numbers while something is drawn that is seen through.
fn has_numbers(target: &ViewTarget, samples: Msaa) -> bool {
    samples == Msaa::Off && target.main_texture_format() == FORMAT
}

/// Gives each camera the picture for its numbers. It has it also while nothing is seen through, or the first puff of smoke would make
/// a frame late.
fn equip(
    mut commands: Commands<'_, '_>,
    views: Query<'_, '_, (Entity, &ViewTarget, &Msaa), With<ExtractedView>>,
    mut textures: ResMut<'_, TextureCache>,
    device: Res<'_, RenderDevice>,
) {
    for (view, target, samples) in &views {
        if !has_numbers(target, *samples) {
            continue;
        }
        let before = TextureDescriptor {
            label: Some("numbers_before"),
            size: target.main_texture().size(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: FORMAT_BEFORE,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        };
        let before = Before(textures.get(&device, before));
        commands.entity(view).insert(before);
    }
}

/// What is seen through, while it waits for the two passes. The phases of Bevy keep it from one picture to the next.
#[derive(Resource, Default)]
// state: presentation
struct Waits(HashMap<RetainedViewEntity, SortedRenderPhase<Transparent3d>>);

type View<'a> = (
    &'a ExtractedView,
    &'a ViewTarget,
    &'a Msaa,
    Option<&'a Before>,
    Option<&'a MainPassResolutionOverride>,
);

fn turn<const TO_NUMBERS: bool>(
    view: ViewQuery<'_, '_, View<'_>>,
    turns: Res<'_, Turns>,
    cache: Res<'_, PipelineCache>,
    mut phases: ResMut<'_, ViewSortedRenderPhases<Transparent3d>>,
    mut waits: ResMut<'_, Waits>,
    mut context: RenderContext<'_, '_>,
) {
    let (view, target, samples, before, size) = view.into_inner();
    let id = view.retained_view_entity;
    if let Some(waited) = waits.0.remove(&id) {
        phases.insert(id, waited);
        return;
    }
    let is_empty = |phase: &SortedRenderPhase<_>| phase.items.is_empty();
    if phases.get(&id).is_none_or(is_empty) || !has_numbers(target, *samples) {
        return;
    }
    let both = turns.pipelines.map(|id| cache.get_render_pipeline(id));
    let ([Some(to_numbers), Some(to_light)], Some(before)) = (both, before) else {
        // The materials give numbers already, so in the first pictures nothing is drawn that is seen through.
        waits.0.extend(phases.remove(&id).map(|phase| (id, phase)));
        return;
    };
    let before = &before.0.default_view;
    let picture = target.post_process_write();
    let onto = |view| {
        Some(RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })
    };
    let device = context.render_device();
    let [one, two] = &turns.layouts;
    let (pipeline, name, bindings, targets) = if TO_NUMBERS {
        let layout = cache.get_bind_group_layout(one);
        let seen = BindGroupEntries::sequential((picture.source,));
        let bindings = device.create_bind_group(PASSES[0], &layout, &seen);
        let targets = vec![onto(picture.destination), onto(before)];
        (to_numbers, PASSES[0], bindings, targets)
    } else {
        let layout = cache.get_bind_group_layout(two);
        let seen = BindGroupEntries::sequential((picture.source, before));
        let bindings = device.create_bind_group(PASSES[1], &layout, &seen);
        (
            to_light,
            PASSES[1],
            bindings,
            vec![onto(picture.destination)],
        )
    };
    let clock = context.diagnostic_recorder();
    let clock = clock.as_deref();
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some(name),
        color_attachments: &targets,
        ..RenderPassDescriptor::default()
    });
    let span = clock.pass_span(&mut pass, name);
    if let Some(size) = size {
        // The rest of the picture is not drawn when the world is smaller than the window.
        pass.set_scissor_rect(0, 0, size.0.x, size.0.y);
    }
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &bindings, &[]);
    pass.draw(0..3, 0..1);
    span.end(&mut pass);
}
