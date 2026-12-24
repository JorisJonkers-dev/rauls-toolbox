// SPDX-License-Identifier: GPL-3.0-only

//! Textures from DDS files. `nvdata-dds` reads them.

use bevy::image::Image;
use nvdata_dds::{
    DdsError, Format, HEADER_LEN, Layout, decode_image, decode_texture, read_texture_header,
};
use wgpu_types::TextureFormat;

use super::{ConvertCtx, Converter};
use crate::texture::{TextureKind, image};

/// The side of a block of a compressed texture. A graphics card refuses a compressed texture whose
/// sides are not a multiple of it.
const BLOCK: u32 = 4;

/// Reads `.dds` files.
///
/// Compressed blocks go to the graphics card as they are stored, with all levels. What a card cannot
/// take, which is an uncompressed layout of 16 or 24 bits, a compressed texture of an odd size and a
/// texture with the newer header, is unpacked to 32 bits here.
///
/// A cube map gives its first side only: `nvdata-dds` does not say that a file is one.
#[derive(Debug, Clone, Copy)]
pub struct DdsConverter;

const fn block_format(format: Format, kind: TextureKind) -> TextureFormat {
    match (format, kind) {
        (Format::Bc1, TextureKind::Colour) => TextureFormat::Bc1RgbaUnormSrgb,
        (Format::Bc1, TextureKind::Values) => TextureFormat::Bc1RgbaUnorm,
        (Format::Bc2, TextureKind::Colour) => TextureFormat::Bc2RgbaUnormSrgb,
        (Format::Bc2, TextureKind::Values) => TextureFormat::Bc2RgbaUnorm,
        (Format::Bc3, TextureKind::Colour) => TextureFormat::Bc3RgbaUnormSrgb,
        (Format::Bc3, TextureKind::Values) => TextureFormat::Bc3RgbaUnorm,
        // Two channels are never a colour, and there is no sRGB form of it.
        (Format::Bc5, _) => TextureFormat::Bc5RgUnorm,
    }
}

const fn plain_format(kind: TextureKind) -> TextureFormat {
    match kind {
        TextureKind::Colour => TextureFormat::Rgba8UnormSrgb,
        TextureKind::Values => TextureFormat::Rgba8Unorm,
    }
}

fn convert(bytes: &[u8], kind: TextureKind) -> Result<Image, DdsError> {
    let header = match read_texture_header(bytes) {
        Ok(header) => header,
        // Only the largest level of these is read.
        Err(DdsError::Dx10Header) => {
            let level = decode_image(bytes)?;
            let (width, height) = (level.width(), level.height());
            return Ok(image(
                width,
                height,
                1,
                plain_format(kind),
                level.into_rgba(),
            ));
        }
        Err(error) => return Err(error),
    };
    let (width, height, levels) = (header.width, header.height, header.mip_count);
    let whole = width.is_multiple_of(BLOCK) && height.is_multiple_of(BLOCK);
    let (format, data) = match header.layout {
        Layout::Block(format) if whole => {
            let stored = bytes[HEADER_LEN..][..header.data_bytes()].to_vec();
            (block_format(format, kind), stored)
        }
        _ => {
            let levels = decode_texture(bytes)?.into_iter();
            let pixels = levels.flat_map(nvdata_dds::Image::into_rgba).collect();
            (plain_format(kind), pixels)
        }
    };
    Ok(image(width, height, levels, format, data))
}

impl Converter for DdsConverter {
    const EXTENSION: &'static str = "dds";
    type Out = Image;

    fn convert(bytes: &[u8], ctx: &ConvertCtx<TextureKind>) -> Result<Image, String> {
        convert(bytes, ctx.kind).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use nvdata_dds::{EncodeOptions, Filter, Quality, encode};
    use nvdata_testkit::dds::{Layout as Plain, masked_file};
    use nvdata_testkit::image::gradient_rgba;
    use nvdata_testkit::rng::Rng;

    use super::*;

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
