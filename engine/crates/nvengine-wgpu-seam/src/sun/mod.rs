// SPDX-License-Identifier: GPL-3.0-only

//! How much of the sun is seen.
//!
//! What the sun does to an eye, such as its glare, is there only as long as the eye sees the sun. Behind a hill there is none. So some
//! places of its disc are looked up in the depths of the picture, before the scene has a colour. Leaves count with their share,
//! because each of them is in the depths. Clouds are not, and who draws the sky knows them.
//!
//! The backend says in [`SunSeen`] where the sun is. The answer stays on the graphics card, in [`SunBuffer`], and a shader reads it
//! with `nvengine_wgpu_seam::sun::seen`. It needs the depths of the camera ([`CameraNeeds::depths`](crate::CameraNeeds)). Without them
//! all of the sun is seen.
//!
//! A number goes to another one in some frames and not at once, so a pole before the sun does not flicker.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, PostUpdate};
use bevy::asset::{
    AssetId, AssetServer, Assets, Handle, RenderAssetUsages, embedded_asset, load_embedded_asset,
};
use bevy::camera::MainPassResolutionOverride;
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{QueryItem, With};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Local, Query, Res};
use bevy::ecs::world::{FromWorld, World};
use bevy::math::{IVec2, IVec4, Mat4, Quat, UVec2, Vec2, Vec3};
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::{
    storage_buffer_sized, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer,
};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedComputePipelineId,
    ComputePassDescriptor, ComputePipelineDescriptor, PipelineCache, ShaderStages, ShaderType,
    UniformBuffer,
};
use bevy::render::renderer::{RenderContext, RenderQueue, ViewQuery};
use bevy::render::storage::{GpuShaderBuffer, ShaderBuffer};
use bevy::render::sync_component::SyncComponent;
use bevy::render::view::ExtractedView;
use bevy::render::{RenderApp, RenderStartup};
use bevy::shader::load_shader_library;
use bevy::time::{Real, Time};

use crate::SceneCamera;

/// The name under which the pass is timed.
pub const PASS: &str = "sun_seen";

/// Half as many places as are looked up. `count.wesl` has the same number.
const HALF: usize = 8;
/// By how much a number changes in a second at the most. A pole that goes past the sun so changes it by a tenth from one frame to the
/// next when there are 60 in a second.
const FASTEST: f32 = 6.0;
/// From one place to the next, in radians. It is the golden angle, with which no two places are on one line from the middle.
const TURN: f32 = 2.399_963;

/// The sun of this frame, as the backend says it.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
// state: presentation
pub struct SunSeen {
    /// The sun, or the moon at night. Without one nothing is looked up.
    pub disc: Option<Disc>,
    /// How much of the glare is left of a sun of which hardly anything is seen. A sun of which nothing is seen has none.
    pub least: f32,
}

/// Claim C53 of `specs/weather/weather-climate-and-day.md`.
impl Default for SunSeen {
    fn default() -> Self {
        Self {
            disc: None,
            least: 0.25,
        }
    }
}

/// A round thing in the sky.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disc {
    /// Where its middle is. The length is 1.
    pub direction: Vec3,
    /// Half of its width, in radians.
    pub radius: f32,
}

/// The answer on the graphics card: how much of the disc is seen, and how much of the glare is left.
#[derive(Resource, Debug, Clone)]
// state: presentation
pub struct SunBuffer(pub Handle<ShaderBuffer>);

impl FromWorld for SunBuffer {
    fn from_world(world: &mut World) -> Self {
        let whole = ShaderBuffer::new(vec![1.0_f32; 2], RenderAssetUsages::RENDER_WORLD);
        Self(world.resource_mut::<Assets<ShaderBuffer>>().add(whole))
    }
}

