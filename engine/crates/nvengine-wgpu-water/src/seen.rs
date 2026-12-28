// SPDX-License-Identifier: GPL-3.0-only

//! Which water is really seen, and not hidden by a house or a hill.
//!
//! Before the surface of the water is drawn, the graphics card lays its sheets over the picture. In each pixel where nothing stands
//! before them it does two things. It counts the pixel for its water, and the count comes back to the processor two or three frames
//! later: [`Seen`]. And when the water bends what lies in it, it copies the pixel, because the surface looks up there what is behind
//! it. So nothing is copied that no water shows.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use bevy::app::App;
use bevy::asset::{AssetServer, Handle, embedded_asset, load_embedded_asset};
use bevy::camera::{MainPassResolutionOverride, Viewport};
use bevy::color::LinearRgba;
use bevy::core_pipeline::core_3d::main_opaque_pass_3d;
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::image::ToExtents;
use bevy::math::{Quat, Rect};
use bevy::pbr::{ViewTransmissionTexture, main_transmissive_pass_3d};
use bevy::render::camera::ExtractedCamera;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_resource::binding_types::{
    storage_buffer_read_only_sized, storage_buffer_sized, texture_2d, texture_depth_2d,
    texture_depth_2d_multisampled, uniform_buffer,
};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, Buffer, BufferDescriptor,
    BufferUsages, CachedRenderPipelineId, ColorTargetState, ColorWrites, FilterMode, FragmentState,
    LoadOp, MapMode, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor,
    RenderPipelineDescriptor, SamplerDescriptor, ShaderStages, SpecializedRenderPipeline,
    SpecializedRenderPipelines, StoreOp, TextureDescriptor, TextureDimension, TextureFormat,
    TextureSampleType, TextureUsages, VertexState,
};
use bevy::render::renderer::{
    RenderContext, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue, ViewQuery,
};
use bevy::render::texture::TextureCache;
use bevy::render::view::{
    ExtractedView, Msaa, ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms,
};
use bevy::render::{
    Extract, ExtractSchedule, GpuResourceAppExt, Render, RenderApp, RenderStartup, RenderSystems,
};
use bevy::shader::Shader;

use crate::eye::Water;

/// Under this name the time of it is found.
pub const TIMED: &str = "water_seen";

/// So many waters of different heights are counted. A picture hardly ever has three.
const WATERS: usize = 16;
/// The bytes of their counts.
const BYTES: u64 = 4 * WATERS as u64;
/// The bytes of one sheet: `Sheet` in `seen.wesl`.
const SHEET: usize = 32;

/// The mark of the camera whose water is counted, and whether it is copied too.
#[derive(Component, ExtractComponent, Debug, Clone, Copy, PartialEq, Eq)]
#[extract_app(RenderApp)]
// state: presentation
pub struct Counts {
    /// Whether the water bends what is behind it.
    pub copies: bool,
}

/// What was asked and what the card said.
#[derive(Resource, Default)]
// state: presentation
pub struct Seen {
    waters: Vec<Water>,
    /// How the camera is turned.
    turned: Quat,
    sheets: Vec<u8>,
    said: Said,
}

/// The newest answer.
type Said = Arc<Mutex<Known>>;

/// What was seen when the camera was turned so.
#[derive(Default)]
struct Known {
    turned: Quat,
    /// The waters that were asked for, and how much of the picture was seen of each.
    waters: Vec<(Water, f32)>,
}

/// An answer counts until the camera has turned by so much, in radians: one degree. It is two or three frames old, and somebody who
/// turns quickly has other water before them by then.
const TURNED: f32 = 0.0175;

