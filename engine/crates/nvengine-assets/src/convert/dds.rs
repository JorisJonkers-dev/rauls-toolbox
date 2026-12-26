// SPDX-License-Identifier: GPL-3.0-only

//! Textures from DDS files. `nvdata-dds` reads them.

use bevy::image::Image;
use nvdata_dds::{
    DdsError, Format, HEADER_LEN, Layout, TextureHeader, decode_image, decode_texture,
    read_texture_header,
};
use wgpu_types::TextureFormat;

use super::{ConvertCtx, Converter};
use crate::texture::{SIDES, TextureKind, image};

/// The side of a block of a compressed texture. A graphics card refuses a compressed texture whose
/// sides are not a multiple of it.
const BLOCK: u32 = 4;

/// Reads `.dds` files.
///
/// Compressed blocks go to the graphics card as they are stored, with all levels. What a card cannot
/// take, which is an uncompressed layout of 16 or 24 bits, a compressed texture of an odd size and a
/// texture with the newer header, is unpacked to 32 bits here.
///
/// A file with six sides gives all of them for the surroundings, and its first side for any other use.
#[derive(Debug, Clone, Copy)]
pub struct DdsConverter;

const fn block_format(format: Format, colour: bool) -> TextureFormat {
    match (format, colour) {
        (Format::Bc1, true) => TextureFormat::Bc1RgbaUnormSrgb,
        (Format::Bc1, false) => TextureFormat::Bc1RgbaUnorm,
        (Format::Bc2, true) => TextureFormat::Bc2RgbaUnormSrgb,
        (Format::Bc2, false) => TextureFormat::Bc2RgbaUnorm,
        (Format::Bc3, true) => TextureFormat::Bc3RgbaUnormSrgb,
        (Format::Bc3, false) => TextureFormat::Bc3RgbaUnorm,
        // Two channels are never a colour, and there is no sRGB form of it.
        (Format::Bc5, _) => TextureFormat::Bc5RgUnorm,
    }
}

const fn plain_format(colour: bool) -> TextureFormat {
    if colour {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    }
}

fn convert(bytes: &[u8], kind: TextureKind) -> Result<Image, DdsError> {
    let header = match read_texture_header(bytes) {
        Ok(header) => header,
        // Only the largest level of these is read.
        Err(DdsError::Dx10Header) => {
            let level = decode_image(bytes)?;
            let (width, height) = (level.width(), level.height());
            let format = plain_format(kind.is_colour());
            return Ok(image(kind, width, height, 1, format, level.into_rgba()));
        }
        Err(error) => return Err(error),
    };
    let (format, data) = side(&header, bytes, kind)?;
    let (width, height, levels) = (header.width, header.height, header.mip_count);
    Ok(image(kind, width, height, levels, format, data))
}

/// The pixels of the side with which a file begins.
fn side(
    header: &TextureHeader,
    file: &[u8],
    kind: TextureKind,
) -> Result<(TextureFormat, Vec<u8>), DdsError> {
    let whole = header.width.is_multiple_of(BLOCK) && header.height.is_multiple_of(BLOCK);
    Ok(match header.layout {
        Layout::Block(format) if whole => {
            let stored = file[HEADER_LEN..][..header.data_bytes()].to_vec();
            (block_format(format, kind.is_colour()), stored)
        }
        _ => {
            let levels = decode_texture(file)?.into_iter();
            let pixels = levels.flat_map(nvdata_dds::Image::into_rgba).collect();
            (plain_format(kind.is_colour()), pixels)
        }
    })
}

/// The place of the second word of capabilities in a file, its bit for a file with six sides, and those
/// for each of them (claim C23 of `specs/nif/surfaces.md`).
const CAPABILITIES: std::ops::Range<usize> = 112..116;
const CUBE: u32 = 0x200;
const ALL_SIDES: u32 = 0xfc00;

