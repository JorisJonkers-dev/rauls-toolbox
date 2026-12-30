// SPDX-License-Identifier: GPL-3.0-only

//! The mirror image: the scene drawn once more, as it is seen from below the water.
//!
//! A second camera stands as far below the surface as the first is above it, and draws what is over the surface into a picture of
//! its own. The shader of the water looks each pixel up in it. The camera is there for the water that takes most of the picture, and
//! draws nothing when no water is seen, or when the first camera is in it.

use std::collections::BTreeSet;
use std::mem::replace;
use std::time::Duration;

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::visibility::{Visibility, VisibleEntities};
use bevy::camera::{
    Camera, Camera3d, ClearColor, ClearColorConfig, Exposure, Hdr, PerspectiveProjection,
    Projection, RenderTarget,
};
use bevy::color::Alpha;
use bevy::core_pipeline::Core3d;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, Or, With, Without};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::image::{Image, ImageSampler};
use bevy::light::AmbientLight;
use bevy::light::cluster::ClusterConfig;
use bevy::math::{Quat, UVec2, Vec2};
use bevy::mesh::skinning::SkinnedMesh;
use bevy::pbr::ScreenSpaceTransmission;
use bevy::render::camera::CameraRenderGraph;
use bevy::render::diagnostic::{DiagnosticsRecorder, RecordDiagnostics};
use bevy::render::extract_component::ExtractComponent;
use bevy::render::pipelined_rendering::RenderAppChannels;
use bevy::render::render_resource::{CommandEncoder, CommandEncoderDescriptor};
use bevy::render::renderer::{PendingCommandBuffers, RenderDevice};
use bevy::render::storage::ShaderBuffer;
use bevy::render::view::Msaa;
use bevy::render::{Extract, RenderApp};
use bevy::time::{Real, Time};
use bevy::transform::components::Transform;
use nvengine_settings::Settings;
use nvengine_wgpu_seam::{SceneCamera, SharesShadows};

use crate::arrive::{Arrivals, HasAll};
use crate::eye::{Eye, chosen, grouped};
use crate::seen::{Counts, Seen};
use crate::settings::{Fineness, Reflections, bends};
use crate::soften::{self, Paper};
use crate::surface::Sheet;

/// Under this name the time is found that the graphics card needs for the whole mirror image.
pub const TIMED: &str = "water_mirror";

/// So long the second camera stays ready when no water is seen any more. Then its image is there at once for somebody who looks at
/// the same water again. That costs a little in each frame, and a new camera has [to wait for its things](crate::arrive).
const READY: Duration = Duration::from_secs(10);

/// So long the image is still drawn, because a few pixels of water at an edge come and go.
const STAYS: Duration = Duration::from_millis(250);

/// So long the image takes to come where the water showed the sky before: something hid it, and the card says two or three frames late
/// that it is seen, or the second camera had not all things yet.
const COMES: Duration = Duration::from_millis(100);

/// The mirror image shows a little more than the picture, because waves look over its sides.
const MORE: f32 = 1.08;

/// The mark of the second camera.
#[derive(Component, ExtractComponent, Clone, Copy)]
#[extract_app(RenderApp)]
// state: presentation
pub struct MirrorCamera;

/// The mark of what is never in a mirror image: the water itself.
#[derive(Component)]
// state: presentation
pub struct NotMirrored;

/// The mirror image.
#[derive(Resource)]
// state: presentation
pub struct Mirror {
    /// The picture. It is another one as soon as its size is another one.
    pub picture: Handle<Image>,
    size: UVec2,
    /// The numbers of `Mirror` in `surface.wesl`.
    pub buffer: Handle<ShaderBuffer>,
    /// How fine it was when they were written.
    fineness: Option<Fineness>,
    /// Whether the water bends what lies in it, which takes a copy of the picture.
    pub bends: bool,
    /// What the second camera sees in this frame, or nothing when there is no water below the first one.
    shows: Option<Shows>,
    /// How much the image counts in this frame. It is only drawn when that is not 0.
    share: f32,
    /// Whether the water shows the sky because the second camera has not all things yet.
    waits: bool,
    /// How long the last frame took, when the engine shows its frames to somebody. Otherwise a frame has nothing in it of those before.
    frame: Option<Duration>,
    /// When water was seen the last time.
    seen: Duration,
}

/// What a mirror image shows.
#[derive(Debug, Clone, Copy)]
struct Shows {
    /// From where.
    from: Eye,
    /// How high the water is that has it.
    height: f32,
}

