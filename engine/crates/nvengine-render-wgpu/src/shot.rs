// SPDX-License-Identifier: GPL-3.0-only

//! A small picture of what the camera sees, for the save of that moment.
//!
//! It is taken when the picture is done and before the menus come on top of it. The graphics card makes it smaller and copies it,
//! and nobody waits for that: some frames later it is in the memory.

use std::io::Cursor;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

use bevy::app::App;
use bevy::asset::RenderAssetUsages;
use bevy::core_pipeline::Core3d;
use bevy::core_pipeline::schedule::Core3dSystems;
use bevy::core_pipeline::upscaling::upscaling;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::ecs::system::{Query, Res, ResMut};
use bevy::image::{Image, ImageFormat};
use bevy::render::render_resource::{
    Buffer, BufferDescriptor, BufferUsages, Extent3d, FilterMode, MapMode, TexelCopyBufferInfo,
    TexelCopyBufferLayout, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
    TextureViewDescriptor,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::sync_world::RenderEntity;
use bevy::render::view::ViewTarget;
use bevy::render::{Extract, ExtractSchedule, RenderApp};
use nvengine_wgpu_seam::SceneCamera;
use wgpu::util::{TextureBlitter, TextureBlitterBuilder};

/// So many pixels wide is such a picture at most. It has the shape of the picture that the player sees.
const WIDTH: u32 = 640;

/// The colours of the picture, as a file has them.
const FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;
const PIXEL: usize = 4;

/// Asks for small pictures of what the camera sees, and has the last one.
#[derive(Resource, Debug)]
// state: presentation
pub struct Shots {
    /// How often somebody asked.
    asked: u32,
    sends: Sender<(u32, Shot)>,
    done: Mutex<Receiver<(u32, Shot)>>,
}

impl Default for Shots {
    fn default() -> Self {
        let (sends, done) = channel();
        Self {
            asked: 0,
            sends,
            done: Mutex::new(done),
        }
    }
}

impl Shots {
    /// Asks for a picture of the next frame that is drawn. One that was asked for before and is not there yet does not come.
    pub const fn ask(&mut self) {
        self.asked = self.asked.wrapping_add(1);
    }

    /// The picture that was asked for last, when it is there. It is given once.
    #[must_use]
    pub fn take(&self) -> Option<Shot> {
        let done = self.done.lock().ok()?;
        let mut all = done.try_iter();
        all.find_map(|(asked, shot)| (asked == self.asked).then_some(shot))
    }
}

/// A small picture of what the camera saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shot {
    size: [u32; 2],
    /// Red, green, blue and alpha of every pixel, from the left above.
    pixels: Vec<u8>,
}

impl Shot {
    /// How many pixels it is wide and high.
    #[must_use]
    pub const fn size(&self) -> [u32; 2] {
        self.size
    }

    /// Every pixel, row by row from above: red, green, blue and alpha, as a screen gets them.
    pub fn pixels(&self) -> impl Iterator<Item = [u8; PIXEL]> {
        self.pixels.as_chunks::<PIXEL>().0.iter().copied()
    }

    /// The bytes of a JPEG file with this picture. That takes a few milliseconds, so no frame does it.
    #[must_use]
    pub fn jpeg(self) -> Option<Vec<u8>> {
        let [width, height] = self.size;
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let usages = RenderAssetUsages::MAIN_WORLD;
        let image = Image::new(size, TextureDimension::D2, self.pixels, FORMAT, usages);
        // A JPEG has no alpha.
        let image = image.try_into_dynamic().ok()?.to_rgb8();
        let mut bytes = Cursor::new(Vec::new());
        let format = ImageFormat::Jpeg.as_image_crate_format()?;
        image.write_to(&mut bytes, format).ok()?;
        Some(bytes.into_inner())
    }
}

/// When the small picture is taken, in [`Core3d`]: after everything that belongs to the picture of the world. Whoever draws
/// something on top of that comes after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TakesShot;

/// What the side that draws knows of [`Shots`].
#[derive(Resource)]
// state: presentation
struct Asked {
    /// How often somebody did, and which of those was answered.
    times: u32,
    answered: u32,
    camera: Option<Entity>,
    sends: Sender<(u32, Shot)>,
    /// What makes a picture smaller. It is made with the first one.
    shrinks: Option<TextureBlitter>,
}