/// The six sides of the surroundings, each with all its levels, in the order of the file.
fn surroundings(bytes: &[u8]) -> Result<Image, String> {
    let kind = TextureKind::Surroundings;
    let header = read_texture_header(bytes).map_err(|error| error.to_string())?;
    let capabilities = bytes
        .get(CAPABILITIES)
        .and_then(|word| word.try_into().ok());
    let capabilities = u32::from_le_bytes(capabilities.unwrap_or_default());
    if capabilities & CUBE == 0 {
        return Err("it has one side, and the surroundings need six".to_owned());
    }
    if capabilities & ALL_SIDES != ALL_SIDES {
        return Err("some of the six sides of the surroundings are missing".to_owned());
    }
    if header.width != header.height {
        return Err("the sides of the surroundings are not square".to_owned());
    }
    let (head, sides) = bytes.split_at(HEADER_LEN);
    let length = header.data_bytes();
    let mut pixels = Vec::new();
    let mut format = plain_format(true);
    for number in 0..SIDES as usize {
        let own = length
            .checked_mul(number)
            .and_then(|from| sides.get(from..from.checked_add(length)?));
        let own = own.ok_or("the file ends before the sixth side of the surroundings")?;
        // Each side reads like a file of its own.
        let file = [head, own].concat();
        let (read, side) = side(&header, &file, kind).map_err(|error| error.to_string())?;
        format = read;
        pixels.extend(side);
    }
    let (side, levels) = (header.width, header.mip_count);
    Ok(image(kind, side, side, levels, format, pixels))
}

impl Converter for DdsConverter {
    const EXTENSION: &'static str = "dds";
    type Out = Image;

