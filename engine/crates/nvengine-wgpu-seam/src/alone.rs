// SPDX-License-Identifier: GPL-3.0-only

//! A part without the backend, for its tests.
//!
//! [`app`] has the scene, the seam, and a camera that draws into memory. The test adds the plugin of its part, puts things
//! into `Place`, and looks at the [`picture`]. Files of a game come from `GameFiles` of `nvengine-assets`, as always.
//!
//! What the backend does otherwise is done here in the plainest way: the values of the view are those of the scene, the
//! camera is where the scene is seen from, and behind everything it is black. There is no light and no other thing.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::process::ExitCode;

use bevy::app::{App, Startup, TaskPoolOptions, TaskPoolPlugin, Update};
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::{
    Camera, Camera3d, CameraPlugin, ClearColorConfig, PerspectiveProjection, Projection,
    RenderTarget,
};
use bevy::color::Color;
use bevy::core_pipeline::CorePipelinePlugin;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::diagnostic::FrameCountPlugin;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Res, ResMut, Single};
use bevy::ecs::world::World;
use bevy::image::Image;
use bevy::light::LightPlugin;
use bevy::pbr::PbrPlugin;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    BufferDescriptor, BufferUsages, CachedRenderPipelineId, CommandEncoderDescriptor, MapMode,
    PipelineCache, PipelineDescriptor, PollType, TexelCopyBufferInfo, TexelCopyBufferLayout,
    TextureFormat, TextureUsages,
};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::settings::WgpuSettings;
use bevy::render::texture::GpuImage;
use bevy::render::view::Msaa;
use bevy::render::{RenderApp, RenderPlugin};
use bevy::tasks::block_on;
use bevy::transform::TransformPlugin;
use bevy::transform::components::Transform;
use bevy::window::{ExitCondition, WindowPlugin};
use nvengine_assets::AssetPlugins;
use nvengine_loop::{LoopPlugins, Stage};
use nvengine_mirror::MirrorPlugins;
use nvengine_render::{CameraState, RenderPlugins, Scene};
use nvengine_world::WorldPlugins;
use wgpu::{Instance, InstanceDescriptor, RequestAdapterOptions};

use crate::{PartSystems, SceneCamera, SeamPlugins, ViewValues};

/// How many pixels a picture has from left to right and from top to bottom.
pub const SIDE: u32 = 128;

/// The picture on which the camera draws.
#[derive(Resource)]
// state: presentation
struct Paper(Handle<Image>);

/// An app that draws the scene of the engine with nothing but the parts that somebody adds to it.
pub fn app() -> App {
    let mut app = App::new();
    // The picture waits for the shaders, and with some drivers that is most of the time. So every core compiles them.
    let mut tasks = TaskPoolOptions::default();
    tasks.async_compute.max_threads = usize::MAX;
    tasks.async_compute.percent = 1.0;
    let tasks = TaskPoolPlugin {
        task_pool_options: tasks,
    };
    app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins, RenderPlugins))
        .add_plugins((AssetPlugins, tasks))
        .add_plugins((FrameCountPlugin, TransformPlugin))
        .add_plugins(WindowPlugin {
            primary_window: None,
            exit_condition: ExitCondition::DontExit,
            ..WindowPlugin::default()
        })
        .add_plugins((RenderPlugin::default(), CameraPlugin, LightPlugin))
        .add_plugins((CorePipelinePlugin, PbrPlugin::default(), SeamPlugins));
    let mut image = Image::new_target_texture(SIDE, SIDE, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.insert_resource(Paper(image))
        .add_systems(Startup, spawn)
        .add_systems(
            Update,
            (fill, look).after(Stage::Present).before(PartSystems),
        );
    app
}

fn spawn(mut commands: Commands<'_, '_>, paper: Res<'_, Paper>) {
    commands.spawn((
        SceneCamera,
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..Camera::default()
        },
        RenderTarget::Image(paper.0.clone().into()),
        // The colours go to the picture as they are.
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Off,
    ));
}

fn fill(scene: Res<'_, Scene>, mut values: ResMut<'_, ViewValues>) {
    *values = ViewValues::of(scene.frame());
}

fn look(
    scene: Res<'_, Scene>,
    camera: Single<'_, '_, (&mut Transform, &mut Projection), With<SceneCamera>>,
) {
    let CameraState {
        place,
        rotation,
        field_of_view: fov,
    } = scene.frame().camera;
    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform::from_translation(place).with_rotation(rotation);
    *projection = Projection::Perspective(PerspectiveProjection {
        fov,
        ..PerspectiveProjection::default()
    });
}

/// What the app shows now, as a screen gets it: red, green, blue and alpha of each pixel, row by row from the top. It waits
/// for the shaders, and not for files that are still being loaded.
///
/// # Panics
/// When the graphics card gives no picture.
#[must_use]
pub fn picture(app: &mut App) -> Vec<[u8; 4]> {
    let mut before = shaders(app);
    loop {
        app.update();
        let after = shaders(app);
        // In a frame that asked for a shader, what needs it may be missing.
        if after.is_some() && after == before {
            break;
        }
        before = after;
    }
    let paper = app.world().resource::<Paper>().0.clone();
    copy(app.sub_app(RenderApp).world(), &paper)
}