impl Seen {
    /// Says which water there is in this frame, with how much of the picture it covers when nothing hides it.
    pub fn ask(
        &mut self,
        waters: Vec<Water>,
        turned: Quat,
        sheets: impl Iterator<Item = (f32, Rect)>,
    ) {
        self.sheets.clear();
        for (height, area) in sheets {
            let of = waters.iter().take(WATERS);
            let of = of.enumerate().find(|(_, water)| water.is_as_high(height));
            let Some((of, _)) = of.and_then(|(of, water)| Some((u32::try_from(of).ok()?, water)))
            else {
                continue;
            };
            let Rect { min, max } = area;
            for number in [min.x, min.y, max.x, max.y, height] {
                self.sheets.extend(number.to_le_bytes());
            }
            self.sheets.extend(of.to_le_bytes());
            self.sheets.extend([0; 8]);
        }
        self.waters = waters;
        self.turned = turned;
    }

    /// The waters of this frame, each with how much of the picture it covers as far as is known.
    pub fn waters(&self) -> impl Iterator<Item = Water> {
        let waters = self.waters.iter();
        waters.map(|water| Water {
            share: self.share(*water),
            ..*water
        })
    }

    fn share(&self, water: Water) -> f32 {
        let known = self.known(water.height);
        known.map_or(water.share, |seen| seen.min(water.share))
    }

    /// What the card has said of the water of this height. There is no answer for water that was not in the picture then, and none
    /// for somebody who turns quickly.
    pub fn known(&self, height: f32) -> Option<f32> {
        let said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let asked = |(then, _): &&(Water, f32)| then.is_as_high(height) && then.share > 0.0;
        let is_old = said.turned.angle_between(self.turned) > TURNED;
        let known = said.waters.iter().filter(|_| !is_old).find(asked);
        known.map(|(_, seen)| *seen)
    }
}

/// Adds it to what the camera draws.
pub fn add(app: &mut App) {
    embedded_asset!(app, "seen.wesl");
    app.init_resource::<Seen>()
        .add_plugins(ExtractComponentPlugin::<Counts>::default());
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render
        .init_resource::<Asked>()
        .init_gpu_resource::<SpecializedRenderPipelines<Pass>>()
        .add_systems(RenderStartup, prepare)
        .add_systems(ExtractSchedule, hand_over)
        .add_systems(Render, make_room.in_set(RenderSystems::PrepareResources))
        .add_systems(
            Core3d,
            draw.after(main_opaque_pass_3d)
                .before(main_transmissive_pass_3d)
                .in_set(Core3dSystems::MainPass),
        )
        .add_systems(RenderGraph, reads.in_set(RenderGraphSystems::Finish));
}

/// The same in the render world, with what is on its way back.
#[derive(Resource, Default)]
// state: presentation
struct Asked {
    waters: Vec<Water>,
    turned: Quat,
    sheets: Vec<u8>,
    said: Said,
    /// Where the card finds the sheets, and where it counts.
    laid: Option<Buffer>,
    counted: Option<Buffer>,
    now: Option<Answer>,
    waits: VecDeque<Answer>,
    free: Vec<Buffer>,
}

/// One answer on its way.
struct Answer {
    waters: Vec<Water>,
    turned: Quat,
    pixels: f32,
    read: Buffer,
    is_there: Arc<AtomicBool>,
}

fn hand_over(seen: Extract<'_, '_, Res<'_, Seen>>, mut asked: ResMut<'_, Asked>) {
    asked.waters.clone_from(&seen.waters);
    asked.turned = seen.turned;
    asked.sheets.clone_from(&seen.sheets);
    if !Arc::ptr_eq(&asked.said, &seen.said) {
        asked.said = Arc::clone(&seen.said);
    }
}

/// How the sheets are laid.
#[derive(Resource)]
// state: presentation
struct Pass {
    shader: Handle<Shader>,
}

fn prepare(mut commands: Commands<'_, '_>, files: Res<'_, AssetServer>) {
    commands.insert_resource(Pass {
        shader: load_embedded_asset!(&*files, "seen.wesl"),
    });
}

/// What needs a pipeline of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Way {
    copies: bool,
    is_multisampled: bool,
    format: TextureFormat,
}

