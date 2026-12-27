// SPDX-License-Identifier: GPL-3.0-only

//! The passes of the light in fog on the graphics card.
//!
//! They come after everything that stands in the world, on the pixels that the world is drawn with. So a wall is where its depth
//! is, also when somebody makes the picture larger afterwards.

use bevy::app::App;
use bevy::asset::{Handle, embedded_asset, load_embedded_asset};
use bevy::camera::{Camera3d, MainPassResolutionOverride};
use bevy::color::ColorToComponents;
use bevy::core_pipeline::core_3d::{main_transparent_pass_3d, prepare_core_3d_depth_textures};
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{QueryItem, With};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::math::{Mat4, UVec2};
use bevy::pbr::{ExtractedDirectionalLight, LightEntity, ViewLightEntities, ViewShadowBindings};
use bevy::render::camera::ExtractedCamera;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_resource::binding_types::{
    sampler, storage_buffer_read_only, texture_2d_array, texture_3d, texture_depth_2d,
    texture_depth_2d_multisampled, texture_storage_3d,
};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, BlendComponent,
    BlendFactor, BlendOperation, BlendState, CachedComputePipelineId, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, CompareFunction, ComputePassDescriptor,
    ComputePipelineDescriptor, Extent3d, FilterMode, FragmentState, LoadOp, Operations,
    PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor,
    Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages, SpecializedRenderPipeline,
    SpecializedRenderPipelines, StorageBuffer, StorageTextureAccess, StoreOp, TextureDescriptor,
    TextureDimension, TextureFormat, TextureSampleType, TextureUsages, VertexState,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::sync_component::SyncComponent;
use bevy::render::sync_world::MainEntity;
use bevy::render::texture::{CachedTexture, TextureCache};
use bevy::render::view::{ExtractedView, Msaa, ViewDepthStencilTexture, ViewTarget};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::Shader;
use nvengine_wgpu_seam::mixture::IsLightAgain;

use super::numbers::{CASCADES, Light, Numbers};
use super::{Fineness, LitFog};

/// The name under which the passes are timed.
pub const PASS: &str = "volumetric_lighting";

/// What a cell of the grid holds: the light, and how much the fog hides of what is behind it.
const CELL: TextureFormat = TextureFormat::Rgba16Float;

/// So many cells along each side the shader works out at once.
const TOGETHER: u32 = 8;

impl SyncComponent<RenderApp> for LitFog {
    type Target = (Self, Ready);
}

impl ExtractComponent<RenderApp> for LitFog {
    type QueryData = &'static Self;
    type QueryFilter = ();
    type Out = Self;

    fn extract_component(lit: QueryItem<'_, '_, Self::QueryData>) -> Option<Self> {
        Some(lit.clone())
    }
}

/// Everything that one frame needs to draw the light in the fog of a camera.
#[derive(Component)]
// state: presentation
pub struct Ready {
    numbers: StorageBuffer<Numbers>,
    /// The cells, unless each pixel is worked out by itself.
    grid: Option<CachedTexture>,
    onto: Onto,
    pass: CachedRenderPipelineId,
    /// The part of the picture with the world, in pixels.
    at: UVec2,
    size: UVec2,
}

/// What the light in the fog is put onto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Onto {
    format: TextureFormat,
    is_multisampled: bool,
    /// It comes from the grid, and not from many steps for each pixel.
    has_grid: bool,
}

impl Onto {
    fn layout(self) -> BindGroupLayoutDescriptor {
        let depths = if self.is_multisampled {
            texture_depth_2d_multisampled()
        } else {
            texture_depth_2d()
        };
        let stage = ShaderStages::FRAGMENT;
        let numbers = storage_buffer_read_only::<Numbers>(false);
        let entries = if self.has_grid {
            let cells = texture_3d(TextureSampleType::Float { filterable: true });
            let smooth = sampler(SamplerBindingType::Filtering);
            let shadows = texture_2d_array(TextureSampleType::Depth);
            let compare = sampler(SamplerBindingType::Comparison);
            let entries = (
                (0, numbers),
                (1, shadows),
                (2, compare),
                (4, depths),
                (5, cells),
                (6, smooth),
            );
            BindGroupLayoutEntries::with_indices(stage, entries).to_vec()
        } else {
            let shadows = texture_2d_array(TextureSampleType::Depth);
            let compare = sampler(SamplerBindingType::Comparison);
            let entries = ((0, numbers), (1, shadows), (2, compare), (4, depths));
            BindGroupLayoutEntries::with_indices(stage, entries).to_vec()
        };
        BindGroupLayoutDescriptor::new("light in fog", &entries)
    }
}

