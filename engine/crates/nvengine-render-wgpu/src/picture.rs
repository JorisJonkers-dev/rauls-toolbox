// SPDX-License-Identifier: GPL-3.0-only

//! Pictures that go to memory, for checks that need no window.

use bevy::app::{App, First, PostStartup};
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::{Camera, RenderTarget};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Res, Single};
use bevy::ecs::world::World;
use bevy::image::Image;
use bevy::render::RenderApp;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    BufferDescriptor, BufferUsages, CachedPipelineState, CachedRenderPipelineId,
    CommandEncoderDescriptor, MapMode, PipelineCache, PollType, TexelCopyBufferInfo,
    TexelCopyBufferLayout, TextureFormat, TextureUsages,
};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::texture::GpuImage;
use bevy::shader::ShaderCacheError;
use nvengine_wgpu_seam::SceneCamera;

use crate::figures;
use crate::flow::draw_after_the_game;

/// What was drawn into memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    width: u32,
    pixels: Vec<[u8; 4]>,
}

impl Picture {
    /// Draws what the app shows now, and waits for the picture. It is of a frame that began after this
    /// call, however slow the graphics card is.
    ///
    /// From then on the app draws after the game and not beside it ([`draw_after_the_game`]).
    ///
    /// The app takes one update for it, and more when the frame needs a shader that is not there yet or somebody is seen in
    /// a skin for the first time. What the app has not loaded is not in the picture.
    ///
    /// # Panics
    /// When the pictures of the app do not go to [`Target::Memory`](crate::Target::Memory), when a shader cannot be compiled, and
    /// when the graphics card stops.
    #[must_use]
    pub fn of(app: &mut App) -> Self {
        Self::after(app, |app| {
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
            if figures::is_both(app.world()) {
                app.update();
            }
        })
    }

    /// Draws one frame as a window shows it: the app takes one update, and what needs a shader that is not there yet is
    /// missing.
    ///
    /// # Panics
    /// Like [`Picture::of`].
    #[must_use]
    pub fn at_once(app: &mut App) -> Self {
        Self::after(app, App::update)
    }

    /// Copies a picture as the last update left it, such as one that a camera drew for a menu.
    ///
    /// # Panics
    /// When the app draws beside the game ([`draw_beside_the_game`](crate::draw_beside_the_game)), when it is not on the graphics card, when it has another format than four bytes for a pixel, and when the graphics card
    /// stops.
    #[must_use]
    pub fn copy_of(app: &App, image: &Handle<Image>) -> Self {
        copy(app.sub_app(RenderApp).world(), image)
    }

    /// The picture that the last of these updates draws.
    fn after(app: &mut App, updates: impl FnOnce(&mut App)) -> Self {
        draw_after_the_game(app);
        app.world_mut().resource_mut::<Paper>().wanted = true;
        updates(app);
        let mut paper = app.world_mut().resource_mut::<Paper>();
        paper.wanted = false;
        let image = paper.image.clone();
        copy(app.sub_app(RenderApp).world(), &image)
    }

    /// Every pixel with its place from the left and from the top: red, green, blue and alpha, as a
    /// screen gets them.
    pub fn pixels(&self) -> impl Iterator<Item = ([u32; 2], [u8; 4])> {
        let places = (0..).flat_map(|y| (0..self.width).map(move |x| [x, y]));
        places.zip(self.pixels.iter().copied())
    }
}

/// What the camera draws on.
#[derive(Resource)]
// state: presentation
struct Paper {
    image: Handle<Image>,
    /// Whether the camera draws.
    wanted: bool,
}

const FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;
const PIXEL: usize = 4;

