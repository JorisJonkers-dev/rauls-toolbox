// SPDX-License-Identifier: GPL-3.0-only
//! Synthetic DDS files of uncompressed pixel layouts: the 128-byte header with its pixel format fields, and mip
//! levels of packed pixels made from a function of the level and the position.
//!
//! Layout facts: the pixel format fields (flags, bit count, four masks) are `[documented]` in the source row
//! `dds-pixel-format-masks` of `notices/lodwright-rs/provenance/sources.toml`; the mip sizes follow `dds-mip-chain`.
//! The values are made up; nothing here comes from a game file.

/// Bytes of the magic plus the header.
pub const HEADER_LEN: usize = 128;

/// Flag of the pixel format: the alpha mask is valid.
pub const FLAG_ALPHA_PIXELS: u32 = 0x1;
/// Flag of the pixel format: the `FourCC` is valid.
pub const FLAG_FOUR_CC: u32 = 0x4;
/// Flag of the pixel format: uncompressed RGB, the bit count and the RGB masks are valid.
pub const FLAG_RGB: u32 = 0x40;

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

#[cfg(test)]
mod tests {
    use super::{Layout, masked_file};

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