/// What the passes of all cameras share.
#[derive(Resource)]
// state: presentation
struct Fog {
    shader: Handle<Shader>,
    fill: CachedComputePipelineId,
    compare: Sampler,
    smooth: Sampler,
}

impl Fog {
    fn fill_layout() -> BindGroupLayoutDescriptor {
        let entries = BindGroupLayoutEntries::with_indices(
            ShaderStages::COMPUTE,
            (
                (0, storage_buffer_read_only::<Numbers>(false)),
                (1, texture_2d_array(TextureSampleType::Depth)),
                (2, sampler(SamplerBindingType::Comparison)),
                (3, texture_storage_3d(CELL, StorageTextureAccess::WriteOnly)),
            ),
        );
        BindGroupLayoutDescriptor::new("grid of fog", &entries)
    }
}

impl FromWorld for Fog {
    fn from_world(world: &mut World) -> Self {
        let shader: Handle<Shader> = load_embedded_asset!(world, "fog.wesl");
        let cache = world.resource::<PipelineCache>();
        let fill = cache.queue_compute_pipeline(ComputePipelineDescriptor {
            label: Some("grid of fog".into()),
            layout: vec![Self::fill_layout()],
            shader: shader.clone(),
            entry_point: Some("fill".into()),
            ..ComputePipelineDescriptor::default()
        });
        let smooth = SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..SamplerDescriptor::default()
        };
        // A map of shadows holds the more the nearer something is to the light.
        let compare = SamplerDescriptor {
            compare: Some(CompareFunction::GreaterEqual),
            ..smooth
        };
        let device = world.resource::<RenderDevice>();
        Self {
            shader,
            fill,
            compare: device.create_sampler(&compare),
            smooth: device.create_sampler(&smooth),
        }
    }
}

impl SpecializedRenderPipeline for Fog {
    type Key = Onto;

    fn specialize(&self, onto: Onto) -> RenderPipelineDescriptor {
        let defs = if onto.is_multisampled {
            vec!["MULTISAMPLED".into()]
        } else {
            vec![]
        };
        let by = |src_factor, dst_factor| BlendComponent {
            src_factor,
            dst_factor,
            operation: BlendOperation::Add,
        };
        let entry_point = if onto.has_grid { "put" } else { "exact" };
        RenderPipelineDescriptor {
            label: Some("light in fog".into()),
            layout: vec![onto.layout()],
            vertex: VertexState {
                shader: self.shader.clone(),
                shader_defs: defs.clone(),
                entry_point: Some("whole".into()),
                ..VertexState::default()
            },
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs: defs,
                entry_point: Some(entry_point.into()),
                targets: vec![Some(ColorTargetState {
                    format: onto.format,
                    blend: Some(BlendState {
                        color: by(BlendFactor::One, BlendFactor::OneMinusSrcAlpha),
                        alpha: by(BlendFactor::Zero, BlendFactor::One),
                    }),
                    write_mask: ColorWrites::ALL,
                })],
                ..FragmentState::default()
            }),
            ..RenderPipelineDescriptor::default()
        }
    }
}

/// Adds the shader and the passes, when there is something to draw with.
pub fn add(app: &mut App) {
    if app.get_sub_app(RenderApp).is_none() {
        return;
    }
    embedded_asset!(app, "fog.wesl");
    app.add_plugins(ExtractComponentPlugin::<LitFog>::default());
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render
        .init_resource::<SpecializedRenderPipelines<Fog>>()
        .add_systems(
            Render,
            (read_depths.before(prepare_core_3d_depth_textures), prepare)
                .in_set(RenderSystems::PrepareResources),
        )
        .add_systems(
            Core3d,
            draw.in_set(Core3dSystems::MainPass)
                .after(main_transparent_pass_3d)
                .after(IsLightAgain),
        );
}

