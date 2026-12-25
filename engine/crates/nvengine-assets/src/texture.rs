// SPDX-License-Identifier: GPL-3.0-only

//! Textures as engine assets, and what stands in for one.

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use wgpu_types::{Extent3d, TextureDimension, TextureFormat};

use crate::convert::EngineAsset;

/// What the numbers in a texture are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureKind {
    /// Colours, stored as sRGB. The graphics card turns them into linear light when it reads them.
    Colour,
    /// Directions, masks and other values, which are used as they are stored.
    Values,
}

/// A texture of `levels` levels whose bytes follow each other, the largest level first.
pub(crate) fn image(
    width: u32,
    height: u32,
    levels: u32,
    format: TextureFormat,
    bytes: Vec<u8>,
) -> Image {
    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let usage = RenderAssetUsages::default();
    let mut image = Image::new_uninit(size, TextureDimension::D2, format, usage);
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(bytes);
    // `nvdata-nif` does not read whether a part repeats its texture, so all of them do.
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler.set_address_mode(ImageAddressMode::Repeat);
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

/// The side of the placeholder for colours, and of one of its squares, in pixels.
const SIDE: u32 = 8;
const SQUARE: u32 = 4;

impl EngineAsset for Image {
    type Kind = TextureKind;
    type Needs = ();

    /// Squares of magenta and black for colours, which nobody mistakes for a texture of a mod. For
    /// values it is a direction straight out of the surface, because squares would be read as a
    /// shape: there the light looks flat and only the report names the file.
    fn placeholder(kind: TextureKind) -> Self {
        match kind {
            TextureKind::Colour => {
                let colour = |at: u32| {
                    let (x, y) = (at % SIDE / SQUARE, at / SIDE / SQUARE);
                    if (x + y).is_multiple_of(2) {
                        [255, 0, 255, 255]
                    } else {
                        [0, 0, 0, 255]
                    }
                };
                let bytes = (0..SIDE * SIDE).flat_map(colour).collect();
                image(SIDE, SIDE, 1, TextureFormat::Rgba8UnormSrgb, bytes)
            }
            TextureKind::Values => {
                let out = vec![128, 128, 255, 255];
                image(1, 1, 1, TextureFormat::Rgba8Unorm, out)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_placeholder_for_colours_has_squares_of_two_colours() {
        let image = Image::placeholder(TextureKind::Colour);
        let bytes = image.data.unwrap();
        assert_eq!(bytes.len(), 8 * 8 * 4);
        let pixel = |x: usize, y: usize| &bytes[(y * 8 + x) * 4..][..4];
        assert_eq!(pixel(0, 0), [255, 0, 255, 255]);
        assert_eq!(pixel(4, 0), [0, 0, 0, 255]);
        assert_eq!(pixel(7, 7), pixel(0, 0));
    }

    #[test]
    fn the_placeholder_for_values_changes_no_direction_and_is_not_read_as_a_colour() {
        let image = Image::placeholder(TextureKind::Values);
        assert_eq!(image.data.unwrap(), [128, 128, 255, 255]);
        assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba8Unorm);
    }
}