impl FromWorld for Mirror {
    fn from_world(world: &mut World) -> Self {
        let size = UVec2::ONE;
        let picture = world.resource_mut::<Assets<Image>>().add(paper(size));
        let mut buffers = world.resource_mut::<Assets<ShaderBuffer>>();
        Self {
            picture,
            size,
            buffer: buffers.add(ShaderBuffer::default()),
            fineness: None,
            bends: false,
            shows: None,
            share: 0.0,
            waits: false,
            frame: None,
            seen: Duration::ZERO,
        }
    }
}

/// The picture on which the second camera draws. It keeps colours that are brighter than white.
fn paper(size: UVec2) -> Image {
    let mut image = Image::new_target_texture(size.x, size.y, soften::FORMAT, None);
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    // Only the card draws on it.
    image.data = None;
    image.texture_descriptor.mip_level_count = soften::sizes(size);
    image.sampler = ImageSampler::linear();
    image
}

fn buffer(shows: Option<Shows>, share: f32, fineness: Fineness) -> ShaderBuffer {
    let from = shows.map(|shows| shows.from.picture_from_world());
    let [a, b, c, d] = from.unwrap_or_default().to_cols_array_2d();
    let height = shows.map_or(0.0, |shows| shows.height);
    let (looks, steps) = (f32::from(fineness.looks), f32::from(fineness.steps));
    let numbers = vec![a, b, c, d, [height, share, looks, steps]];
    ShaderBuffer::new(numbers, RenderAssetUsages::default())
}

/// The first camera, with what of it changes how things look.
type First<'a> = (
    &'a Camera,
    &'a Transform,
    &'a Projection,
    Has<Hdr>,
    Option<&'a Exposure>,
    Option<&'a AmbientLight>,
    Option<&'a ClusterConfig>,
);

/// Which one it is.
pub type IsFirst = (With<SceneCamera>, Without<MirrorCamera>);

/// Finds out which water could be seen in this frame, and has the card count what is really seen of it.
pub fn ask(
    firsts: Query<'_, '_, First<'_>, IsFirst>,
    sheets: Query<'_, '_, (&Sheet, &Visibility)>,
    mut seen: ResMut<'_, Seen>,
) {
    // Far water is hidden where it would not go on from near water.
    let sheets = sheets.iter().filter(|(_, is)| **is != Visibility::Hidden);
    let sheets = sheets.map(|(sheet, _)| (sheet.height, sheet.area));
    let first = firsts.iter().find(|first| first.0.is_active);
    let eye = first.and_then(|(camera, at, lens, ..)| Eye::of(camera, at, lens));
    let waters = eye.map(|eye| {
        let shares = sheets.clone();
        grouped(shares.map(|(height, area)| (height, eye.share(height, area))))
    });
    let turned = eye.map_or_else(Quat::default, |eye| eye.rotation);
    seen.ask(waters.unwrap_or_default(), turned, sheets);
}

/// Finds out which water gets the image and from where it is seen, and tells the shader.
pub fn look(
    firsts: Query<'_, '_, First<'_>, IsFirst>,
    settings: Res<'_, Settings>,
    time: Res<'_, Time<Real>>,
    beside: Option<Res<'_, RenderAppChannels>>,
    (seen, has_all): (Res<'_, Seen>, Res<'_, HasAll>),
    mut mirror: ResMut<'_, Mirror>,
    (mut images, mut buffers): (ResMut<'_, Assets<Image>>, ResMut<'_, Assets<ShaderBuffer>>),
) {
    let fineness = Fineness::chosen(&settings);
    let is_beside = beside.is_some();
    let is_on = Reflections::chosen(&settings) != Reflections::SkyOnly;
    let first = firsts.iter().find(|first| is_on && first.0.is_active);
    mirror.frame = is_beside.then(|| time.delta());
    let shows = first.and_then(|(camera, at, lens, ..)| {
        let eye = Eye::of(camera, at, lens)?;
        // From below the surface there is nothing to mirror.
        let waters = seen.waters().filter(|water| water.height < eye.place.y);
        let waters: Vec<_> = waters.collect();
        let before = mirror.shows.map(|shows| shows.height);
        let height = chosen(before, &waters);
        let is_seen = height.is_some();
        if is_seen {
            mirror.seen = time.elapsed();
        }
        let unseen = time.elapsed().saturating_sub(mirror.seen);
        let is_within = |time: Duration| is_seen || is_beside && unseen < time;
        if !is_within(READY) {
            return None;
        }
        // It keeps the water that it had, or takes any other.
        let known = |height: &f32| waters.iter().any(|water| water.is_as_high(*height));
        let height = height.or(before.filter(known));
        let height = height.or(waters.first().map(|water| water.height))?;
        let size = camera.physical_target_size()?.as_vec2();
        let small = (size * fineness.smaller).ceil().max(Vec2::ONE);
        let from = Eye {
            half: Vec2::new(small.x / small.y, 1.0) * eye.half.y * MORE,
            ..eye.mirrored(height)
        };
        Some((Shows { from, height }, small.as_uvec2(), is_within(STAYS)))
    });
    mirror.shows = shows.map(|(shows, ..)| shows);
    let shows = shows.filter(|(.., is_drawn)| *is_drawn);
    if mirror.shows.is_none() {
        has_all.set(false);
    }
    let waited = mirror.waits;
    mirror.waits = shows.is_some() && is_beside && !has_all.get();
    let share = shows.map_or(0.0, |(shows, ..)| {
        let was_hidden = seen.known(shows.height).is_some();
        let has_begun = mirror.share > 0.0 && mirror.share < 1.0;
        if mirror.waits {
            0.0
        } else if is_beside && (was_hidden || waited || has_begun) {
            comes(mirror.share, time.delta())
        } else {
            1.0
        }
    });
    let before = replace(&mut mirror.share, share);
    if let Some((_, size, _)) = shows
        && size != mirror.size
    {
        mirror.size = size;
        mirror.picture = images.add(paper(size));
    }
    if share > 0.0 || before > 0.0 || mirror.fineness != Some(fineness) {
        let shows = shows.map(|(shows, ..)| shows);
        buffers
            .insert(&mirror.buffer, buffer(shows, share, fineness))
            .expect("the buffer is there for as long as the water");
    }
    mirror.fineness = Some(fineness);
}

