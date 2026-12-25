// SPDX-License-Identifier: GPL-3.0-only

//! Pictures that go to memory, for checks that need no window.

use bevy::app::{App, PostStartup};
use bevy::asset::{Assets, RenderAssetUsages};
use bevy::camera::RenderTarget;
use bevy::ecs::entity::Entity;
use bevy::ecs::observer::On;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::image::Image;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::render_resource::{TextureFormat, TextureUsages};

use crate::draw::Eye;

/// The last picture that was drawn into memory. It is there some frames after it was drawn.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct Picture {
    number: u64,
    width: u32,
    pixels: Vec<[u8; 4]>,
}

impl Picture {
    /// How many pictures have come. Before the first one it is 0, and there is no pixel.
    #[must_use]
    pub const fn number(&self) -> u64 {
        self.number
    }

    /// Every pixel with its place from the left and from the top: red, green, blue and alpha, as a
    /// screen gets them.
    pub fn pixels(&self) -> impl Iterator<Item = ([u32; 2], [u8; 4])> {
        let places = (0..).flat_map(|y| (0..self.width).map(move |x| [x, y]));
        places.zip(self.pixels.iter().copied())
    }
}

/// How large the pictures are.
#[derive(Resource, Clone, Copy)]
// state: presentation
struct Size {
    width: u32,
    height: u32,
}

/// The rows of a texture that was copied begin at multiples of this many bytes.
const ROW: usize = 256;
const PIXEL: usize = 4;

/// Turns the camera to a picture in memory.
pub fn add(app: &mut App, width: u32, height: u32) {
    app.init_resource::<Picture>()
        .insert_resource(Size { width, height })
        .add_systems(PostStartup, turn);
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn turn(
    mut commands: Commands<'_, '_>,
    mut images: ResMut<'_, Assets<Image>>,
    size: Res<'_, Size>,
    eye: Query<'_, '_, Entity, With<Eye>>,
) {
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut image = Image::new_target_texture(size.width, size.height, format, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let image = images.add(image);
    for eye in &eye {
        let target = RenderTarget::Image(image.clone().into());
        commands.entity(eye).insert(target);
    }
    commands.spawn(Readback::texture(image)).observe(take);
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn take(copy: On<'_, '_, ReadbackComplete>, size: Res<'_, Size>, mut picture: ResMut<'_, Picture>) {
    let row = size.width as usize * PIXEL;
    let rows = copy.data.chunks(row.next_multiple_of(ROW));
    let pixels = rows.flat_map(|bytes| bytes[..row].as_chunks::<PIXEL>().0);
    picture.pixels = pixels.copied().collect();
    picture.width = size.width;
    picture.number += 1;
}
