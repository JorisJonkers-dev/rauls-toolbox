// SPDX-License-Identifier: GPL-3.0-only

//! The mirror image: the scene drawn once more, as it is seen from below the water.
//!
//! A second camera stands as far below the surface as the first is above it, and draws what is over the surface into a picture of
//! its own. The shader of the water looks each pixel up in it. The camera is there for the water that takes most of the picture, and
//! draws nothing when no water is seen, or when the first camera is in it.

use std::collections::BTreeSet;

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::visibility::VisibleEntities;
use bevy::camera::{
    Camera, Camera3d, Exposure, Hdr, PerspectiveProjection, Projection, RenderTarget,
};
use bevy::core_pipeline::Core3d;
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, Or, With, Without};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::image::Image;
use bevy::light::AmbientLight;
use bevy::math::{UVec2, Vec2};
use bevy::mesh::skinning::SkinnedMesh;
use bevy::render::camera::CameraRenderGraph;
use bevy::render::diagnostic::{DiagnosticsRecorder, RecordDiagnostics};
use bevy::render::render_resource::{CommandEncoder, CommandEncoderDescriptor, TextureFormat};
use bevy::render::renderer::{PendingCommandBuffers, RenderDevice};
use bevy::render::storage::ShaderBuffer;
use bevy::render::view::Msaa;
use bevy::transform::components::Transform;
use nvengine_settings::Settings;
use nvengine_wgpu_seam::SceneCamera;

use crate::eye::{Eye, chosen};
use crate::settings::Reflections;
use crate::surface::Sheet;

/// Under this name the time is found that the graphics card needs for the whole mirror image.
pub const TIMED: &str = "water_mirror";

/// The mirror image shows a little more than the picture, because waves look over its sides.
const MORE: f32 = 1.08;
/// How large the mirror image is beside the picture, along each side.
const SMALLER: f32 = 0.5;

/// The mark of the second camera.
#[derive(Component)]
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
    /// What it shows in this frame, or nothing when no water has it.
    shows: Option<Shows>,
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
            buffer: buffers.add(buffer(None)),
            shows: None,
        }
    }
}

/// The picture on which the second camera draws. It keeps colours that are brighter than white.
fn paper(size: UVec2) -> Image {
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba16Float, None);
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image
}

fn buffer(shows: Option<Shows>) -> ShaderBuffer {
    let numbers = shows.map(|Shows { from, height }| {
        let [a, b, c, d] = from.picture_from_world().to_cols_array_2d();
        [a, b, c, d, [height, 1.0, 0.0, 0.0]]
    });
    let numbers = numbers.unwrap_or_default().to_vec();
    ShaderBuffer::new(numbers, RenderAssetUsages::default())
}

/// The first camera, with what of it changes how things look.
type First<'a> = (
    &'a Camera,
    &'a Transform,
    &'a Projection,
    Has<Hdr>,
    Has<DepthPrepass>,
    Option<&'a Exposure>,
    Option<&'a AmbientLight>,
);

type IsFirst = (With<SceneCamera>, Without<MirrorCamera>);

/// Finds out from where the water is seen in this frame and which one gets the image, and tells the shader.
pub fn look(
    firsts: Query<'_, '_, First<'_>, IsFirst>,
    sheets: Query<'_, '_, &Sheet>,
    settings: Res<'_, Settings>,
    mut mirror: ResMut<'_, Mirror>,
    mut images: ResMut<'_, Assets<Image>>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
) {
    let is_on = Reflections::chosen(&settings) != Reflections::SkyOnly;
    let first = firsts.iter().find(|first| is_on && first.0.is_active);
    let shows = first.and_then(|(camera, at, lens, ..)| {
        let Projection::Perspective(lens) = lens else {
            return None;
        };
        let size = camera.physical_target_size()?.as_vec2();
        let up = (lens.fov / 2.0).tan();
        let eye = Eye {
            place: at.translation,
            rotation: at.rotation,
            half: Vec2::new(up * size.x / size.y, up),
        };
        // From below the surface there is nothing to mirror.
        let above = sheets.iter().filter(|sheet| sheet.height < eye.place.y);
        let shares = above.map(|sheet| (sheet.height, eye.share(sheet.height, sheet.area)));
        let before = mirror.shows.map(|shows| shows.height);
        let height = chosen(before, shares)?;
        let small = (size * SMALLER).ceil().max(Vec2::ONE);
        let from = Eye {
            half: Vec2::new(up * small.x / small.y, up) * MORE,
            ..eye.mirrored(height)
        };
        Some((Shows { from, height }, small.as_uvec2()))
    });
    if let Some((_, size)) = shows
        && size != mirror.size
    {
        mirror.size = size;
        mirror.picture = images.add(paper(size));
    }
    let shows = shows.map(|(shows, _)| shows);
    if shows.is_some() || mirror.shows.is_some() {
        buffers
            .insert(&mirror.buffer, buffer(shows))
            .expect("the buffer is there for as long as the water");
    }
    mirror.shows = shows;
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
) {
    let second = seconds.iter_mut().next();
    let first = firsts.iter().find(|first| first.0.is_active);
    let (Some(Shows { from, height }), Some(first)) = (mirror.shows, first) else {
        if let Some((_, mut camera, ..)) = second {
            camera.is_active = false;
        }
        return;
    };
    let (camera, _, _, is_bright, has_depths, exposure, around) = first;
    let place = Transform::from_translation(from.place).with_rotation(from.rotation);
    let lens = Projection::Perspective(PerspectiveProjection {
        fov: 2.0 * from.half.y.atan(),
        aspect_ratio: from.half.x / from.half.y,
        near_clip_plane: from.plane(height),
        ..PerspectiveProjection::default()
    });
    let camera = Camera {
        order: camera.order - 1,
        clear_color: camera.clear_color,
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
        let how = (Camera3d::default(), CameraRenderGraph::new(MirrorImage));
        let second = commands.spawn((MirrorCamera, how, camera, place, lens, paper, plain));
        second.id()
    };
    // What it shares with the first one has the same shaders then, and those are there already.
    let mut second = commands.entity(second);
    if is_bright {
        second.insert(Hdr);
    } else {
        second.remove::<Hdr>();
    }
    if has_depths {
        second.insert(DepthPrepass);
    } else {
        second.remove::<DepthPrepass>();
    }
    if let Some(exposure) = exposure {
        second.insert(*exposure);
    }
    if let Some(around) = around {
        second.insert(around.clone());
    }
}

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

/// Draws it, and has the time written down before and after it when somebody measures.
pub fn draw(world: &mut World) {
    note(world, |clock, encoder| {
        clock.begin_time_span(encoder, TIMED.into());
    });
    world.run_schedule(Core3d);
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
