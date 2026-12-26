// SPDX-License-Identifier: GPL-3.0-only
//! Synthetic DDS files. Of uncompressed pixel layouts: the 128-byte header with its pixel format fields, and mip
//! levels of packed pixels made from a function of the level and the position. Of blocks: the same header with a code, or
//! with the newer header behind it, and levels of blocks that are put together here bit by bit.
//!
//! Layout facts: the pixel format fields (flags, bit count, four masks) are `[documented]` in the source row
//! `dds-pixel-format-masks` of `notices/lodwright-rs/provenance/sources.toml`; the mip sizes follow `dds-mip-chain`.
//! The codes, the newer header, the sides and the blocks are `[documented]` in the claims C14 to C20 of
//! `specs/dds/texture-formats.md`. The block of BC7 is worked out by hand from the table of modes in the Data Format
//! Specification of Khronos. It is of one mode, the one with the simplest numbers.
//! The values are made up; nothing here comes from a game file.

/// Bytes of the magic plus the header.
pub const HEADER_LEN: usize = 128;

/// Flag of the pixel format: the alpha mask is valid.
pub const FLAG_ALPHA_PIXELS: u32 = 0x1;
/// Flag of the pixel format: the `FourCC` is valid.
pub const FLAG_FOUR_CC: u32 = 0x4;
/// Flag of the pixel format: uncompressed RGB, the bit count and the RGB masks are valid.
pub const FLAG_RGB: u32 = 0x40;
/// Flag of the pixel format: alpha alone, the bit count and the alpha mask are valid.
pub const FLAG_ALPHA: u32 = 0x2;
/// Flag of the pixel format: grey, the bit count and the mask in the field of the red one are valid.
pub const FLAG_LUMINANCE: u32 = 0x2_0000;

/// Bytes of the newer header, which follows the older one.
pub const NEWER_HEADER_LEN: usize = 20;

/// The pixel format fields of an uncompressed file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// The flags field of the pixel format.
    pub flags: u32,
    /// The RGB bit count.
    pub bits: u32,
    /// Red, green, blue and alpha masks.
    pub masks: [u32; 4],
}

impl Layout {
    /// 32 bits, alpha 8 and colour 8 each (`A8R8G8B8`).
    pub const ARGB8888: Self = Self {
        flags: FLAG_RGB | FLAG_ALPHA_PIXELS,
        bits: 32,
        masks: [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000],
    };
    /// 32 bits, no alpha (`X8R8G8B8`).
    pub const XRGB8888: Self = Self {
        flags: FLAG_RGB,
        bits: 32,
        masks: [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0],
    };
    /// 24 bits, colour 8 each (`R8G8B8`).
    pub const RGB888: Self = Self {
        flags: FLAG_RGB,
        bits: 24,
        masks: [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0],
    };
    /// 16 bits, 4 each (`A4R4G4B4`).
    pub const ARGB4444: Self = Self {
        flags: FLAG_RGB | FLAG_ALPHA_PIXELS,
        bits: 16,
        masks: [0x0F00, 0x00F0, 0x000F, 0xF000],
    };
    /// 16 bits, 5, 6 and 5 (`R5G6B5`).
    pub const RGB565: Self = Self {
        flags: FLAG_RGB,
        bits: 16,
        masks: [0xF800, 0x07E0, 0x001F, 0],
    };
    /// 16 bits, 1 alpha and 5 each (`A1R5G5B5`).
    pub const ARGB1555: Self = Self {
        flags: FLAG_RGB | FLAG_ALPHA_PIXELS,
        bits: 16,
        masks: [0x7C00, 0x03E0, 0x001F, 0x8000],
    };
    /// 8 bits of grey (`L8`).
    pub const L8: Self = Self {
        flags: FLAG_LUMINANCE,
        bits: 8,
        masks: [0xFF, 0, 0, 0],
    };
    /// 16 bits of grey (`L16`).
    pub const L16: Self = Self {
        flags: FLAG_LUMINANCE,
        bits: 16,
        masks: [0xFFFF, 0, 0, 0],
    };
    /// 8 bits of grey and 8 of alpha (`A8L8`).
    pub const A8L8: Self = Self {
        flags: FLAG_LUMINANCE | FLAG_ALPHA_PIXELS,
        bits: 16,
        masks: [0x00FF, 0, 0, 0xFF00],
    };
    /// 4 bits of grey and 4 of alpha (`A4L4`).
    pub const A4L4: Self = Self {
        flags: FLAG_LUMINANCE | FLAG_ALPHA_PIXELS,
        bits: 8,
        masks: [0x0F, 0, 0, 0xF0],
    };
    /// 8 bits of alpha and nothing else (`A8`).
    pub const A8: Self = Self {
        flags: FLAG_ALPHA,
        bits: 8,
        masks: [0, 0, 0, 0xFF],
    };
}

