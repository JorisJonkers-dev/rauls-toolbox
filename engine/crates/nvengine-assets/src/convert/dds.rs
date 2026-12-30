// SPDX-License-Identifier: GPL-3.0-only

//! Textures from DDS files. `nvdata-dds` reads them.

use bevy::image::Image;
use nvdata_dds::{BlockKind, DdsError, Layout, Sides, Texture, decode_image, read_texture_header};
use wgpu_types::TextureFormat;

use super::shade::shaded;
use super::{ConvertCtx, Converter};
use crate::texture::{SIDES, TextureKind, image};

/// Reads `.dds` files.
///
/// Compressed blocks go to the graphics card as they are stored, with all levels, and so does grey of
/// 8 bits that is no colour. What a card cannot take, or would show in other colours, is unpacked to
/// 32 bits here: every other layout without blocks, a compressed texture of an odd size, and one with
/// a single channel that is used as a colour.
///
/// A file with six sides gives all of them for the surroundings, and its first side for any other use.
/// One with the newer header whose smaller levels are cut off or miscounted gives its largest one.
/// The claims behind this are C22 and C24 of `specs/dds/texture-formats.md`.
#[derive(Debug, Clone, Copy)]
pub struct DdsConverter;

/// The format in which a card reads blocks as they are stored, but for signed ones, whose numbers are
/// moved up to those of the unsigned kind first. So a shader reads both alike.
const fn block_format(blocks: BlockKind, colour: bool) -> Option<TextureFormat> {
    Some(match (blocks, colour) {
        (BlockKind::Bc1, true) => TextureFormat::Bc1RgbaUnormSrgb,
        (BlockKind::Bc1, false) => TextureFormat::Bc1RgbaUnorm,
        (BlockKind::Bc2, true) => TextureFormat::Bc2RgbaUnormSrgb,
        (BlockKind::Bc2, false) => TextureFormat::Bc2RgbaUnorm,
        (BlockKind::Bc3, true) => TextureFormat::Bc3RgbaUnormSrgb,
        (BlockKind::Bc3, false) => TextureFormat::Bc3RgbaUnorm,
        // A card reads one channel as red, and there is no sRGB form of it.
        (BlockKind::Bc4 | BlockKind::Bc4Signed, true) => return None,
        (BlockKind::Bc4 | BlockKind::Bc4Signed, false) => TextureFormat::Bc4RUnorm,
        // Two channels are never a colour, and there is no sRGB form of it.
        (BlockKind::Bc5 | BlockKind::Bc5Signed, _) => TextureFormat::Bc5RgUnorm,
        (BlockKind::Bc7, true) => TextureFormat::Bc7RgbaUnormSrgb,
        (BlockKind::Bc7, false) => TextureFormat::Bc7RgbaUnorm,
    })
}

/// The format in which a card takes the bytes of a texture as they are stored.
fn stored_format(texture: &Texture<'_>, colour: bool) -> Option<TextureFormat> {
    let header = texture.header();
    match header.layout {
        Layout::Block(blocks) if header.has_whole_blocks() => block_format(blocks, colour),
        Layout::Masked(masks) if masks.is_grey() && (masks.bits, colour) == (8, false) => {
            (masks.red == 0xff).then_some(TextureFormat::R8Unorm)
        }
        _ => None,
    }
}

const fn plain_format(colour: bool) -> TextureFormat {
    if colour {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    }
}

fn has_newer_header(bytes: &[u8]) -> bool {
    matches!(read_texture_header(bytes), Err(DdsError::Dx10Header))
}

fn convert(bytes: &[u8], kind: TextureKind) -> Result<Image, DdsError> {
    let texture = match Texture::read(bytes) {
        Err(DdsError::Truncated { .. } | DdsError::BadMipCount { .. })
            if has_newer_header(bytes) =>
        {
            let level = decode_image(bytes)?;
            let (width, height) = (level.width(), level.height());
            let format = plain_format(kind.is_colour());
            return Ok(image(kind, width, height, 1, format, level.into_rgba()));
        }
        read => read?,
    };
    let (format, pixels) = sides(&texture, 1, kind.is_colour())?;
    let header = texture.header();
    let (width, height, levels) = (header.width, header.height, header.mip_count);
    Ok(image(kind, width, height, levels, format, pixels))
}

