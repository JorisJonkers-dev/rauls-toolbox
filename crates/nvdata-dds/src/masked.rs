// SPDX-License-Identifier: GPL-3.0-only
//! Uncompressed textures: pixels packed in 16, 24 or 32 bits and described by four colour masks.
//!
//! What the public DDS documentation states (`[documented]`, source row `dds-pixel-format-masks`): the pixel format
//! is eight 32-bit fields from file offset 76 (size, flags, `FourCC`, RGB bit count, red, green, blue and alpha mask);
//! flag 0x1 says the alpha mask is valid, flag 0x4 that the `FourCC` is valid, flag 0x40 that the data is
//! uncompressed RGB and that the bit count and the RGB masks are valid. Mip levels follow `dds-mip-chain`.
//!
//! Choices of this reader, each `[hypothesis]` until a page or an observation says more, and each one a refusal
//! rather than a guess: only bit counts of 16, 24 and 32 are read; a row has `width * bits / 8` bytes with no padding
//! (the observation `texture-headers-and-formats` found the data length of every texture equal to the surfaces so
//! described); a colour mask must be one run of set bits inside the bit count, and no two masks may share a bit; a
//! channel value of `n` bits is widened to 8 bits as `value * 255 / (2^n - 1)`; a missing alpha mask, or an alpha
//! mask the flags do not call valid, reads as opaque. Every other layout (luminance, alpha only, palettes, formats
//! that carry no RGB flag, other bit counts) is refused with [`DdsError::UnsupportedPixelLayout`].

use crate::dds::{Format, HEADER_LEN, le32, read_header};
use crate::error::{DdsError, Result};
use crate::image::{Image, check_dimensions};
use crate::resize::{mip_count, mip_size};

const FLAG_ALPHA_PIXELS: u32 = 0x1;
const FLAG_FOUR_CC: u32 = 0x4;
const FLAG_RGB: u32 = 0x40;

/// The bit count and the masks of an uncompressed pixel layout. A mask of zero means the channel is absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Masks {
    /// Bits per pixel: 16, 24 or 32.
    pub bits: u32,
    /// Red mask.
    pub red: u32,
    /// Green mask.
    pub green: u32,
    /// Blue mask.
    pub blue: u32,
    /// Alpha mask, zero when the pixels have no alpha.
    pub alpha: u32,
}

/// How the pixels of a texture are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layout {
    /// Block-compressed.
    Block(Format),
    /// Uncompressed, packed pixels described by masks.
    Masked(Masks),
}

/// The fields of a DDS header of either kind of layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureHeader {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Number of mip levels (at least 1).
    pub mip_count: u32,
    /// The pixel layout.
    pub layout: Layout,
}

impl TextureHeader {
    /// Bytes of all surfaces the header describes.
    #[must_use]
    pub fn data_bytes(&self) -> usize {
        (0..self.mip_count)
            .map(|l| {
                let (w, h) = mip_size(self.width, self.height, l);
                match self.layout {
                    Layout::Block(f) => f.surface_bytes(w, h),
                    Layout::Masked(m) => surface_bytes(&m, w, h),
                }
            })
            .sum()
    }
}

fn surface_bytes(masks: &Masks, width: u32, height: u32) -> usize {
    width as usize * height as usize * (masks.bits / 8) as usize
}

/// One run of set bits (and at least one).
fn is_run(mask: u32) -> bool {
    let shifted = mask >> mask.trailing_zeros().min(31);
    mask != 0 && shifted & shifted.wrapping_add(1) == 0
}

/// The masks of the pixel format in `bytes` (at least 128 long, magic and sizes already checked), or the refusal.
fn parse_masks(bytes: &[u8]) -> Result<Masks> {
    let flags = le32(bytes, 80);
    let bits = le32(bytes, 88);
    let refuse = DdsError::UnsupportedPixelLayout { flags, bits };
    if flags & FLAG_RGB == 0 || !matches!(bits, 16 | 24 | 32) {
        return Err(refuse);
    }
    let masks = Masks {
        bits,
        red: le32(bytes, 92),
        green: le32(bytes, 96),
        blue: le32(bytes, 100),
        alpha: if flags & FLAG_ALPHA_PIXELS != 0 {
            le32(bytes, 104)
        } else {
            0
        },
    };
    let mut seen = 0_u32;
    for (n, mask) in [masks.red, masks.green, masks.blue, masks.alpha]
        .into_iter()
        .enumerate()
    {
        let optional_alpha = n == 3 && mask == 0;
        if !optional_alpha && (!is_run(mask) || (bits < 32 && mask >> bits != 0)) {
            return Err(refuse);
        }
        if seen & mask != 0 {
            return Err(refuse);
        }
        seen |= mask;
    }
    Ok(masks)
}