fn put(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

/// The 128 bytes of magic and header for `layout`, with `mips` as the mip count field.
#[must_use]
pub fn masked_header(width: u32, height: u32, mips: u32, layout: &Layout) -> Vec<u8> {
    let mut b = vec![0_u8; HEADER_LEN];
    b[0..4].copy_from_slice(b"DDS ");
    put(&mut b, 4, 124);
    put(&mut b, 8, 0x0002_100F);
    put(&mut b, 12, height);
    put(&mut b, 16, width);
    put(&mut b, 28, mips);
    put(&mut b, 76, 32);
    put(&mut b, 80, layout.flags);
    put(&mut b, 88, layout.bits);
    for (k, mask) in layout.masks.iter().enumerate() {
        put(&mut b, 92 + 4 * k, *mask);
    }
    put(&mut b, 108, 0x0040_1008);
    b
}

/// A whole file: the header and every level of the chain down to 1 by 1 when `mips` is above 1 (`mips` levels in
/// all), each pixel being `pixel(level, x, y)` truncated to `layout.bits` bits, little-endian, rows without padding.
#[must_use]
pub fn masked_file(
    width: u32,
    height: u32,
    mips: u32,
    layout: &Layout,
    pixel: impl Fn(u32, u32, u32) -> u32,
) -> Vec<u8> {
    let mut b = masked_header(width, height, mips, layout);
    let step = (layout.bits / 8) as usize;
    for level in 0..mips.max(1) {
        let (w, h) = (
            (width >> level.min(31)).max(1),
            (height >> level.min(31)).max(1),
        );
        for y in 0..h {
            for x in 0..w {
                b.extend_from_slice(&pixel(level, x, y).to_le_bytes()[..step.min(4)]);
            }
        }
    }
    b
}

/// The header of a file of blocks with this code, 128 bytes.
#[must_use]
pub fn coded_header(width: u32, height: u32, mips: u32, code: [u8; 4]) -> Vec<u8> {
    let nothing = Layout {
        flags: FLAG_FOUR_CC,
        bits: 0,
        masks: [0; 4],
    };
    let mut b = masked_header(width, height, mips, &nothing);
    b[84..88].copy_from_slice(&code);
    b
}

/// Both headers of a flat texture whose newer header has this number for the kind of pixels, 148 bytes.
#[must_use]
pub fn newer_header(width: u32, height: u32, mips: u32, number: u32) -> Vec<u8> {
    let mut b = coded_header(width, height, mips, *b"DX10");
    // The number, a flat texture, no mark for a cube, one of them, and nothing about its alpha.
    for word in [number, 3, 0, 1, 0] {
        b.extend_from_slice(&word.to_le_bytes());
    }
    b
}

/// Marks a file as a cube, in each header that it has.
pub fn mark_cube(file: &mut [u8]) {
    put(file, 112, 0xFE00);
    if file[84..88] == *b"DX10" {
        put(file, HEADER_LEN + 8, 0x4);
    }
}

/// `mips` levels of blocks, each full of the block that `block` gives for the level.
#[must_use]
pub fn blocks_of_levels(
    width: u32,
    height: u32,
    mips: u32,
    block: impl Fn(usize) -> Vec<u8>,
) -> Vec<u8> {
    let levels = (0..mips).flat_map(|level| {
        let blocks = |side: u32| (side >> level.min(31)).max(1).div_ceil(4) as usize;
        block(level as usize).repeat(blocks(width) * blocks(height))
    });
    levels.collect()
}

/// A block of BC1 that has the first of its two colours everywhere. It has 5 bits of red, 6 of green and 5 of blue. The
/// second colour is black, so the first is not.
///
/// # Panics
/// For black.
#[must_use]
pub fn bc1_block(colour: u16) -> Vec<u8> {
    assert!(colour > 0, "the first colour has to be the larger number");
    let [low, high] = colour.to_le_bytes();
    vec![low, high, 0, 0, 0, 0, 0, 0]
}

/// A block of one channel, as in BC4, in each half of BC5 and in the alpha of BC3: the two values between which the others
/// lie, and the code of 3 bits of each of the sixteen pixels, row by row.
///
/// # Panics
/// For a code above 7.
#[must_use]
pub fn channel_block(first: u8, second: u8, codes: [u8; 16]) -> Vec<u8> {
    let bits = codes.iter().rev().fold(0_u64, |bits, code| {
        assert!(*code < 8, "a code has 3 bits");
        bits << 3 | u64::from(*code)
    });
    let mut block = vec![first, second];
    block.extend_from_slice(&bits.to_le_bytes()[..6]);
    block
}

/// A block of BC7 with one colour, in mode 5: five zeros and a one, 2 bits for a change of channels, then red, green and
/// blue with 7 bits for each of the two ends, alpha with 8 bits for each, and all codes 0. A colour of 7 bits is made one of
/// 8 by repeating its highest bit at the end.
///
/// # Panics
/// For a colour above 127.
#[must_use]
pub fn bc7_block(colour: [u8; 3], alpha: u8) -> Vec<u8> {
    let mut block = 1_u128 << 5;
    let mut at = 8;
    for (value, bits) in colour.map(|one| (one, 7)).into_iter().chain([(alpha, 8)]) {
        assert!(u32::from(value) < 1 << bits, "a colour has 7 bits");
        for _ in 0..2 {
            block |= u128::from(value) << at;
            at += bits;
        }
    }
    block.to_le_bytes().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bits_of_a_block_lie_where_the_specification_has_them() {
        // Only alpha, 255 at both ends: the bits 50 to 65 behind the mode, which is bit 5.
        let expected = [0x20, 0, 0, 0, 0, 0, 0xFC, 0xFF, 0x03, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(bc7_block([0; 3], 255), expected);
        // Red alone, 1 at both ends: the bits 8 and 15.
        assert_eq!(bc7_block([1, 0, 0], 0)[..3], [0x20, 0x81, 0]);
        // The code of the first pixel is in the lowest 3 bits, and that of the last in the highest.
        let mut codes = [0; 16];
        (codes[0], codes[15]) = (5, 7);
        assert_eq!(channel_block(1, 2, codes), [1, 2, 5, 0, 0, 0, 0, 0xE0]);
        assert_eq!(bc1_block(0xF800), [0, 0xF8, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn levels_of_blocks_have_a_block_for_every_four_pixels_that_are_begun() {
        let levels = blocks_of_levels(8, 5, 4, |level| vec![u8::try_from(level).unwrap()]);
        assert_eq!(levels, [0, 0, 0, 0, 1, 2, 3]);
    }

    #[test]
    fn both_headers_can_say_that_a_file_is_a_cube() {
        let mut file = newer_header(4, 4, 1, 98);
        assert_eq!(file.len(), HEADER_LEN + NEWER_HEADER_LEN);
        mark_cube(&mut file);
        assert_eq!((file[113], file[136]), (0xFE, 4));
    }

    #[test]
    fn a_file_has_the_header_and_every_level() {
        let file = masked_file(4, 2, 3, &Layout::ARGB4444, |_, _, _| 0xABCD);
        assert_eq!(file.len(), 128 + 2 * (8 + 2 + 1));
        assert_eq!(&file[128..130], &[0xCD, 0xAB]);
    }

    #[test]
    fn a_24_bit_pixel_has_three_bytes() {
        let file = masked_file(2, 1, 1, &Layout::RGB888, |_, x, _| 0x0001_0203 + x);
        assert_eq!(&file[128..], &[3, 2, 1, 4, 2, 1]);
    }
}