/// Adds the pass and the piece of shader that reads its answer.
pub(crate) fn add(app: &mut App) {
    load_shader_library!(app, "seen.wesl");
    embedded_asset!(app, "count.wesl");
    app.init_resource::<SunSeen>()
        .init_resource::<SunBuffer>()
        .add_plugins(ExtractComponentPlugin::<Looks>::default())
        .add_systems(PostUpdate, look);
    let answer = app.world().resource::<SunBuffer>().0.id();
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render
        .insert_resource(SunAnswer(answer))
        .add_systems(RenderStartup, prepare)
        .add_systems(
            Core3d,
            count
                .after(Core3dSystems::Prepass)
                .before(Core3dSystems::MainPass),
        );
}

/// The camera of the scene looks for this disc.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: presentation
struct Looks {
    disc: Disc,
    least: f32,
    /// By how much a number changes in this frame at the most.
    most: f32,
}

impl SyncComponent<RenderApp> for Looks {
    type Target = Self;
}

impl ExtractComponent<RenderApp> for Looks {
    type QueryData = &'static Self;
    type QueryFilter = ();
    type Out = Self;

    fn extract_component(looks: QueryItem<'_, '_, Self::QueryData>) -> Option<Self> {
        Some(*looks)
    }
}

/// Tells the camera what to look for in this frame. The first answer for a sun that was not there, or that was somewhere else, is right
/// at once.
fn look(
    mut commands: Commands<'_, '_>,
    sun: Res<'_, SunSeen>,
    time: Option<Res<'_, Time<Real>>>,
    cameras: Query<'_, '_, (Entity, Option<&Looks>), With<SceneCamera>>,
) {
    let since = time.map(|time| time.delta());
    for (camera, before) in &cameras {
        let mut camera = commands.entity(camera);
        if let Some(disc) = sun.disc {
            let is_same =
                |before: &&Looks| before.disc.direction.angle_between(disc.direction) < disc.radius;
            let most = before
                .filter(is_same)
                .zip(since)
                .map_or(1.0, |(_, since)| FASTEST * since.as_secs_f32());
            let SunSeen { least, .. } = *sun;
            camera.insert(Looks { disc, least, most });
        } else if before.is_some() {
            camera.remove::<Looks>();
        }
    }
}

/// What the shader gets.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
struct Places {
    pixels: [IVec4; HALF],
    least: f32,
    most: f32,
}

/// The pixels of some places of a disc, two in each. The places are spread evenly over it, and each has one on the other side of the
/// middle, so a straight edge through the middle always hides half of them. What is below the horizon is hidden and has -1, and what
/// is outside of the picture is looked up at its edge. There are none when the disc is behind the camera.
#[allow(clippy::cast_precision_loss, reason = "there are few places")]
fn pixels(disc: Disc, clip_from_world: Mat4, [corner, size]: [Vec2; 2]) -> Option<[IVec4; HALF]> {
    let pixel = |to: Vec3| {
        let clip = clip_from_world * to.extend(0.0);
        let at = clip.truncate().truncate() / clip.w * Vec2::new(0.5, -0.5) + 0.5;
        let at = (at * size).clamp(Vec2::ZERO, size - 1.0);
        let is_seen = to.y >= 0.0 && clip.w > 0.0;
        if is_seen {
            (corner + at).as_ivec2()
        } else {
            IVec2::NEG_ONE
        }
    };
    let middle = disc.direction;
    if (clip_from_world * middle.extend(0.0)).w <= 0.0 {
        return None;
    }
    let turned = Quat::from_rotation_arc(Vec3::Z, middle);
    let mut number = 0.0;
    Some([(); HALF].map(|()| {
        // As large a part of the disc is inside of this place as places are.
        let far = ((number + 0.5) / HALF as f32).sqrt() * disc.radius.tan();
        // None of them is on the line from left to right through the middle, or both of its pair would be on the horizon.
        let (up, right) = ((number + 0.5) * TURN).sin_cos();
        number += 1.0;
        let off = turned * Vec3::new(right, up, 0.0) * far;
        let [one, two] = [off, -off].map(|off| pixel(middle + off));
        IVec4::new(one.x, one.y, two.x, two.y)
    }))
}

/// What the pass is made of.
#[derive(Resource)]
// state: presentation
struct Counter {
    /// For depths with one value for a pixel, and with several.
    layouts: [BindGroupLayoutDescriptor; 2],
    pipelines: [CachedComputePipelineId; 2],
}