/// How much the image counts after a frame that took so long, when it counted so much before.
fn comes(before: f32, frame: Duration) -> f32 {
    (before + frame.as_secs_f32() / COMES.as_secs_f32()).min(1.0)
}

/// The second camera.
type Second<'a> = (
    Entity,
    &'a mut Camera,
    &'a mut Transform,
    &'a mut Projection,
    &'a mut RenderTarget,
);

/// Puts the second camera where it has to be in this frame, or lets it rest.
pub fn follow(
    mut commands: Commands<'_, '_>,
    firsts: Query<'_, '_, First<'_>, IsFirst>,
    mut seconds: Query<'_, '_, Second<'_>, With<MirrorCamera>>,
    mirror: Res<'_, Mirror>,
    behind: Res<'_, ClearColor>,
) {
    let second = seconds.iter_mut().next();
    let first = firsts.iter().find(|first| first.0.is_active);
    let (Some(Shows { from, height }), Some(first)) = (mirror.shows, first) else {
        if let Some((_, mut camera, ..)) = second {
            camera.is_active = false;
        }
        return;
    };
    let (camera, _, first_lens, is_bright, exposure, around, boxes) = first;
    let place = Transform::from_translation(from.place).with_rotation(from.rotation);
    let lens = Projection::Perspective(PerspectiveProjection {
        fov: 2.0 * from.half.y.atan(),
        aspect_ratio: from.half.x / from.half.y,
        far: first_lens.far(),
        near_clip_plane: from.plane(height),
        ..PerspectiveProjection::default()
    });
    let behind = match camera.clear_color {
        ClearColorConfig::Custom(colour) => colour,
        _ => behind.0,
    };
    let camera = Camera {
        order: camera.order - 1,
        // The sky leaves that as it is, and every thing makes it 1. So the water knows where something stands before the sun.
        clear_color: ClearColorConfig::Custom(behind.with_alpha(0.0)),
        ..Camera::default()
    };
    let paper = RenderTarget::Image(mirror.picture.clone().into());
    let second = if let Some((entity, mut old, mut at, mut old_lens, mut on)) = second {
        old.is_active = true;
        old.order = camera.order;
        old.clear_color = camera.clear_color;
        *at = place;
        *old_lens = lens;
        *on = paper;
        entity
    } else {
        let plain = (Tonemapping::None, DebandDither::Disabled, Msaa::Off);
        let marks = (MirrorCamera, SharesShadows);
        let how = (Camera3d::default(), CameraRenderGraph::new(MirrorImage));
        let second = commands.spawn((marks, how, camera, place, lens, paper, plain));
        second.id()
    };
    // What changes how things look is that of the first one. It has no pass that draws the depths before the colours: few pixels of the
    // image are drawn twice, and that pass takes longer than it saves.
    let mut second = commands.entity(second);
    if is_bright {
        second.insert(Hdr);
    } else {
        second.remove::<Hdr>();
    }
    if let Some(exposure) = exposure {
        second.insert(*exposure);
    }
    if let Some(around) = around {
        second.insert(around.clone());
    }
    // How it finds the lamps that reach a pixel.
    if let Some(boxes) = boxes {
        second.insert(*boxes);
    }
}