/// Lets somebody ask for small pictures.
pub fn add(app: &mut App) {
    let shots = Shots::default();
    let asked = Asked {
        times: 0,
        answered: 0,
        camera: None,
        sends: shots.sends.clone(),
        shrinks: None,
    };
    app.insert_resource(shots);
    app.sub_app_mut(RenderApp)
        .insert_resource(asked)
        .add_systems(ExtractSchedule, hear)
        .add_systems(
            Core3d,
            take.in_set(TakesShot)
                .after(Core3dSystems::PostProcess)
                .before(upscaling),
        );
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn hear(
    shots: Extract<'_, '_, Res<'_, Shots>>,
    cameras: Extract<'_, '_, Query<'_, '_, RenderEntity, With<SceneCamera>>>,
    mut asked: ResMut<'_, Asked>,
) {
    asked.times = shots.asked;
    asked.camera = cameras.iter().next();
}

/// Copies the picture of this frame when somebody asked for one.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn take(
    view: ViewQuery<'_, '_, &ViewTarget>,
    device: Res<'_, RenderDevice>,
    mut asked: ResMut<'_, Asked>,
    mut context: RenderContext<'_, '_>,
) {
    let asked = &mut *asked;
    if asked.times == asked.answered || asked.camera != Some(view.entity()) {
        return;
    }
    asked.answered = asked.times;
    let target = view.into_inner();
    let from = target.main_texture().size();
    let sizes = steps([from.width, from.height]);
    let [width, height] = *sizes.last().expect("there is one step at least");
    let shrinks = asked.shrinks.get_or_insert_with(|| {
        let shrinks = TextureBlitterBuilder::new(device.wgpu_device(), FORMAT);
        shrinks.sample_type(FilterMode::Linear).build()
    });

    let mut last = None;
    for [width, height] in sizes {
        let small = device.create_texture(&TextureDescriptor {
            label: Some("small picture"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = small.create_view(&TextureViewDescriptor::default());
        let before = last.as_ref().map(|(_, view)| view);
        let from = before.unwrap_or_else(|| target.main_texture_view());
        shrinks.copy(device.wgpu_device(), context.command_encoder(), from, &view);
        last = Some((small, view));
    }
    let Some((small, _)) = last else {
        return;
    };

    let row = width as usize * PIXEL;
    let whole_row = RenderDevice::align_copy_bytes_per_row(row);
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("small picture"),
        size: whole_row as u64 * u64::from(height),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let to = TexelCopyBufferInfo {
        buffer: &buffer,
        layout: TexelCopyBufferLayout {
            bytes_per_row: u32::try_from(whole_row).ok(),
            ..TexelCopyBufferLayout::default()
        },
    };
    let encoder = context.command_encoder();
    encoder.copy_texture_to_buffer(small.as_image_copy(), to, small.size());
    let (sends, number, copy) = (asked.sends.clone(), asked.times, buffer.clone());
    encoder.map_buffer_on_submit(&buffer, MapMode::Read, .., move |done| {
        if let Some(pixels) = done.ok().and_then(|()| read(&copy, row, whole_row)) {
            let size = [width, height];
            // Nobody waits for it any more when the program ends.
            let _ = sends.send((number, Shot { size, pixels }));
        }
    });
}

/// The rows of a picture without what is between them.
fn read(buffer: &Buffer, row: usize, whole_row: usize) -> Option<Vec<u8>> {
    let bytes = buffer.slice(..).get_mapped_range().ok()?;
    let rows = bytes.chunks(whole_row);
    Some(rows.flat_map(|bytes| &bytes[..row]).copied().collect())
}

/// The sizes on the way to the small picture. No step is less than half of the one before, because a pixel is made from the four
/// that are next to it, and with a longer step some would count for nothing.
fn steps(from: [u32; 2]) -> Vec<[u32; 2]> {
    let [width, height] = from.map(|side| side.max(1));
    let small = width.min(WIDTH);
    let high = (u64::from(height) * u64::from(small) / u64::from(width)).max(1);
    let small = [small, u32::try_from(high).unwrap_or(height)];
    let mut all = Vec::new();
    let mut now = [width, height];
    loop {
        let half = now.map(|side| side.div_ceil(2));
        if half[0] <= small[0] {
            all.push(small);
            return all;
        }
        all.push(half);
        now = half;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_to_the_small_picture_leaves_no_pixel_out() {
        assert_eq!(steps([2560, 1440]), [[1280, 720], [640, 360]]);
        assert_eq!(steps([1280, 720]), [[640, 360]]);
        assert_eq!(steps([1920, 1080]), [[960, 540], [640, 360]]);
        assert_eq!(steps([3440, 1440]).last(), Some(&[640, 267]));
        // A small one stays as it is, and one without a size is no fault.
        assert_eq!(steps([320, 200]), [[320, 200]]);
        assert_eq!(steps([0, 0]), [[1, 1]]);
        assert_eq!(steps([4000, 1]).last(), Some(&[640, 1]));
    }

    #[test]
    fn a_picture_becomes_a_file_that_can_be_read() {
        let shot = Shot {
            size: [16, 9],
            pixels: [200, 40, 40, 255].repeat(16 * 9),
        };
        let bytes = shot.jpeg().unwrap();
        assert!(bytes.starts_with(&[0xff, 0xd8, 0xff]), "{:x?}", &bytes[..4]);
    }

    #[test]
    fn only_the_picture_that_was_asked_for_last_comes_and_once() {
        let mut shots = Shots::default();
        let shot = |light| Shot {
            size: [1, 1],
            pixels: vec![light; 4],
        };
        shots.ask();
        shots.ask();
        assert_eq!(shots.take(), None);
        for (number, light) in [(1, 10), (2, 20)] {
            shots.sends.send((number, shot(light))).unwrap();
        }
        assert_eq!(shots.take(), Some(shot(20)));
        assert_eq!(shots.take(), None);
    }
}