/// [`SunBuffer`] in the world of the graphics card, for a pass that is no material.
#[derive(Resource, Debug, Clone, Copy)]
// state: presentation
pub struct SunAnswer(pub AssetId<ShaderBuffer>);

fn prepare(
    mut commands: Commands<'_, '_>,
    cache: Res<'_, PipelineCache>,
    assets: Res<'_, AssetServer>,
) {
    let shader = load_embedded_asset!(&*assets, "count.wesl");
    let places = || uniform_buffer::<Places>(false);
    let answer = || storage_buffer_sized(false, None);
    let of = |entries: &[_]| BindGroupLayoutDescriptor::new(PASS, entries);
    let layouts = [
        of(&BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (places(), texture_depth_2d(), answer()),
        )),
        of(&BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (places(), texture_depth_2d_multisampled(), answer()),
        )),
    ];
    let pipelines = [0, 1].map(|number: usize| {
        let several = (number == 1).then(|| "MULTISAMPLED".into());
        cache.queue_compute_pipeline(ComputePipelineDescriptor {
            label: Some(PASS.into()),
            layout: vec![layouts[number].clone()],
            shader: shader.clone(),
            shader_defs: several.into_iter().collect(),
            entry_point: Some("count".into()),
            ..ComputePipelineDescriptor::default()
        })
    });
    commands.insert_resource(Counter { layouts, pipelines });
}

type View<'a> = (
    &'a Looks,
    &'a ExtractedView,
    &'a ViewPrepassTextures,
    Option<&'a MainPassResolutionOverride>,
);