/// Turns the camera to a picture in memory. It draws only when a picture is asked for.
pub fn add(app: &mut App, width: u32, height: u32) {
    let mut image = Image::new_target_texture(width, height, FORMAT, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let wanted = false;
    app.insert_resource(Paper { image, wanted })
        .add_systems(PostStartup, turn)
        .add_systems(First, look);
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn turn(
    mut commands: Commands<'_, '_>,
    paper: Res<'_, Paper>,
    eye: Single<'_, '_, Entity, With<SceneCamera>>,
) {
    let target = RenderTarget::Image(paper.image.clone().into());
    commands.entity(*eye).insert(target);
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn look(paper: Res<'_, Paper>, mut eye: Single<'_, '_, &mut Camera, With<SceneCamera>>) {
    eye.is_active = paper.wanted;
}

/// Waits for the shaders that are being compiled. Gives the number of all shaders that were asked for, or
/// nothing when one of them has yet to be loaded or was not looked at.
fn shaders(app: &mut App) -> Option<usize> {
    let world = app.sub_app_mut(RenderApp).world_mut();
    let mut cache = world.resource_mut::<PipelineCache>();
    let waiting: Vec<_> = cache.waiting_pipelines().collect();
    for id in &waiting {
        // It waits for any kind. Bevy has this function under the name of one kind only.
        cache.block_on_render_pipeline(CachedRenderPipelineId::new(*id));
    }
    for pipeline in cache.pipelines() {
        if let CachedPipelineState::Err(
            error @ (ShaderCacheError::ProcessShaderError(_)
            | ShaderCacheError::CreateShaderModule(_)),
        ) = &pipeline.state
        {
            // What it draws would be missing from the picture, without a word.
            panic!("{error}");
        }
    }
    static ROUNDS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    if waiting.is_empty() {
        ROUNDS.store(0, std::sync::atomic::Ordering::Relaxed);
    } else if ROUNDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) > 4000 {
        use bevy::render::render_resource::PipelineDescriptor;
        let mut said = String::new();
        for id in &waiting {
            let Some(pipeline) = cache.pipelines().nth(*id) else {
                continue;
            };
            let (label, shaders) = match &pipeline.descriptor {
                PipelineDescriptor::RenderPipelineDescriptor(d) => (
                    d.label.clone(),
                    vec![Some(d.vertex.shader.clone()), d.fragment.as_ref().map(|f| f.shader.clone())],
                ),
                PipelineDescriptor::ComputePipelineDescriptor(d) => (d.label.clone(), vec![Some(d.shader.clone())]),
                PipelineDescriptor::MeshPipelineDescriptor(d) => (d.label.clone(), vec![Some(d.mesh.shader.clone())]),
            };
            let state = match &pipeline.state {
                CachedPipelineState::Err(error) => format!("{error}"),
                CachedPipelineState::Queued => String::from("queued"),
                CachedPipelineState::Creating(_) => String::from("creating"),
                CachedPipelineState::Ok(_) => String::from("ok"),
            };
            said += &format!("STUCK {label:?} {state} {shaders:?}\n");
        }
        let all = app.world().resource::<Assets<bevy::shader::Shader>>();
        let there: std::collections::HashSet<String> =
            all.iter().map(|(_, shader)| format!("{:?}", shader.import_path)).collect();
        for (id, shader) in all.iter() {
            said += &format!("SHADER {id:?} path={} name={:?}\n", shader.path, shader.import_path);
            for import in &shader.imports {
                if !there.contains(&format!("{import:?}")) {
                    said += &format!("MISSING {import:?} for {}\n", shader.path);
                }
            }
        }
        panic!("{said}");
    }
    waiting.is_empty().then(|| cache.pipelines().count())
}

/// Copies the picture that the last update drew.
fn copy(world: &World, image: &Handle<Image>) -> Picture {
    let images = world.resource::<RenderAssets<GpuImage>>();
    let image = images.get(image).expect("the last update drew on it");
    let size = image.texture_descriptor.size;
    let row = size.width as usize * PIXEL;
    let whole_row = RenderDevice::align_copy_bytes_per_row(row);
    let device = world.resource::<RenderDevice>();
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("picture"),
        size: whole_row as u64 * u64::from(size.height),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
    let to = TexelCopyBufferInfo {
        buffer: &buffer,
        layout: TexelCopyBufferLayout {
            bytes_per_row: u32::try_from(whole_row).ok(),
            ..TexelCopyBufferLayout::default()
        },
    };
    encoder.copy_texture_to_buffer(image.texture.as_image_copy(), to, size);
    // The graphics card does this after all that it was given before, so after the frame.
    world.resource::<RenderQueue>().submit([encoder.finish()]);
    let bytes = buffer.slice(..);
    bytes.map_async(MapMode::Read, |copied| copied.expect("the copy is made"));
    device
        .poll(PollType::wait_indefinitely())
        .expect("the graphics card finishes its work");
    let bytes = bytes.get_mapped_range().expect("the copy is there");
    let rows = bytes.chunks(whole_row);
    let pixels = rows.flat_map(|bytes| bytes[..row].as_chunks::<PIXEL>().0);
    Picture {
        width: size.width,
        pixels: pixels.copied().collect(),
    }
}
