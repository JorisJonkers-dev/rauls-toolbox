// SPDX-License-Identifier: GPL-3.0-only

//! Textures as engine assets, and what stands in for one.

use std::time::Duration;

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use nvengine_world::Portion;
use wgpu_types::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

use crate::convert::EngineAsset;

/// What the numbers in a texture are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureKind {
    /// Colours, stored as sRGB. The graphics card turns them into linear light when it reads them.
    Colour,
    /// Directions, masks and other values, which are used as they are stored. A file with one channel can
    /// come as a texture with one, which a shader reads as red, and one with two as red and green. Signed
    /// numbers come with 0 in the middle, like all others.
    Values,
    /// The same as [`TextureKind::Colour`], with edges beyond which it does not repeat.
    ColourTo(Edges),
    /// The same as [`TextureKind::Values`], with such edges.
    ValuesTo(Edges),
    /// The picture of the surroundings: colours on the six sides of a cube, one after the other. A file
    /// with one side is refused. The sides are as the file has them, so whoever looks one up needs a
    /// direction in the axes of the game, where Z is up.
    Surroundings,
    /// The picture with the letters of a font, for those that are drawn much larger than they are in it. It has more pixels, the
    /// edges of its letters are narrow, and there is less of a glow around them.
    LargeLetters,
    /// The same as [`TextureKind::Colour`] with a soft dark shade behind everything in it, for thin lines and letters that are seen
    /// over any place. It does not repeat.
    Shaded,
}

/// Whether a texture goes on beyond its edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Edges {
    /// It repeats to the left and the right.
    pub across: bool,
    /// It repeats up and down.
    pub down: bool,
}

impl Edges {
    /// It repeats both ways.
    pub const REPEAT: Self = Self {
        across: true,
        down: true,
    };
}

impl TextureKind {
    /// Colours with these edges. There is one kind for each, so that a texture is loaded once.
    #[must_use]
    pub fn colours(edges: Edges) -> Self {
        if edges == Edges::REPEAT {
            Self::Colour
        } else {
            Self::ColourTo(edges)
        }
    }

    /// Values with these edges.
    #[must_use]
    pub fn values(edges: Edges) -> Self {
        if edges == Edges::REPEAT {
            Self::Values
        } else {
            Self::ValuesTo(edges)
        }
    }

    /// Whether its numbers are colours, which the graphics card turns into linear light.
    #[must_use]
    pub const fn is_colour(self) -> bool {
        !matches!(self, Self::Values | Self::ValuesTo(_))
    }

    const fn edges(self) -> Edges {
        match self {
            Self::Colour | Self::Values => Edges::REPEAT,
            Self::ColourTo(edges) | Self::ValuesTo(edges) => edges,
            // Between two sides nothing repeats, and beyond the letters there is nothing.
            Self::Surroundings | Self::LargeLetters | Self::Shaded => Edges {
                across: false,
                down: false,
            },
        }
    }
}

/// The sides of a cube.
pub(crate) const SIDES: u32 = 6;

/// A texture of `levels` levels whose bytes follow each other, the largest level first. That of the
/// surroundings has all levels of one side and then those of the next.
pub(crate) fn image(
    kind: TextureKind,
    width: u32,
    height: u32,
    levels: u32,
    format: TextureFormat,
    bytes: Vec<u8>,
) -> Image {
    let cube = kind == TextureKind::Surroundings;
    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: if cube { SIDES } else { 1 },
    };
    // The pixels go to the graphics card and are gone here. Otherwise all of them would be copied while the game waits.
    let usage = RenderAssetUsages::RENDER_WORLD;
    let mut image = Image::new_uninit(size, TextureDimension::D2, format, usage);
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(bytes);
    let edges = kind.edges();
    let mode = |repeats| {
        if repeats {
            ImageAddressMode::Repeat
        } else {
            ImageAddressMode::ClampToEdge
        }
    };
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode(edges.across),
        address_mode_v: mode(edges.down),
        address_mode_w: mode(edges.across && edges.down),
        ..ImageSamplerDescriptor::linear()
    });
    if cube {
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            ..TextureViewDescriptor::default()
        });
    }
    image
}