/// Copies what was drawn and waits for the copy. The graphics card makes it after all that it was given before, so after
/// the last frame. A driver that draws without a card can take a minute for that.
fn copy(world: &World, paper: &Handle<Image>) -> Vec<[u8; 4]> {
    let images = world.resource::<RenderAssets<GpuImage>>();
    let image = images.get(paper).expect("the last frame drew on it");
    let row = u32::try_from(RenderDevice::align_copy_bytes_per_row(SIDE as usize * 4)).ok();
    assert_eq!(row, Some(SIDE * 4), "nothing stands between two rows");
    let device = world.resource::<RenderDevice>();
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("picture"),
        size: u64::from(SIDE * SIDE * 4),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let to = TexelCopyBufferInfo {
        buffer: &buffer,
        layout: TexelCopyBufferLayout {
            bytes_per_row: row,
            ..TexelCopyBufferLayout::default()
        },
    };
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
    let size = image.texture_descriptor.size;
    encoder.copy_texture_to_buffer(image.texture.as_image_copy(), to, size);
    world.resource::<RenderQueue>().submit([encoder.finish()]);
    let bytes = buffer.slice(..);
    bytes.map_async(MapMode::Read, |copied| copied.expect("the copy is made"));
    device
        .poll(PollType::wait_indefinitely())
        .expect("the graphics card finishes its work");
    let bytes = bytes.get_mapped_range().expect("the copy is there");
    bytes.as_chunks().0.to_vec()
}

/// Takes every shader that a frame asked for into the cache, and waits for those that are being compiled. Gives the
/// number of all shaders that were asked for, or nothing when one of them has yet to be loaded.
fn shaders(app: &mut App) -> Option<usize> {
    let world = app.sub_app_mut(RenderApp).world_mut();
    let mut cache = world.resource_mut::<PipelineCache>();
    // A frame asks for a shader after the point where Bevy takes new ones into the cache, as it does when the number
    // of samples changes and every shader is asked for anew. Those that it asked for in this frame are still outside
    // of it, so they are neither counted nor waited for, and the picture would be of a frame that has none of them.
    // Bevy brings them in itself, but only in the next frame.
    cache.process_queue();
    let waiting: Vec<_> = cache.waiting_pipelines().collect();
    for id in &waiting {
        // It waits for any kind. Bevy has this function under the name of one kind only.
        let told = cache.pipelines().nth(*id).map(|pipeline| {
            let (label, defs) = match &pipeline.descriptor {
                PipelineDescriptor::RenderPipelineDescriptor(descriptor) => (
                    descriptor.label.clone(),
                    descriptor
                        .fragment
                        .as_ref()
                        .map(|fragment| format!("{:?}", fragment.shader_defs)),
                ),
                PipelineDescriptor::ComputePipelineDescriptor(descriptor) => {
                    (descriptor.label.clone(), Some(format!("{:?}", descriptor.shader_defs)))
                }
                PipelineDescriptor::MeshPipelineDescriptor(descriptor) => (
                    descriptor.label.clone(),
                    descriptor
                        .fragment
                        .as_ref()
                        .map(|fragment| format!("{:?}", fragment.shader_defs)),
                ),
            };
            (label, defs.unwrap_or_else(|| String::from("without a fragment")))
        });
        let began = std::time::Instant::now();
        cache.block_on_render_pipeline(CachedRenderPipelineId::new(*id));
        println!(
            "PIPELINE {:.3} {} {}",
            began.elapsed().as_secs_f32(),
            told.as_ref().map_or(String::from("?"), |(label, _)| {
                label.clone().unwrap_or_default().to_string()
            }),
            told.as_ref().map_or(String::from("?"), |(_, defs)| defs.clone()),
        );
    }
    waiting.is_empty().then(|| cache.pipelines().count())
}

/// Whether there is a graphics card, or a driver that draws without one. Bevy stops the program when there is none.
fn can_draw() -> bool {
    let settings = WgpuSettings::default();
    let Some(backends) = settings.backends else {
        return false;
    };
    let instance = Instance::new(InstanceDescriptor {
        backends,
        ..InstanceDescriptor::new_without_display_handle()
    });
    let options = RequestAdapterOptions::default();
    block_on(instance.request_adapter(&options)).is_ok()
}

/// The `main` of a test program with this one test that draws. It is one test, because each app compiles its shaders anew.
///
/// On a machine without a graphics driver the program has another test in its place, whose name says that nothing was drawn.
/// So a list of the tests that passed shows whether something was checked.
pub fn main(name: &str, test: fn()) -> ExitCode {
    let can_draw = can_draw();
    let name = if can_draw {
        name
    } else {
        "all_left_out_because_there_is_no_graphics_driver"
    };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let has = |word: &str| words.iter().any(|one| one == word);
    if has("--list") {
        // It is not one that has to be asked for.
        if !has("--ignored") {
            println!("{name}: test");
        }
        return ExitCode::SUCCESS;
    }
    let mut names = words.iter().filter(|word| !word.starts_with('-'));
    let first = names.next();
    if can_draw && first.is_none_or(|first| names.chain([first]).any(|one| name.contains(one))) {
        test();
    }
    ExitCode::SUCCESS
}
