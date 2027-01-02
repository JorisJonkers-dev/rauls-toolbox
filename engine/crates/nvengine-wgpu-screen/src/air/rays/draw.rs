// SPDX-License-Identifier: GPL-3.0-only

//! The four passes of the god rays on the graphics card.
//!
//! They come after everything that stands in the world and before what an eye or a screen does with the picture, such as its
//! glow. The first three draw small pictures of a quarter of the width and the height, because rays have no fine detail
//! across. Only the last one touches every pixel.

use bevy::app::App;
use bevy::asset::{Handle, embedded_asset, load_embedded_asset};
use bevy::camera::MainPassResolutionOverride;
use bevy::color::LinearRgba;
use bevy::core_pipeline::core_3d::prepare_prepass_textures;
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::core_pipeline::tonemapping::tonemapping;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::QueryItem;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::math::{Mat4, UVec2, Vec2, Vec3, Vec4};
use bevy::post_process::bloom::bloom;
use bevy::post_process::motion_blur::motion_blur;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::{
    sampler, storage_buffer_read_only_sized, texture_2d, texture_depth_2d,
    texture_depth_2d_multisampled, uniform_buffer,
};
use bevy::render::render_resource::{
    AddressMode, BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    CachedRenderPipelineId, ColorTargetState, ColorWrites, Extent3d, FilterMode, FragmentState,
    LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor,
    RenderPipeline, RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor,
    ShaderStages, ShaderType, SpecializedRenderPipeline, SpecializedRenderPipelines, StoreOp,
    TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages,
    TextureView, UniformBuffer, VertexState,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::sync_component::SyncComponent;
use bevy::render::texture::{CachedTexture, TextureCache};
use bevy::render::view::{ExtractedView, ViewTarget};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::Shader;
use nvengine_wgpu_seam::sun::SunAnswer;

use super::{RaysFrom, Seen};

/// The name under which the passes are timed.
pub const PASS: &str = "god_rays";

/// So many pixels of the picture along each side are one of the small pictures. The shader has the same number.
const SMALLER: u32 = 4;

/// What the shader gets. The names are those of `Rays` in `rays.wesl`.
#[derive(Debug, Clone, Copy, Default, ShaderType)]
struct RayNumbers {
    /// How high above the horizon a place of the picture is: right, down, and at the corner on the left above.
    height: Vec4,
    colour: Vec3,
    strength: f32,
    sun: Vec2,
    aspect: f32,
    corner: Vec2,
    size: Vec2,
    to_small: Vec2,
    drawn: Vec2,
}

impl RayNumbers {
    /// The numbers for a picture of which `corner` and `size` are the part that is drawn on, in pixels. The world and its depths
    /// can have fewer pixels than that: `world` in each direction.
    fn of(
        from: &RaysFrom,
        view: &ExtractedView,
        [corner, size, world]: [UVec2; 3],
    ) -> Option<Self> {
        let world_from_view = view.world_from_view.to_matrix();
        let clip_from_world = view.clip_from_view * world_from_view.inverse();
        let size = size.as_vec2();
        let aspect = size.x / size.y;
        let seen = Seen::of(from.direction, clip_from_world, aspect)?;
        Some(Self {
            height: height(view.clip_from_view, world_from_view),
            colour: from.colour,
            strength: from.strength * seen.left,
            sun: seen.at,
            aspect,
            corner: corner.as_vec2(),
            size,
            to_small: size / (small(size) * SMALLER).as_vec2(),
            drawn: world.as_vec2() / size,
        })
    }
}

/// How large a small picture is.
fn small(size: Vec2) -> UVec2 {
    size.as_uvec2()
        .max(UVec2::ONE)
        .map(|side| side.div_ceil(SMALLER))
}

/// How high above the horizon a camera sees a place of the picture: the number of the place to the right, of that down, and
/// the one of the corner. Only its sign has a meaning.
fn height(clip_from_view: Mat4, world_from_view: Mat4) -> Vec4 {
    let up = world_from_view.row(1);
    let right = up.x / clip_from_view.x_axis.x;
    let above = up.y / clip_from_view.y_axis.y;
    Vec4::new(2.0 * right, -2.0 * above, above - right - up.z, 0.0)
}

impl SyncComponent<RenderApp> for RaysFrom {
    type Target = (Self, Ready);
}

impl ExtractComponent<RenderApp> for RaysFrom {
    type QueryData = &'static Self;
    type QueryFilter = ();
    type Out = Self;

    fn extract_component(from: QueryItem<'_, '_, Self::QueryData>) -> Option<Self> {
        Some(*from)
    }
}

/// Everything that one frame needs to draw the rays of a camera.
#[derive(Component)]
// state: presentation
pub struct Ready {
    numbers: UniformBuffer<RayNumbers>,
    /// The sky that is seen, the coarse way to the sun, and the fine one.
    small: [CachedTexture; 3],
    passes: [(Pass, CachedRenderPipelineId); 4],
}

impl Ready {
    fn is_multisampled(&self) -> bool {
        self.passes[0].0
            == Pass::Sky {
                is_multisampled: true,
            }
    }
}

/// The passes, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Pass {
    /// Where the sky is seen, from depths with one value or with several for each pixel.
    Sky {
        is_multisampled: bool,
    },
    Coarse,
    Fine,
    /// Puts the rays on a picture of this format.
    Shine(TextureFormat),
}