/// Counts for the camera that is drawn now.
#[allow(clippy::too_many_arguments, reason = "Bevy hands them in one by one")]
fn count(
    view: ViewQuery<'_, '_, View<'_>>,
    counter: Res<'_, Counter>,
    cache: Res<'_, PipelineCache>,
    answer: Res<'_, SunAnswer>,
    buffers: Res<'_, RenderAssets<GpuShaderBuffer>>,
    queue: Res<'_, RenderQueue>,
    mut numbers: Local<'_, UniformBuffer<Places>>,
    mut context: RenderContext<'_, '_>,
) {
    let (looks, view, prepass, drawn) = view.into_inner();
    let (Some(depths), Some(depth), Some(answer)) = (
        &prepass.depth,
        prepass.depth_only_view(),
        buffers.get(answer.0),
    ) else {
        return;
    };
    let kind = usize::from(depths.texture.texture.sample_count() > 1);
    let Some(pipeline) = cache.get_compute_pipeline(counter.pipelines[kind]) else {
        return;
    };
    let [left, top, width, height] = view.viewport.to_array();
    // The depths have fewer pixels than the picture while the world is drawn smaller than it.
    let size = drawn.map_or(UVec2::new(width, height), |drawn| drawn.0);
    let clip_from_world = view.clip_from_view * view.world_from_view.to_matrix().inverse();
    let part = [UVec2::new(left, top), size].map(UVec2::as_vec2);
    let Some(pixels) = pixels(looks.disc, clip_from_world, part) else {
        return;
    };
    let device = context.render_device().clone();
    numbers.set(Places {
        pixels,
        least: looks.least,
        most: looks.most,
    });
    numbers.write_buffer(&device, &queue);
    let Some(places) = numbers.binding() else {
        return;
    };
    let layout = cache.get_bind_group_layout(&counter.layouts[kind]);
    let entries =
        BindGroupEntries::sequential((places, depth, answer.buffer.as_entire_buffer_binding()));
    let bindings = device.create_bind_group(PASS, &layout, &entries);

    let clock = context.diagnostic_recorder();
    let clock = clock.as_deref();
    let encoder = context.command_encoder();
    let span = clock.time_span(encoder, PASS);
    {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some(PASS),
            timestamp_writes: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &bindings, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    span.end(encoder);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::math::Vec4;

    use super::*;

    const SIZE: Vec2 = Vec2::new(200.0, 100.0);

    /// It looks north, is twice as wide as high, and sees 45 degrees up from the lowest row to the highest one.
    fn camera() -> Mat4 {
        let high = 1.0 / (std::f32::consts::FRAC_PI_4 / 2.0).tan();
        Mat4::from_cols(
            Vec4::new(high / 2.0, 0.0, 0.0, 0.0),
            Vec4::new(0.0, high, 0.0, 0.0),
            Vec4::new(0.0, 0.0, 0.0, -1.0),
            Vec4::new(0.0, 0.0, 0.1, 0.0),
        )
    }

    fn of(direction: Vec3) -> Option<Vec<IVec2>> {
        let disc = Disc {
            direction: direction.normalize(),
            radius: 0.1,
        };
        let pixels = pixels(disc, camera(), [Vec2::new(10.0, 20.0), SIZE])?;
        let two = |pixels: IVec4| [pixels.truncate().truncate(), IVec2::new(pixels.z, pixels.w)];
        Some(pixels.into_iter().flat_map(two).collect())
    }

    #[test]
    fn the_places_are_spread_over_the_disc_and_no_farther() {
        let pixels = of(Vec3::new(0.0, 0.2, -1.0)).unwrap();
        // A radius of 0.1 is 12 pixels in a picture whose half of 50 pixels is tan(22.5 degrees).
        let middle = Vec2::new(110.0, 70.0 - 0.2 / 0.414 * 50.0);
        let far: Vec<_> = pixels
            .iter()
            .map(|pixel| (pixel.as_vec2() + 0.5).distance(middle))
            .collect();
        assert!(far.iter().all(|far| *far < 13.5), "{far:?}");
        let outer = far.iter().filter(|far| **far > 12.0 * 0.5_f32.sqrt());
        assert!((6..=10).contains(&outer.count()), "{far:?}");
        for side in [Vec2::X, Vec2::Y] {
            let on_it = |pixel: &&IVec2| (pixel.as_vec2() + 0.5 - middle).dot(side) > 0.0;
            assert_eq!(pixels.iter().filter(on_it).count(), HALF, "{pixels:?}");
        }
    }

    #[test]
    fn half_of_a_sun_on_the_horizon_is_hidden_and_none_is_looked_up_behind_the_camera() {
        let pixels = of(Vec3::NEG_Z).unwrap();
        let hidden = pixels.iter().filter(|pixel| pixel.x < 0).count();
        assert_eq!(hidden, HALF);
        assert_eq!(of(Vec3::new(0.0, 0.2, 1.0)), None);
    }

    #[test]
    fn outside_of_the_picture_its_edge_counts() {
        let pixels = of(Vec3::new(-3.0, 0.5, -1.0)).unwrap();
        assert!(pixels.iter().all(|pixel| pixel.x == 10), "{pixels:?}");
    }

    /// By how much a number may change, frame by frame.
    #[test]
    fn a_sun_that_is_new_is_looked_at_anew() {
        let mut app = App::new();
        app.init_resource::<SunSeen>()
            .init_resource::<Time<Real>>()
            .add_systems(PostUpdate, look);
        let camera = app.world_mut().spawn(SceneCamera).id();
        let mut frame = |disc| {
            app.world_mut().resource_mut::<SunSeen>().disc = disc;
            let mut time = app.world_mut().resource_mut::<Time<Real>>();
            time.advance_by(Duration::from_millis(10));
            app.update();
            app.world().get::<Looks>(camera).map(|looks| looks.most)
        };
        let sun = Some(Disc {
            direction: Vec3::Y,
            radius: 0.1,
        });
        assert_eq!(frame(None), None);
        assert_eq!(frame(sun), Some(1.0));
        let next = frame(sun).unwrap();
        assert!((next - 0.06).abs() < 1e-6, "{next}");
        let hours_later = sun.map(|sun| Disc {
            direction: Vec3::X,
            ..sun
        });
        assert_eq!(frame(hours_later), Some(1.0));
        assert_eq!(frame(None), None);
        assert_eq!(frame(sun), Some(1.0));
    }
}