fn check_magic(bytes: &[u8]) -> Result<()> {
    if bytes.len() < HEADER_LEN
        || &bytes[0..4] != b"DDS "
        || le32(bytes, 4) != 124
        || le32(bytes, 76) != 32
    {
        return Err(DdsError::BadHeader);
    }
    Ok(())
}

/// The layout and the size of the base level, without the mip count or the length of the data checked.
pub(crate) fn parse_masked(bytes: &[u8]) -> Result<(u32, u32, Masks)> {
    check_magic(bytes)?;
    let (height, width) = (le32(bytes, 12), le32(bytes, 16));
    check_dimensions(width, height)?;
    Ok((width, height, parse_masks(bytes)?))
}

/// Read and validate the header of a file of either kind of layout: block-compressed ones as [`read_header`], and
/// uncompressed 16, 24 and 32-bit ones described by masks. The data must be long enough for every surface.
///
/// # Errors
/// [`DdsError::Truncated`], [`DdsError::BadHeader`], [`DdsError::Dx10Header`], [`DdsError::UnsupportedFormat`],
/// [`DdsError::UnsupportedPixelLayout`], [`DdsError::BadDimensions`] or [`DdsError::BadMipCount`].
// source: dds-header-layout, dds-pixel-format, dds-pixel-format-masks, dds-mip-chain
pub fn read_texture_header(bytes: &[u8]) -> Result<TextureHeader> {
    if bytes.len() >= HEADER_LEN && le32(bytes, 80) & FLAG_FOUR_CC == 0 {
        let (width, height, masks) = parse_masked(bytes)?;
        let declared = le32(bytes, 28);
        if declared.max(1) > mip_count(width, height) {
            return Err(DdsError::BadMipCount(declared));
        }
        let header = TextureHeader {
            width,
            height,
            mip_count: declared.max(1),
            layout: Layout::Masked(masks),
        };
        if bytes.len() - HEADER_LEN < header.data_bytes() {
            return Err(DdsError::Truncated);
        }
        return Ok(header);
    }
    let h = read_header(bytes)?;
    Ok(TextureHeader {
        width: h.width,
        height: h.height,
        mip_count: h.mip_count,
        layout: Layout::Block(h.format),
    })
}

/// Widen the channel of `mask` in `px` to 8 bits; `otherwise` when the mask is zero.
fn channel(px: u32, mask: u32, otherwise: u8) -> u8 {
    if mask == 0 {
        return otherwise;
    }
    let shift = mask.trailing_zeros();
    let max = u64::from(mask >> shift);
    u8::try_from(u64::from((px & mask) >> shift) * 255 / max).unwrap_or(255)
}

/// RGBA of `count` pixels packed in `data` (at least `count * bits / 8` bytes).
pub(crate) fn unpack(data: &[u8], count: usize, masks: &Masks) -> Vec<u8> {
    let step = (masks.bits / 8) as usize;
    let mut rgba = Vec::with_capacity(count * 4);
    for chunk in data.chunks_exact(step).take(count) {
        let mut px = 0_u32;
        for (k, b) in chunk.iter().enumerate() {
            px |= u32::from(*b) << (8 * k);
        }
        rgba.extend_from_slice(&[
            channel(px, masks.red, 0),
            channel(px, masks.green, 0),
            channel(px, masks.blue, 0),
            channel(px, masks.alpha, 255),
        ]);
    }
    rgba
}

/// Decode every mip level of a file of either kind of layout to RGBA, largest first.
///
/// # Errors
/// Anything [`read_texture_header`] refuses.
pub fn decode_texture(bytes: &[u8]) -> Result<Vec<Image>> {
    let header = read_texture_header(bytes)?;
    match header.layout {
        Layout::Block(_) => Ok(crate::dds::decode(bytes)?.levels),
        Layout::Masked(masks) => {
            let mut at = HEADER_LEN;
            let mut levels = Vec::with_capacity(header.mip_count as usize);
            for level in 0..header.mip_count {
                let (w, h) = mip_size(header.width, header.height, level);
                let size = surface_bytes(&masks, w, h);
                let rgba = unpack(&bytes[at..at + size], w as usize * h as usize, &masks);
                at += size;
                levels.push(Image::new(w, h, rgba)?);
            }
            Ok(levels)
        }
    }
}