/// Lets the first camera keep a copy of the picture for the water that bends what lies in it, and count the water. The second one
/// draws no water.
pub fn equip(
    mut commands: Commands<'_, '_>,
    firsts: Query<'_, '_, Equipped<'_>, With<SceneCamera>>,
    settings: Res<'_, Settings>,
    mut mirror: ResMut<'_, Mirror>,
) {
    let bends = bends(&settings);
    mirror.bends = bends;
    let has_image = Reflections::chosen(&settings) != Reflections::SkyOnly;
    let counts = (bends || has_image).then_some(Counts { copies: bends });
    for (first, has_it, counted) in firsts {
        let mut first = commands.entity(first);
        if bends && !has_it {
            // Bevy would copy the whole picture for each step.
            first.insert(ScreenSpaceTransmission {
                steps: 0,
                ..ScreenSpaceTransmission::default()
            });
        } else if !bends && has_it {
            first.remove::<ScreenSpaceTransmission>();
        }
        if counts != counted.copied() {
            match counts {
                Some(counts) => first.insert(counts),
                None => first.remove::<Counts>(),
            };
        }
    }
}

/// What a camera has of it already.
type Equipped<'a> = (Entity, Has<ScreenSpaceTransmission>, Option<&'a Counts>);

/// What may have to be left out: the water, and all that has a skin which bones move, as only people and creatures have.
type MaybeOut = Or<(With<NotMirrored>, With<SkinnedMesh>)>;

/// Takes out of the sight of the second camera what is not mirrored.
pub fn leave_out(
    mut seconds: Query<'_, '_, (&Camera, &mut VisibleEntities), With<MirrorCamera>>,
    out: Query<'_, '_, (Entity, Has<NotMirrored>), MaybeOut>,
    settings: Res<'_, Settings>,
) {
    let with_people = Reflections::chosen(&settings) == Reflections::Everything;
    for (_, mut visible) in seconds.iter_mut().filter(|(camera, _)| camera.is_active) {
        let out = out.iter().filter(|(_, always)| *always || !with_people);
        let out: BTreeSet<Entity> = out.map(|(entity, _)| entity).collect();
        for kind in visible.entities.values_mut() {
            kind.retain(|entity| !out.contains(entity));
        }
    }
}

/// How the graphics card draws the second camera: as any other one, with one time for all of it.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct MirrorImage;

/// Whether the mirror image is drawn in this frame.
#[derive(Resource, Default)]
// state: presentation
pub struct Draws(bool);

pub fn hand_over(
    mirror: Extract<'_, '_, Res<'_, Mirror>>,
    mut draws: ResMut<'_, Draws>,
    mut paper: ResMut<'_, Paper>,
    mut arrivals: ResMut<'_, Arrivals>,
) {
    draws.0 = mirror.share > 0.0;
    arrivals.frame = mirror.frame;
    paper.0 = draws.0.then(|| mirror.picture.id());
}

/// Draws it, and has the time written down before and after it when somebody measures.
pub fn draw(world: &mut World) {
    if !world.resource::<Draws>().0 {
        return;
    }
    note(world, |clock, encoder| {
        clock.begin_time_span(encoder, TIMED.into());
    });
    world.run_schedule(Core3d);
    // It is left out while the camera has nothing to draw on.
    let _is_left_out = world.run_system_cached(soften::soften).is_err();
    note(world, DiagnosticsRecorder::end_time_span);
}

fn note(world: &mut World, write: impl Fn(&DiagnosticsRecorder, &mut CommandEncoder)) {
    let Some(clock) = world.get_resource::<DiagnosticsRecorder>() else {
        return;
    };
    let device = world.resource::<RenderDevice>();
    let mut encoder =
        device.create_command_encoder(&CommandEncoderDescriptor { label: Some(TIMED) });
    write(clock, &mut encoder);
    let mut waiting = world.resource_mut::<PendingCommandBuffers>();
    waiting.push_encoder(encoder, TIMED);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At 60 frames in a second it takes six or seven of them, and at 500 there are fifty.
    #[test]
    fn the_image_comes_slowly_where_something_hid_the_water() {
        for (frame, least, most) in [(16_667, 6, 7), (2_000, 50, 51)] {
            let frame = Duration::from_micros(frame);
            let shares = std::iter::successors(Some(0.0), |share| Some(comes(*share, frame)));
            let count = shares.take_while(|share| *share < 1.0).count();
            assert!((least..=most).contains(&count), "{count}");
        }
    }
}