impl Way {
    fn layout(self) -> BindGroupLayoutDescriptor {
        let sheets = storage_buffer_read_only_sized(false, None);
        let depths = if self.is_multisampled {
            texture_depth_2d_multisampled()
        } else {
            texture_depth_2d()
        };
        let entries = BindGroupLayoutEntries::sequential(
            ShaderStages::VERTEX_FRAGMENT,
            (
                uniform_buffer::<ViewUniform>(true),
                sheets,
                storage_buffer_sized(false, None).visibility(ShaderStages::FRAGMENT),
                depths,
                texture_2d(TextureSampleType::Float { filterable: false }),
            ),
        );
        BindGroupLayoutDescriptor::new(TIMED, &entries)
    }
}

impl SpecializedRenderPipeline for Pass {
    type Key = Way;

    fn specialize(&self, way: Way) -> RenderPipelineDescriptor {
        let defs = if way.is_multisampled {
            vec!["MULTISAMPLED".into()]
        } else {
            Vec::new()
        };
        RenderPipelineDescriptor {
            label: Some(TIMED.into()),
            layout: vec![way.layout()],
            vertex: VertexState {
                shader: self.shader.clone(),
                shader_defs: defs.clone(),
                ..VertexState::default()
            },
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs: defs,
                targets: vec![Some(ColorTargetState {
                    format: way.format,
                    blend: None,
                    write_mask: if way.copies {
                        ColorWrites::ALL
                    } else {
                        ColorWrites::empty()
                    },
                })],
                ..FragmentState::default()
            }),
            ..RenderPipelineDescriptor::default()
        }
    }
}

/// The camera whose water is counted.
type Counting<'a> = (
    Entity,
    &'a Counts,
    &'a ExtractedCamera,
    &'a ExtractedView,
    &'a Msaa,
);