    fn convert(bytes: &[u8], ctx: &ConvertCtx<TextureKind>) -> Result<Image, String> {
        if ctx.kind == TextureKind::Surroundings {
            return surroundings(bytes);
        }
        convert(bytes, ctx.kind).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use nvdata_dds::{EncodeOptions, Filter, Quality, encode};
    use nvdata_testkit::dds::{Layout as Plain, masked_file};
    use nvdata_testkit::image::gradient_rgba;
    use nvdata_testkit::rng::Rng;

    use wgpu_types::{TextureDataOrder, TextureViewDimension};

    use super::*;
    use crate::texture::Edges;

    fn packed(width: u32, height: u32, format: Format, mips: bool) -> Vec<u8> {
        let rgba = gradient_rgba(width as usize, height as usize);
        let picture = nvdata_dds::Image::new(width, height, rgba).unwrap();
        let options = EncodeOptions {
            format,
            mips,
            filter: Filter::Box,
            quality: Quality::Fast,
        };
        encode(&picture, &options).unwrap()
    }

    #[test]
    fn compressed_blocks_are_passed_on_as_they_are_stored_with_all_levels() {
        let file = packed(16, 8, Format::Bc3, true);
        let image = convert(&file, TextureKind::Colour).unwrap();
        let about = &image.texture_descriptor;
        assert_eq!((about.size.width, about.size.height), (16, 8));
        assert_eq!(about.mip_level_count, 5);
        assert_eq!(about.format, TextureFormat::Bc3RgbaUnormSrgb);
        assert_eq!(image.data.unwrap(), file[HEADER_LEN..]);
    }

    #[test]
    fn bytes_behind_the_last_level_are_left_out() {
        let mut file = packed(4, 4, Format::Bc1, false);
        let whole = file.len();
        file.extend_from_slice(b"more");
        let image = convert(&file, TextureKind::Colour).unwrap();
        assert_eq!(image.data.unwrap(), file[HEADER_LEN..whole]);
    }

    #[test]
    fn values_are_not_read_as_colours() {
        for (format, colour, values) in [
            (
                Format::Bc1,
                TextureFormat::Bc1RgbaUnormSrgb,
                TextureFormat::Bc1RgbaUnorm,
            ),
            (
                Format::Bc2,
                TextureFormat::Bc2RgbaUnormSrgb,
                TextureFormat::Bc2RgbaUnorm,
            ),
            (
                Format::Bc3,
                TextureFormat::Bc3RgbaUnormSrgb,
                TextureFormat::Bc3RgbaUnorm,
            ),
            (
                Format::Bc5,
                TextureFormat::Bc5RgUnorm,
                TextureFormat::Bc5RgUnorm,
            ),
        ] {
            let file = packed(4, 4, format, false);
            let format = |kind| convert(&file, kind).unwrap().texture_descriptor.format;
            assert_eq!(format(TextureKind::Colour), colour);
            assert_eq!(format(TextureKind::Values), values);
        }
    }

    #[test]
    fn an_uncompressed_texture_is_unpacked_level_by_level() {
        // Blue is the lowest byte of a stored pixel, and there is no alpha.
        let file = masked_file(2, 1, 2, &Plain::RGB888, |level, x, _| {
            0x0001_0203 + 0x10 * level + x
        });
        let image = convert(&file, TextureKind::Values).unwrap();
        let about = &image.texture_descriptor;
        assert_eq!(about.format, TextureFormat::Rgba8Unorm);
        assert_eq!(about.mip_level_count, 2);
        let expected = [1, 2, 3, 255, 1, 2, 4, 255, 1, 2, 0x13, 255];
        assert_eq!(image.data.unwrap(), expected);
    }

    #[test]
    fn a_compressed_texture_of_an_odd_size_is_unpacked() {
        let file = packed(6, 4, Format::Bc1, true);
        let image = convert(&file, TextureKind::Colour).unwrap();
        let about = &image.texture_descriptor;
        assert_eq!(about.format, TextureFormat::Rgba8UnormSrgb);
        assert_eq!((about.size.width, about.mip_level_count), (6, 3));
        assert_eq!(image.data.unwrap().len(), (6 * 4 + 3 * 2 + 1) * 4);
    }

    #[test]
    fn a_texture_with_the_newer_header_gives_its_largest_level() {
        let mut file = packed(8, 4, Format::Bc3, false);
        file[84..88].copy_from_slice(b"DX10");
        let mut extension = [0; 20];
        // BC7, and no block at all: every mode bit is zero, which reads as black.
        extension[0] = 98;
        file.splice(HEADER_LEN..HEADER_LEN, extension);
        file[HEADER_LEN + 20..].fill(0);
        let image = convert(&file, TextureKind::Colour).unwrap();
        assert_eq!(image.texture_descriptor.mip_level_count, 1);
        assert_eq!(image.data.unwrap().len(), 8 * 4 * 4);
    }

    /// Six sides of one size, each a picture of its own, with the bits for these of them.
    fn cube(side: u32, format: Format, bits: u32) -> Vec<u8> {
        let mut file = packed(side, side, format, true)[..HEADER_LEN].to_vec();
        file[CAPABILITIES].copy_from_slice(&bits.to_le_bytes());
        for number in 0..SIDES {
            let level = |pixel: [u8; 4]| pixel.repeat((side * side) as usize);
            let shade = u8::try_from(number * 40).unwrap();
            let picture = nvdata_dds::Image::new(side, side, level([shade, 0, 0, 255])).unwrap();
            let options = EncodeOptions {
                format,
                mips: true,
                filter: Filter::Box,
                quality: Quality::Fast,
            };
            file.extend_from_slice(&encode(&picture, &options).unwrap()[HEADER_LEN..]);
        }
        file
    }

    #[test]
    fn the_surroundings_have_all_six_sides_with_all_their_levels() {
        let file = cube(8, Format::Bc1, CUBE | ALL_SIDES);
        let image = surroundings(&file).unwrap();
        let about = &image.texture_descriptor;
        assert_eq!(about.format, TextureFormat::Bc1RgbaUnormSrgb);
        assert_eq!((about.size.width, about.size.depth_or_array_layers), (8, 6));
        assert_eq!(about.mip_level_count, 4);
        let view = image.texture_view_descriptor.unwrap();
        assert_eq!(view.dimension, Some(TextureViewDimension::Cube));
        // All levels of a side follow each other, in the file and in what the graphics card is told.
        assert_eq!(image.data_order, TextureDataOrder::LayerMajor);
        assert_eq!(image.data.unwrap(), file[HEADER_LEN..]);
        // As any other texture it is its first side.
        let first = convert(&file, TextureKind::Colour).unwrap();
        assert_eq!(first.texture_descriptor.size.depth_or_array_layers, 1);
        assert_eq!(first.data.unwrap().len(), (file.len() - HEADER_LEN) / 6);
    }

    #[test]
    fn the_sides_of_an_odd_size_are_unpacked_one_by_one() {
        let image = surroundings(&cube(2, Format::Bc1, CUBE | ALL_SIDES)).unwrap();
        let about = &image.texture_descriptor;
        assert_eq!(about.format, TextureFormat::Rgba8UnormSrgb);
        let pixels = image.data.unwrap();
        assert_eq!(pixels.len(), 6 * (4 + 1) * 4);
        // The first pixel of each side: every side is a little more red.
        let red: Vec<_> = pixels.iter().step_by(5 * 4).copied().collect();
        assert!(red.is_sorted() && red[0] < red[5], "{red:?}");
    }

    #[test]
    fn surroundings_without_six_equal_sides_are_refused() {
        let whole = cube(4, Format::Bc1, CUBE | ALL_SIDES);
        let refused = |file: &[u8]| surroundings(file).unwrap_err();
        assert!(refused(&packed(4, 4, Format::Bc1, true)).contains("one side"));
        assert!(refused(&cube(4, Format::Bc1, CUBE | 0x400)).contains("missing"));
        assert!(refused(&whole[..whole.len() - 1]).contains("sixth side"));
        assert!(!refused(&whole[..100]).contains("side"));
        let mut wide = packed(8, 4, Format::Bc1, true);
        wide[CAPABILITIES].copy_from_slice(&(CUBE | ALL_SIDES).to_le_bytes());
        assert!(refused(&wide).contains("square"));
        let ctx = ConvertCtx::new(TextureKind::Surroundings);
        assert!(DdsConverter::convert(&wide, &ctx).is_err());
        assert!(DdsConverter::convert(&whole, &ctx).is_ok());
    }

    #[test]
    fn a_texture_has_the_edges_that_its_part_asks_for() {
        use bevy::image::{ImageAddressMode as Mode, ImageSampler};
        let file = packed(4, 4, Format::Bc1, false);
        for (across, down) in [(true, true), (true, false), (false, true), (false, false)] {
            let edges = Edges { across, down };
            for kind in [TextureKind::colours(edges), TextureKind::values(edges)] {
                let ImageSampler::Descriptor(sampler) = convert(&file, kind).unwrap().sampler
                else {
                    panic!("a sampler of its own")
                };
                let read = [sampler.address_mode_u, sampler.address_mode_v];
                let repeats = read.map(|mode| mode == Mode::Repeat);
                assert_eq!(repeats, [across, down], "{kind:?}");
                let stops = read.map(|mode| mode == Mode::ClampToEdge);
                assert_eq!(stops, [!across, !down], "{kind:?}");
            }
        }
        // One that repeats is of the plain kind, so that it is loaded once.
        assert_eq!(TextureKind::colours(Edges::REPEAT), TextureKind::Colour);
        assert_eq!(TextureKind::values(Edges::REPEAT), TextureKind::Values);
    }

    #[test]
    fn damaged_surroundings_are_refused_and_never_stop_the_program() {
        let whole = cube(8, Format::Bc3, CUBE | ALL_SIDES);
        let mut rng = Rng::new(11);
        for _ in 0..5_000 {
            let mut file = whole.clone();
            for _ in 0..2 {
                let at = usize::try_from(rng.below(128)).unwrap();
                file[at] = u8::try_from(rng.below(256)).unwrap();
            }
            if let Ok(image) = surroundings(&file) {
                assert_eq!(image.data.as_ref().unwrap().len(), 6 * bytes_of(&image));
            }
        }
    }

    #[test]
    fn damaged_files_are_refused_and_never_stop_the_program() {
        let whole = packed(16, 16, Format::Bc1, true);
        for end in 0..whole.len() {
            assert!(convert(&whole[..end], TextureKind::Colour).is_err());
        }
        let mut rng = Rng::new(7);
        for _ in 0..20_000 {
            let mut file = whole.clone();
            for _ in 0..3 {
                let at = usize::try_from(rng.below(128)).unwrap();
                file[at] = u8::try_from(rng.below(256)).unwrap();
            }
            if let Ok(image) = convert(&file, TextureKind::Colour) {
                assert_eq!(image.data.as_ref().unwrap().len(), bytes_of(&image));
            }
        }
    }

    /// The bytes that a graphics card reads for this texture. It refuses one that has fewer.
    fn bytes_of(image: &Image) -> usize {
        let about = &image.texture_descriptor;
        let (across, down) = about.format.block_dimensions();
        let block = about.format.block_copy_size(None).unwrap();
        let blocks = |side: u32, level: u32, block: u32| (side >> level).max(1).div_ceil(block);
        let bytes = (0..about.mip_level_count).map(|level| {
            blocks(about.size.width, level, across) * blocks(about.size.height, level, down) * block
        });
        bytes.sum::<u32>() as usize
    }
}