/// The part of a pass that does not change.
#[derive(Resource)]
// state: presentation
struct Rays {
    shader: Handle<Shader>,
    smooth: Sampler,
}

impl FromWorld for Rays {
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>();
        let smooth = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..SamplerDescriptor::default()
        });
        Self {
            shader: load_embedded_asset!(world, "rays.wesl"),
            smooth,
        }
    }
}

impl Pass {
    /// What the shader of this pass reads, in the order in which [`draw`] gives it.
    fn layout(self) -> BindGroupLayoutDescriptor {
        let stages = ShaderStages::VERTEX_FRAGMENT;
        let numbers = uniform_buffer::<RayNumbers>(false);
        let picture = || texture_2d(TextureSampleType::Float { filterable: true });
        let smooth = sampler(SamplerBindingType::Filtering);
        let entries = match self {
            Self::Sky {
                is_multisampled: false,
            } => BindGroupLayoutEntries::with_indices(
                stages,
                ((0, numbers), (1, texture_depth_2d())),
            )
            .to_vec(),
            Self::Sky {
                is_multisampled: true,
            } => BindGroupLayoutEntries::with_indices(
                stages,
                ((0, numbers), (2, texture_depth_2d_multisampled())),
            )
            .to_vec(),
            Self::Coarse | Self::Fine => BindGroupLayoutEntries::with_indices(
                stages,
                ((0, numbers), (3, picture()), (4, smooth)),
            )
            .to_vec(),
            Self::Shine(_) => BindGroupLayoutEntries::with_indices(
                stages,
                (
                    (0, numbers),
                    (3, picture()),
                    (4, smooth),
                    (5, picture()),
                    (6, picture()),
                    (7, storage_buffer_read_only_sized(false, None)),
                ),
            )
            .to_vec(),
        };
        BindGroupLayoutDescriptor::new("god rays", &entries)
    }
}

impl SpecializedRenderPipeline for Rays {
    type Key = Pass;

    fn specialize(&self, pass: Pass) -> RenderPipelineDescriptor {
        let (vertex, fragment, format) = match pass {
            Pass::Sky {
                is_multisampled: false,
            } => ("whole", "sky", SKY),
            Pass::Sky {
                is_multisampled: true,
            } => ("whole", "sky_of_samples", SKY),
            Pass::Coarse => ("whole", "coarse", WAY),
            Pass::Fine => ("whole", "fine", WAY),
            Pass::Shine(format) => ("whole_with_share", "shine", format),
        };
        RenderPipelineDescriptor {
            label: Some("god rays".into()),
            layout: vec![pass.layout()],
            vertex: VertexState {
                shader: self.shader.clone(),
                entry_point: Some(vertex.into()),
                ..VertexState::default()
            },
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                entry_point: Some(fragment.into()),
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..FragmentState::default()
            }),
            ..RenderPipelineDescriptor::default()
        }
    }
}

/// The formats of the small pictures: a share, and one that changes slowly from pixel to pixel.
const SKY: TextureFormat = TextureFormat::R8Unorm;
const WAY: TextureFormat = TextureFormat::R16Float;

/// Adds the shader and the passes, when there is something to draw with.
pub fn add(app: &mut App) {
    if app.get_sub_app(RenderApp).is_none() {
        return;
    }
    embedded_asset!(app, "rays.wesl");
    app.add_plugins(ExtractComponentPlugin::<RaysFrom>::default());
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render
        .init_resource::<SpecializedRenderPipelines<Rays>>()
        .add_systems(
            Render,
            prepare
                .in_set(RenderSystems::PrepareResources)
                // It gives the camera its depths by a command. Before it they are those of the last frame, or none.
                .after(prepare_prepass_textures),
        )
        .add_systems(
            Core3d,
            draw.in_set(Core3dSystems::PostProcess)
                // The rays are the light of the scene, so they come before the blur of motion, which smears them.
                .before(bloom)
                .before(motion_blur)
                .before(tonemapping)
                // The place among the passes that write the picture is named in `crate::order`.
                .in_set(crate::order::Slot::Air),
        );
}

type Views<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static RaysFrom,
        &'static ExtractedView,
        &'static ViewTarget,
        Option<&'static ViewPrepassTextures>,
        Option<&'static MainPassResolutionOverride>,
    ),
>;