/// The depths of the world are looked at, so they have to be made for that.
fn read_depths(mut cameras: Query<'_, '_, &mut Camera3d, With<LitFog>>) {
    for mut camera in &mut cameras {
        camera.depth_texture_usages.0 |= TextureUsages::TEXTURE_BINDING.bits();
    }
}

type Views<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static LitFog,
        &'static ExtractedView,
        &'static ExtractedCamera,
        &'static ViewTarget,
        &'static ViewLightEntities,
        &'static Msaa,
        Option<&'static MainPassResolutionOverride>,
    ),
>;

/// Gives every camera that sees lit fog what the passes need, and takes it from those that do not. They draw nothing.
#[allow(clippy::too_many_arguments, reason = "Bevy hands them in one by one")]
fn prepare(
    mut commands: Commands<'_, '_>,
    views: Views<'_, '_>,
    lights: Query<'_, '_, (Entity, &MainEntity, &ExtractedDirectionalLight)>,
    maps: Query<'_, '_, &LightEntity>,
    fog: Option<Res<'_, Fog>>,
    mut pipelines: ResMut<'_, SpecializedRenderPipelines<Fog>>,
    cache: Res<'_, PipelineCache>,
    mut textures: ResMut<'_, TextureCache>,
    device: Res<'_, RenderDevice>,
    queue: Res<'_, RenderQueue>,
) {
    if views.is_empty() {
        return;
    }
    let Some(fog) = fog else {
        // Only now, so that nothing is compiled while nobody wants it. The next frame has it.
        commands.init_resource::<Fog>();
        return;
    };
    for (camera, lit, view, extracted, target, own_maps, msaa, world) in &views {
        let [left, top, width, height] = view.viewport.to_array();
        let at = UVec2::new(left, top);
        // The world may be drawn with fewer pixels than the picture has.
        let size = world.map_or(UVec2::new(width, height), |world| world.0);
        let (cells, steps) = match lit.fineness {
            Fineness::Grid(cells) => (Some(cells), 0),
            Fineness::Pixels(steps) => (None, steps),
        };
        let light = lights.iter().find(|(_, main, _)| main.id() == lit.light);
        let light = light.and_then(|(entity, _, light)| {
            // The maps of all lights are in one list, and those of one light follow each other.
            let mut own_maps = own_maps.lights.iter();
            let first_map = own_maps.position(|map| {
                matches!(maps.get(*map), Ok(LightEntity::Directional { light_entity, .. }) if *light_entity == entity)
            });
            as_seen(camera, extracted.exposure * lit.brighter, light, first_map?)
        });
        let numbers =
            light.and_then(|light| Numbers::of(&lit.boxes, view, &light, [at, size], steps));
        let Some(numbers) = numbers else {
            commands.entity(camera).remove::<Ready>();
            continue;
        };
        let mut numbers = StorageBuffer::from(numbers);
        numbers.write_buffer(&device, &queue);
        let grid = cells.map(|[width, height, depth_or_array_layers]| TextureDescriptor {
            label: Some("grid of fog"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D3,
            format: CELL,
            usage: TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let onto = Onto {
            format: target.main_texture_format(),
            is_multisampled: msaa.samples() > 1,
            has_grid: grid.is_some(),
        };
        commands.entity(camera).insert(Ready {
            numbers,
            grid: grid.map(|grid| textures.get(&device, grid)),
            onto,
            pass: pipelines.specialize(&cache, &fog, onto),
            at,
            size,
        });
    }
}

/// The light as this camera has it, or nothing when it has no shadows there. The first of its maps has this number.
fn as_seen(
    camera: Entity,
    brighter: f32,
    light: &ExtractedDirectionalLight,
    first_map: usize,
) -> Option<Light> {
    let mut seen = Light {
        colour: light.color.to_vec3() * light.illuminance * brighter,
        direction: light.transform.back().into(),
        bias: light.shadow_depth_bias,
        cascade_count: 0,
        // Nothing is farther away than one that is not there.
        bounds: [f32::MAX; CASCADES],
        cascades: [Mat4::IDENTITY; CASCADES],
        first_map: u32::try_from(first_map).ok()?,
    };
    let bounds = &light.cascade_shadow_config.bounds;
    let own = light.cascades.get(&camera)?.iter().zip(bounds);
    for (number, (cascade, bound)) in own.enumerate().take(CASCADES) {
        seen.cascades[number] = cascade.clip_from_world;
        seen.bounds[number] = *bound;
        seen.cascade_count += 1;
    }
    (seen.cascade_count > 0).then_some(seen)
}

type Seen<'w> = (
    &'w Ready,
    &'w ViewTarget,
    &'w ViewDepthStencilTexture,
    &'w ViewShadowBindings,
);

fn draw(
    view: ViewQuery<'_, '_, Seen<'static>>,
    fog: Option<Res<'_, Fog>>,
    cache: Res<'_, PipelineCache>,
    mut context: RenderContext<'_, '_>,
) {
    let (ready, target, depths, shadows) = view.into_inner();
    let Some(fog) = fog else { return };
    let (Some(fill), Some(pass), Some(numbers), Some(depths)) = (
        cache.get_compute_pipeline(fog.fill),
        cache.get_render_pipeline(ready.pass),
        ready.numbers.binding(),
        depths.attachment.depth_stencil_views().depth_only_view(),
    ) else {
        // It is there as soon as the shaders are.
        return;
    };
    let shadows = &shadows.directional_light_depth_texture_view;
    let recorder = context.diagnostic_recorder();
    let recorder = recorder.as_deref();
    let span = recorder.time_span(context.command_encoder(), PASS);
    let device = context.render_device().clone();
    let layout = cache.get_bind_group_layout(&ready.onto.layout());
    let group = if let Some(grid) = &ready.grid {
        let cells = &grid.default_view;
        let entries = (
            (0, numbers.clone()),
            (1, shadows),
            (2, &fog.compare),
            (3, cells),
        );
        let entries = BindGroupEntries::with_indices(entries);
        let to_fill = cache.get_bind_group_layout(&Fog::fill_layout());
        let to_fill = device.create_bind_group(PASS, &to_fill, &entries);
        let mut pass = context
            .command_encoder()
            .begin_compute_pass(&ComputePassDescriptor {
                label: Some(PASS),
                timestamp_writes: None,
            });
        pass.set_pipeline(fill);
        pass.set_bind_group(0, &to_fill, &[]);
        let [width, height] = [grid.texture.width(), grid.texture.height()];
        pass.dispatch_workgroups(width.div_ceil(TOGETHER), height.div_ceil(TOGETHER), 1);
        drop(pass);
        let entries = (
            (0, numbers),
            (1, shadows),
            (2, &fog.compare),
            (4, depths),
            (5, cells),
            (6, &fog.smooth),
        );
        device.create_bind_group(PASS, &layout, &BindGroupEntries::with_indices(entries))
    } else {
        let entries = ((0, numbers), (1, shadows), (2, &fog.compare), (4, depths));
        device.create_bind_group(PASS, &layout, &BindGroupEntries::with_indices(entries))
    };
    let onto = RenderPassColorAttachment {
        view: target.main_texture_view(),
        depth_slice: None,
        resolve_target: None,
        ops: Operations {
            load: LoadOp::Load,
            store: StoreOp::Store,
        },
    };
    let mut drawn = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some(PASS),
        color_attachments: &[Some(onto)],
        ..RenderPassDescriptor::default()
    });
    let [at, size] = [ready.at, ready.size].map(UVec2::as_vec2);
    drawn.set_viewport(at.x, at.y, size.x, size.y, 0.0, 1.0);
    drawn.set_render_pipeline(pass);
    drawn.set_bind_group(0, &group, &[]);
    drawn.draw(0..3, 0..1);
    drop(drawn);
    span.end(context.command_encoder());
}