/// How many bytes a picture has with all its levels and sides, also when its pixels are only on the graphics card.
#[must_use]
pub fn bytes_of(image: &Image) -> u64 {
    let texture = &image.texture_descriptor;
    let (wide, high) = texture.format.block_dimensions();
    let block = texture.format.block_copy_size(None).unwrap_or(0);
    let levels = (0..texture.mip_level_count).map(|level| {
        let size = texture.size.mip_level_size(level, texture.dimension);
        let blocks = size.width.div_ceil(wide) * size.height.div_ceil(high);
        u64::from(blocks) * u64::from(block * size.depth_or_array_layers)
    });
    levels.sum()
}

/// How long a texture of no size takes on its way to the card. In a place far away with 1000 of them, on a Ryzen 7 5800X3D, that
/// was as long as their bytes.
const LATER: Duration = Duration::from_micros(100);
/// The side of the placeholder for colours, and of one of its squares, in pixels.
const SIDE: u32 = 8;
const SQUARE: u32 = 4;

impl EngineAsset for Image {
    type Kind = TextureKind;
    type Needs = ();

    fn later(&self) -> Duration {
        LATER + Portion::on_the_way(self.data.as_ref().map_or(0, Vec::len))
    }

    /// Squares of magenta and black for colours, which nobody mistakes for a texture of a mod. For
    /// values it is a direction straight out of the surface, because squares would be read as a
    /// shape: there the light looks flat and only the report names the file. Surroundings are magenta
    /// on all sides.
    fn placeholder(kind: TextureKind) -> Self {
        match kind {
            TextureKind::Colour
            | TextureKind::ColourTo(_)
            | TextureKind::LargeLetters
            | TextureKind::Shaded => {
                let colour = |at: u32| {
                    let (x, y) = (at % SIDE / SQUARE, at / SIDE / SQUARE);
                    if (x + y).is_multiple_of(2) {
                        [255, 0, 255, 255]
                    } else {
                        [0, 0, 0, 255]
                    }
                };
                let bytes = (0..SIDE * SIDE).flat_map(colour).collect();
                image(kind, SIDE, SIDE, 1, TextureFormat::Rgba8UnormSrgb, bytes)
            }
            TextureKind::Values | TextureKind::ValuesTo(_) => {
                let out = vec![128, 128, 255, 255];
                image(kind, 1, 1, 1, TextureFormat::Rgba8Unorm, out)
            }
            TextureKind::Surroundings => {
                let magenta = [255, 0, 255, 255].repeat(SIDES as usize);
                image(kind, 1, 1, 1, TextureFormat::Rgba8UnormSrgb, magenta)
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

    #[test]
    fn a_picture_has_as_many_bytes_as_its_pixels_also_without_them() {
        // Blocks of 4 by 4 pixels with 8 bytes: 3 by 2 of them, 2 by 1, and one for each of the two smallest levels.
        let format = TextureFormat::Bc1RgbaUnorm;
        let mut squeezed = image(TextureKind::Values, 12, 7, 4, format, vec![0; 10 * 8]);
        assert_eq!(bytes_of(&squeezed), 80);
        squeezed.data = None;
        assert_eq!(bytes_of(&squeezed), 80);
        let sides = Image::placeholder(TextureKind::Surroundings);
        assert_eq!(bytes_of(&sides), 6 * 4);
    }

    #[test]
    fn the_placeholder_for_the_surroundings_has_six_sides() {
        let image = Image::placeholder(TextureKind::Surroundings);
        assert_eq!(image.texture_descriptor.size.depth_or_array_layers, SIDES);
        assert_eq!(image.data.unwrap(), [255, 0, 255, 255].repeat(6));
    }
}