/// Makes ready what the passes need, or takes it away where there is no ray.
#[allow(clippy::too_many_arguments, reason = "Bevy hands them in one by one")]
fn prepare(
    mut commands: Commands<'_, '_>,
    views: Views<'_, '_>,
    rays: Option<Res<'_, Rays>>,
    mut pipelines: ResMut<'_, SpecializedRenderPipelines<Rays>>,
    cache: Res<'_, PipelineCache>,
    mut textures: ResMut<'_, TextureCache>,
    device: Res<'_, RenderDevice>,
    queue: Res<'_, RenderQueue>,
) {
    let Some(rays) = rays else {
        commands.init_resource::<Rays>();
        return;
    };
    for (entity, from, view, target, prepass, world) in &views {
        let [left, top, width, height] = view.viewport.to_array();
        let (corner, size) = (UVec2::new(left, top), UVec2::new(width, height));
        // It is there from before, while the world is drawn smaller than the picture.
        let world = world.map_or(size, |world| world.0);
        let numbers = RayNumbers::of(from, view, [corner, size, world]);
        let depths = prepass.and_then(|prepass| prepass.depth.as_ref());
        let (Some(numbers), Some(depths)) = (numbers, depths) else {
            commands.entity(entity).remove::<Ready>();
            continue;
        };
        let is_multisampled = depths.texture.texture.sample_count() > 1;
        let mut buffer = UniformBuffer::from(numbers);
        buffer.write_buffer(&device, &queue);
        let small = small(size.as_vec2());
        let texture = |textures: &mut TextureCache, format| {
            let descriptor = TextureDescriptor {
                label: Some("god rays"),
                size: Extent3d {
                    width: small.x,
                    height: small.y,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            };
            textures.get(&device, descriptor)
        };
        let small = [SKY, WAY, WAY].map(|format| texture(&mut textures, format));
        let passes = [
            Pass::Sky { is_multisampled },
            Pass::Coarse,
            Pass::Fine,
            Pass::Shine(target.main_texture_format()),
        ];
        commands.entity(entity).insert(Ready {
            numbers: buffer,
            small,
            passes: passes.map(|pass| (pass, pipelines.specialize(&cache, &rays, pass))),
        });
    }
}

/// Draws the rays of the camera that is drawn now.
fn draw(
    view: ViewQuery<'_, '_, (&Ready, &ViewTarget, &ViewPrepassTextures)>,
    rays: Option<Res<'_, Rays>>,
    sun: Res<'_, SunAnswer>,
    buffers: Res<'_, RenderAssets<GpuShaderBuffer>>,
    cache: Res<'_, PipelineCache>,
    mut context: RenderContext<'_, '_>,
) {
    let (ready, target, prepass) = view.into_inner();
    let pipelines = ready.passes.map(|(_, id)| cache.get_render_pipeline(id));
    let [Some(sky), Some(coarse), Some(fine), Some(shine)] = pipelines else {
        return;
    };
    let (Some(rays), Some(numbers), Some(depths), Some(sun)) = (
        rays,
        ready.numbers.binding(),
        prepass.depth_only_view(),
        buffers.get(sun.0),
    ) else {
        return;
    };
    let recorder = context.diagnostic_recorder();
    let recorder = recorder.as_deref();
    let span = recorder.time_span(context.command_encoder(), PASS);

    let device = context.render_device().clone();
    let layouts = ready
        .passes
        .map(|(pass, _)| cache.get_bind_group_layout(&pass.layout()));
    let [free, way, whole] = ready.small.each_ref().map(|small| &small.default_view);
    let number = if ready.is_multisampled() { 2 } else { 1 };
    let entries = BindGroupEntries::with_indices(((0, numbers.clone()), (number, depths)));
    let group = device.create_bind_group(PASS, &layouts[0], &entries);
    triangle(&mut context, sky, &group, free);

    let ways = [
        (coarse, &layouts[1], free, way),
        (fine, &layouts[2], way, whole),
    ];
    for (pipeline, layout, from, to) in ways {
        let entries =
            BindGroupEntries::with_indices(((0, numbers.clone()), (3, from), (4, &rays.smooth)));
        let group = device.create_bind_group(PASS, layout, &entries);
        triangle(&mut context, pipeline, &group, to);
    }

    let picture = target.post_process_write();
    let entries = BindGroupEntries::with_indices((
        (0, numbers),
        (3, whole),
        (4, &rays.smooth),
        (5, free),
        (6, picture.source),
        (7, sun.buffer.as_entire_buffer_binding()),
    ));
    let group = device.create_bind_group(PASS, &layouts[3], &entries);
    triangle(&mut context, shine, &group, picture.destination);

    span.end(context.command_encoder());
}

/// Draws one triangle over the whole of a picture, of which nothing is kept.
fn triangle(
    context: &mut RenderContext<'_, '_>,
    pipeline: &RenderPipeline,
    group: &BindGroup,
    to: &TextureView,
) {
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some(PASS),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: to,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(LinearRgba::BLACK.into()),
                store: StoreOp::Store,
            },
        })],
        ..RenderPassDescriptor::default()
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, group, &[]);
    pass.draw(0..3, 0..1);
}