/// Gets the copy of the picture and the buffers ready.
fn make_room(
    mut commands: Commands<'_, '_>,
    mut asked: ResMut<'_, Asked>,
    mut textures: ResMut<'_, TextureCache>,
    mut pipelines: ResMut<'_, SpecializedRenderPipelines<Pass>>,
    (device, queue, cache): (
        Res<'_, RenderDevice>,
        Res<'_, RenderQueue>,
        Res<'_, PipelineCache>,
    ),
    pass: Res<'_, Pass>,
    cameras: Query<'_, '_, Counting<'_>>,
) {
    let asked = &mut *asked;
    if asked.sheets.is_empty() {
        return;
    }
    for (camera, counts, target, view, samples) in &cameras {
        let Some(size) = target.physical_target_size else {
            continue;
        };
        let way = Way {
            copies: counts.copies,
            is_multisampled: samples.samples() > 1,
            format: view.target_format,
        };
        let pipeline = pipelines.specialize(&cache, &pass, way);
        commands.entity(camera).insert(Ready { way, pipeline });
        if !counts.copies {
            continue;
        }
        let copy = TextureDescriptor {
            label: Some("behind the water"),
            size: size.to_extents(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: view.target_format,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::COPY_DST,
            view_formats: &[],
        };
        let copy = textures.get(&device, copy);
        commands.entity(camera).insert(ViewTransmissionTexture {
            texture: copy.texture,
            view: copy.default_view,
            sampler: device.create_sampler(&SamplerDescriptor {
                label: Some("behind the water"),
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                ..SamplerDescriptor::default()
            }),
        });
    }
    let length = asked.sheets.len() as u64;
    let laid = asked.laid.take().filter(|laid| laid.size() >= length);
    let laid = laid.unwrap_or_else(|| {
        device.create_buffer(&BufferDescriptor {
            label: Some("sheets of water"),
            size: length.next_power_of_two(),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    });
    queue.write_buffer(&laid, 0, &asked.sheets);
    asked.laid = Some(laid);
    asked.counted.get_or_insert_with(|| {
        device.create_buffer(&BufferDescriptor {
            label: Some("pixels of water"),
            size: BYTES,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    });
}

/// How the sheets are laid for a camera.
#[derive(Component)]
// state: presentation
struct Ready {
    way: Way,
    pipeline: CachedRenderPipelineId,
}

/// The camera with all that the pass reads.
type Drawing<'a> = (
    &'a Ready,
    &'a ExtractedCamera,
    &'a ViewTarget,
    &'a ViewUniformOffset,
    Option<&'a MainPassResolutionOverride>,
    Option<&'a ViewPrepassTextures>,
    Option<&'a ViewTransmissionTexture>,
);

fn draw(
    view: ViewQuery<'_, '_, Drawing<'_>, With<Counts>>,
    uniforms: Res<'_, ViewUniforms>,
    cache: Res<'_, PipelineCache>,
    mut asked: ResMut<'_, Asked>,
    mut ctx: RenderContext<'_, '_>,
) {
    let (ready, camera, target, offset, smaller, depths, copy) = view.into_inner();
    let asked = &mut *asked;
    if asked.sheets.is_empty() {
        return;
    }
    let depths = depths.and_then(ViewPrepassTextures::depth_only_view);
    let pipeline = cache.get_render_pipeline(ready.pipeline);
    let copy = copy.filter(|_| ready.way.copies);
    let (Some(depths), Some(pipeline), Some(laid), Some(counted), Some(uniforms)) = (
        depths,
        pipeline,
        &asked.laid,
        &asked.counted,
        uniforms.uniforms.binding(),
    ) else {
        // Until all is there, the whole picture is copied.
        if let (Some(copy), Some(size)) = (copy, camera.physical_target_size) {
            ctx.command_encoder().copy_texture_to_texture(
                target.main_texture().as_image_copy(),
                copy.texture.as_image_copy(),
                size.to_extents(),
            );
        }
        return;
    };
    let viewport = Viewport::from_viewport_and_override(camera.viewport.as_ref(), smaller);
    // Without a copy nothing is written to the picture, but a pass has to have one.
    let (paper, picture) = copy.map_or(
        (target.main_texture_view(), target.main_texture_other_view()),
        |copy| (&copy.view, target.main_texture_view()),
    );
    let load = if copy.is_some() {
        LoadOp::Clear(LinearRgba::BLACK.into())
    } else {
        LoadOp::Load
    };
    let group = ctx.render_device().create_bind_group(
        TIMED,
        &cache.get_bind_group_layout(&ready.way.layout()),
        &BindGroupEntries::sequential((
            uniforms,
            laid.as_entire_binding(),
            counted.as_entire_binding(),
            depths,
            picture,
        )),
    );
    let read = asked.free.pop().unwrap_or_else(|| {
        ctx.render_device().create_buffer(&BufferDescriptor {
            label: Some("pixels of water to read"),
            size: BYTES,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        })
    });
    let clock = ctx.diagnostic_recorder();
    let clock = clock.as_deref();
    let span = clock.time_span(ctx.command_encoder(), TIMED);
    ctx.command_encoder().clear_buffer(counted, 0, None);
    {
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some(TIMED),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: paper,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load,
                    store: StoreOp::Store,
                },
            })],
            ..RenderPassDescriptor::default()
        });
        if let Some(viewport) = &viewport {
            pass.set_camera_viewport(viewport);
        }
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[offset.offset]);
        let sheets = u32::try_from(asked.sheets.len() / SHEET).unwrap_or_default();
        pass.draw(0..6, 0..sheets);
    }
    ctx.command_encoder()
        .copy_buffer_to_buffer(counted, 0, &read, 0, BYTES);
    span.end(ctx.command_encoder());
    let size = viewport.map(|viewport| viewport.physical_size);
    let size = size.or(camera.physical_viewport_size).unwrap_or_default();
    asked.now = Some(Answer {
        waters: asked.waters.clone(),
        turned: asked.turned,
        pixels: size.as_vec2().element_product().max(1.0),
        read,
        is_there: Arc::default(),
    });
}