/// The pixels of the first `count` sides, each with all its levels, in the order of the file.
fn sides(
    texture: &Texture<'_>,
    count: u32,
    colour: bool,
) -> Result<(TextureFormat, Vec<u8>), DdsError> {
    let mut pixels = Vec::new();
    let stored = stored_format(texture, colour);
    for number in 0..count as usize {
        if stored.is_some() {
            pixels.extend_from_slice(texture.stored(number)?);
        } else {
            let levels = texture.decode(number)?.into_iter();
            pixels.extend(levels.flat_map(nvdata_dds::Image::into_rgba));
        }
    }
    if let (Some(_), Layout::Block(blocks)) = (stored, texture.header().layout) {
        blocks.make_unsigned(&mut pixels);
    }
    Ok((stored.unwrap_or(plain_format(colour)), pixels))
}

/// The six sides of the surroundings, each with all its levels, in the order of the file.
fn surroundings(bytes: &[u8]) -> Result<Image, String> {
    let kind = TextureKind::Surroundings;
    let texture = Texture::read(bytes).map_err(|error| error.to_string())?;
    match texture.sides() {
        Sides::Six => {}
        Sides::One => return Err("it has one side, and the surroundings need six".to_owned()),
        Sides::Missing(_) => {
            return Err("some of the six sides of the surroundings are missing".to_owned());
        }
    }
    let header = texture.header();
    if header.width != header.height {
        return Err("the sides of the surroundings are not square".to_owned());
    }
    if texture.stored(SIDES as usize - 1).is_err() {
        return Err("the file ends before the sixth side of the surroundings".to_owned());
    }
    let (format, pixels) =
        sides(&texture, SIDES, kind.is_colour()).map_err(|error| error.to_string())?;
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
        if ctx.kind == TextureKind::Shaded {
            let level = decode_image(bytes).map_err(|error| error.to_string())?;
            let (width, height) = (level.width(), level.height());
            let pixels = shaded(level.into_rgba(), width as usize);
            let format = plain_format(true);
            return Ok(image(ctx.kind, width, height, 1, format, pixels));
        }
        convert(bytes, ctx.kind).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use nvdata_dds::{EncodeOptions, Filter, Format, HEADER_LEN, Quality, encode};
    use nvdata_testkit::dds::{
        Layout as Plain, NEWER_HEADER_LEN, bc1_block, bc7_block, blocks_of_levels, channel_block,
        coded_header, mark_cube, masked_file, newer_header,
    };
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
    fn one_with_a_shade_is_unpacked_and_does_not_repeat() {
        let file = packed(16, 8, Format::Bc3, true);
        let image = DdsConverter::convert(&file, &ConvertCtx::new(TextureKind::Shaded)).unwrap();
        let texture = &image.texture_descriptor;
        assert_eq!(texture.format, TextureFormat::Rgba8UnormSrgb);
        assert_eq!((image.width(), image.height()), (16, 8));
        assert_eq!(texture.mip_level_count, 1);
        assert_eq!(image.data.map(|data| data.len()), Some(16 * 8 * 4));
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

    /// Where the pixels begin in a file with the newer header.
    const NEWER: usize = HEADER_LEN + NEWER_HEADER_LEN;

    /// A block of one channel with the first of two values everywhere.
    fn channel(value: u8) -> Vec<u8> {
        channel_block(value, 1, [0; 16])
    }

    /// Eight by eight pixels with all four levels, each of a block of its own.
    fn newer(number: u32, block: impl Fn(usize) -> Vec<u8>) -> Vec<u8> {
        [
            newer_header(8, 8, 4, number),
            blocks_of_levels(8, 8, 4, block),
        ]
        .concat()
    }

    #[test]
    fn every_kind_of_block_of_the_newer_header_goes_to_the_card_as_it_is_stored_with_all_levels() {
        use TextureFormat as To;
        let two = |level| [bc1_block(9), channel(u8::try_from(level).unwrap())].concat();
        let bc7 = |level| bc7_block([1, 2, 3], u8::try_from(level).unwrap());
        for (number, file, colour, values) in [
            (
                71,
                newer(71, |_| bc1_block(9)),
                To::Bc1RgbaUnormSrgb,
                To::Bc1RgbaUnorm,
            ),
            (75, newer(75, two), To::Bc2RgbaUnormSrgb, To::Bc2RgbaUnorm),
            (77, newer(77, two), To::Bc3RgbaUnormSrgb, To::Bc3RgbaUnorm),
            (83, newer(83, two), To::Bc5RgUnorm, To::Bc5RgUnorm),
            // What the number says of sRGB is not used: the use of a texture says it.
            (98, newer(98, bc7), To::Bc7RgbaUnormSrgb, To::Bc7RgbaUnorm),
            (99, newer(99, bc7), To::Bc7RgbaUnormSrgb, To::Bc7RgbaUnorm),
        ] {
            for (kind, format) in [(TextureKind::Colour, colour), (TextureKind::Values, values)] {
                let image = convert(&file, kind).unwrap();
                let about = &image.texture_descriptor;
                assert_eq!(
                    (about.format, about.mip_level_count),
                    (format, 4),
                    "{number}"
                );
                assert_eq!(bytes_of(&image), file.len() - NEWER, "{number}");
                assert_eq!(image.data.unwrap(), file[NEWER..], "{number}");
            }
        }
    }

    #[test]
    fn one_channel_stays_one_for_values_and_is_grey_as_a_colour() {
        let shade = |level: usize| 200 - 50 * u8::try_from(level).unwrap();
        let blocks = blocks_of_levels(8, 4, 4, |level| channel(shade(level)));
        let plain = |level: u32, _, _| u32::from(shade(level as usize));
        let pixels: [usize; 4] = [32, 8, 2, 1];
        for (file, data, format) in [
            (
                [coded_header(8, 4, 4, *b"ATI1"), blocks.clone()].concat(),
                blocks,
                TextureFormat::Bc4RUnorm,
            ),
            (
                masked_file(8, 4, 4, &Plain::L8, plain),
                (0..4)
                    .flat_map(|level| vec![shade(level); pixels[level]])
                    .collect(),
                TextureFormat::R8Unorm,
            ),
        ] {
            let values = convert(&file, TextureKind::Values).unwrap();
            assert_eq!(values.texture_descriptor.format, format);
            assert_eq!(values.data.unwrap(), data, "{format:?}");
            let colour = convert(&file, TextureKind::Colour).unwrap();
            let about = &colour.texture_descriptor;
            assert_eq!(about.format, TextureFormat::Rgba8UnormSrgb);
            assert_eq!(about.mip_level_count, 4);
            let grey = |level: usize| [shade(level), shade(level), shade(level), 255];
            let expected = (0..4).flat_map(|level| grey(level).repeat(pixels[level]));
            assert_eq!(colour.data.unwrap(), expected.collect::<Vec<_>>());
        }
    }

    #[test]
    fn signed_blocks_are_read_like_unsigned_ones_with_nought_in_the_middle() {
        let both = |code: [u8; 4], moved: u8| {
            let channel = |value: u8| channel_block(value ^ moved, 7 ^ moved, [3; 16]);
            let file = [coded_header(4, 4, 1, code), channel(128), channel(250)].concat();
            convert(&file, TextureKind::Values).unwrap()
        };
        let (signed, unsigned) = (both(*b"BC5S", 0x80), both(*b"BC5U", 0));
        assert_eq!(signed.texture_descriptor.format, TextureFormat::Bc5RgUnorm);
        assert_eq!(signed.data, unsigned.data);
        let (signed, unsigned) = (both(*b"BC4S", 0x80), both(*b"BC4U", 0));
        assert_eq!(signed.texture_descriptor.format, TextureFormat::Bc4RUnorm);
        assert_eq!(signed.data, unsigned.data);
    }

    #[test]
    fn grey_with_alpha_and_alpha_alone_are_unpacked() {
        for (layout, stored, read) in [
            (Plain::A8L8, 0x8055, [0x55, 0x55, 0x55, 0x80]),
            (Plain::A4L4, 0x8F, [255, 255, 255, 0x88]),
            (Plain::L16, 0x8080, [128, 128, 128, 255]),
            (Plain::A8, 0x7F, [0, 0, 0, 0x7F]),
        ] {
            let file = masked_file(1, 1, 1, &layout, |_, _, _| stored);
            for (kind, format) in [
                (TextureKind::Colour, TextureFormat::Rgba8UnormSrgb),
                (TextureKind::Values, TextureFormat::Rgba8Unorm),
            ] {
                let image = convert(&file, kind).unwrap();
                assert_eq!(image.texture_descriptor.format, format);
                assert_eq!(image.data.unwrap(), read);
            }
        }
    }

    #[test]
    fn every_kind_of_block_of_an_odd_size_is_unpacked_with_all_its_levels() {
        for (number, block) in [
            (71, bc1_block(9)),
            (74, [channel(9), bc1_block(9)].concat()),
            (77, [channel(9), bc1_block(9)].concat()),
            (80, channel(9)),
            (81, channel(9)),
            (83, [channel(9), channel(9)].concat()),
            (84, [channel(9), channel(9)].concat()),
            (98, bc7_block([1, 2, 3], 4)),
        ] {
            let header = newer_header(6, 5, 3, number);
            let file = [header, blocks_of_levels(6, 5, 3, |_| block.clone())].concat();
            let image = convert(&file, TextureKind::Values).unwrap();
            let about = &image.texture_descriptor;
            assert_eq!(about.format, TextureFormat::Rgba8Unorm, "{number}");
            assert_eq!(about.mip_level_count, 3);
            assert_eq!(image.data.unwrap().len(), (6 * 5 + 3 * 2 + 1) * 4);
        }
    }

    #[test]
    fn the_newer_header_gives_its_largest_level_when_the_smaller_ones_are_damaged() {
        let whole = newer(98, |level| {
            bc7_block([1, 2, 3], u8::try_from(level).unwrap())
        });
        // Eight by eight pixels are four blocks of 16 bytes.
        let largest = NEWER + 4 * 16;
        let expected = decode_image(&whole).unwrap().into_rgba();
        let mut miscounted = whole.clone();
        miscounted[28] = 9;
        for file in [&whole[..largest], &whole[..whole.len() - 1], &miscounted] {
            let image = convert(file, TextureKind::Colour).unwrap();
            let about = &image.texture_descriptor;
            assert_eq!((about.size.width, about.size.height), (8, 8));
            assert_eq!(about.mip_level_count, 1);
            assert_eq!(about.format, TextureFormat::Rgba8UnormSrgb);
            assert_eq!(image.data.unwrap(), expected);
        }
        assert!(convert(&whole[..largest - 1], TextureKind::Colour).is_err());
    }

    #[test]
    fn a_kind_that_no_card_gets_is_refused_with_its_name() {
        let ctx = ConvertCtx::new(TextureKind::Colour);
        let refused = |file: &[u8]| DdsConverter::convert(file, &ctx).unwrap_err();
        assert!(refused(&newer(95, |_| vec![0; 16])).contains("BC6H_UF16"));
        let file = [coded_header(4, 4, 1, *b"DXT2"), vec![0; 16]].concat();
        assert!(refused(&file).contains("DXT2"));
    }

    #[test]
    fn the_surroundings_can_have_the_newer_header() {
        // BC7, and one channel, which is grey because the surroundings are colours.
        for (number, bytes, format) in [
            (98, 16, TextureFormat::Bc7RgbaUnormSrgb),
            (80, 8, TextureFormat::Rgba8UnormSrgb),
        ] {
            let mut file = newer_header(4, 4, 3, number);
            mark_cube(&mut file);
            let block = |side: u8| match number {
                98 => bc7_block([side, 0, 0], 255),
                _ => channel(2 + side),
            };
            file.extend((0..6).flat_map(|side| block(side).repeat(3)));
            let image = surroundings(&file).unwrap();
            let about = &image.texture_descriptor;
            assert_eq!(about.format, format);
            assert_eq!(
                (about.size.depth_or_array_layers, about.mip_level_count),
                (6, 3)
            );
            assert_eq!(image.data.as_ref().unwrap().len(), 6 * bytes_of(&image));
            let data = image.data.unwrap();
            if number == 98 {
                assert_eq!(data, file[NEWER..]);
            } else {
                let sides = data.chunks(21 * 4).map(|side| side[0]);
                assert_eq!(sides.collect::<Vec<_>>(), [2, 3, 4, 5, 6, 7]);
            }
            let refused = surroundings(&file[..file.len() - bytes]).unwrap_err();
            assert!(refused.contains("sixth side"), "{refused}");
        }
    }

    /// The bits of the older header for a cube and for each of its sides.
    const CUBE: u32 = 0x200;
    const ALL_SIDES: u32 = 0xfc00;

    /// Six sides of one size, each a picture of its own, with the bits for these of them.
    fn cube(side: u32, format: Format, bits: u32) -> Vec<u8> {
        let mut file = packed(side, side, format, true)[..HEADER_LEN].to_vec();
        file[112..116].copy_from_slice(&bits.to_le_bytes());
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
        wide[112..116].copy_from_slice(&(CUBE | ALL_SIDES).to_le_bytes());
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