/// Fetches the count of this frame, and passes on those that came back.
fn reads(mut asked: ResMut<'_, Asked>) {
    let asked = &mut *asked;
    if let Some(answer) = asked.now.take() {
        let is_there = Arc::clone(&answer.is_there);
        answer.read.slice(..).map_async(MapMode::Read, move |_| {
            is_there.store(true, Ordering::Release);
        });
        asked.waits.push_back(answer);
    }
    let came = |answer: &Answer| answer.is_there.load(Ordering::Acquire);
    while asked.waits.front().is_some_and(came) {
        let Some(answer) = asked.waits.pop_front() else {
            break;
        };
        let Ok(bytes) = answer.read.slice(..).get_mapped_range() else {
            // It was lost with the card.
            continue;
        };
        let counts = bytes.as_chunks::<4>().0.iter();
        let counts = counts.map(|count| u32::from_le_bytes(*count));
        #[expect(clippy::cast_precision_loss, reason = "a picture has fewer pixels")]
        let shares = counts.map(|count| (count as f32 / answer.pixels).min(1.0));
        let mut said = asked.said.lock().unwrap_or_else(PoisonError::into_inner);
        said.turned = answer.turned;
        said.waters.clear();
        let waters = answer.waters.iter().copied();
        said.waters.extend(waters.zip(shares));
        drop((said, bytes));
        answer.read.unmap();
        asked.free.push(answer.read);
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec2;

    use super::*;

    const LAKE: Water = Water {
        height: 5.0,
        share: 0.4,
    };

    /// What the card said last, for water that covered so much of the picture then.
    fn said(share: f32, seen: f32) -> Seen {
        let all = Seen::default();
        let then = Water { share, ..LAKE };
        all.said.lock().unwrap().waters = vec![(then, seen)];
        all
    }

    #[test]
    fn water_that_is_hidden_covers_nothing() {
        assert_eq!(said(0.3, 0.0).share(LAKE), 0.0);
        assert_eq!(said(0.3, 0.1).share(LAKE), 0.1);
    }

    /// Whoever turns around sees the water in the next picture, and not when the card has said so.
    #[test]
    fn water_that_comes_into_the_picture_counts_at_once() {
        assert_eq!(Seen::default().share(LAKE), 0.4, "nothing is known");
        assert_eq!(said(0.0, 0.0).share(LAKE), 0.4, "it was not there then");
        let other = Water {
            height: 9.0,
            ..LAKE
        };
        assert_eq!(said(0.3, 0.0).share(other), 0.4, "nobody asked for it");
    }

    #[test]
    fn somebody_who_turns_quickly_sees_all_water() {
        let mut seen = said(0.3, 0.0);
        let turns_by = |degrees: f32| {
            let turned = Quat::from_rotation_y(degrees.to_radians());
            seen.ask(vec![LAKE], turned, std::iter::empty());
            seen.waters().next().unwrap().share
        };
        assert_eq!([0.0, 0.5, 2.0, 90.0].map(turns_by), [0.0, 0.0, 0.4, 0.4]);
    }

    #[test]
    fn a_sheet_has_the_number_of_its_water() {
        let mut seen = Seen::default();
        let waters = vec![
            Water {
                height: 9.0,
                ..LAKE
            },
            LAKE,
        ];
        let area = Rect::from_corners(Vec2::new(1.0, 2.0), Vec2::new(3.0, 4.0));
        seen.ask(
            waters,
            Quat::IDENTITY,
            [(5.001, area), (7.0, area), (9.0, area)].into_iter(),
        );
        let sheets = seen.sheets.as_chunks::<SHEET>().0;
        let words = |sheet: &[u8; SHEET]| {
            let words = sheet.as_chunks::<4>().0;
            let [numbers @ .., of, _, _] = words else {
                panic!("a sheet has eight words");
            };
            let numbers: Vec<_> = numbers
                .iter()
                .map(|word| f32::from_le_bytes(*word))
                .collect();
            (numbers, u32::from_le_bytes(*of))
        };
        let want = |height: f32, of: u32| (vec![1.0, 2.0, 3.0, 4.0, height], of);
        let sheets: Vec<_> = sheets.iter().map(words).collect();
        // No water of 7 metres was asked for.
        assert_eq!(sheets, [want(5.001, 1), want(9.0, 0)]);
    }
}
