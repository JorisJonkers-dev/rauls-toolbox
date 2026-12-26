// SPDX-License-Identifier: GPL-3.0-only
//! Uncompressed textures: pixels packed in 8, 16, 24 or 32 bits and described by masks.
//!
//! What the public DDS documentation states (`[documented]`, source row `dds-pixel-format-masks`): the pixel format
//! is eight 32-bit fields from file offset 76 (size, flags, `FourCC`, RGB bit count, red, green, blue and alpha mask);
//! flag 0x1 says the alpha mask is valid, flag 0x4 that the `FourCC` is valid, flag 0x40 that the data is
//! uncompressed RGB and that the bit count and the RGB masks are valid. Flag 0x20000 says that there is one channel, grey,
//! with its mask in the field of the red one, and flag 0x2 that there is alpha alone (claim C20 of
//! `specs/dds/texture-formats.md`).
//!
//! Choices of this reader, each `[hypothesis]` until a page or an observation says more, and each one a refusal
//! rather than a guess: only bit counts of 16, 24 and 32 are read for colours, 8 and 16 for grey, and 8 for alpha alone; a
//! row has `width * bits / 8` bytes with no padding (the observation `texture-headers-and-formats` found the data length of
//! every texture equal to the surfaces so described); a mask must be one run of set bits inside the bit count, and no two
//! masks may share a bit; a channel value of `n` bits is widened to 8 bits as `value * 255 / (2^n - 1)`; a missing alpha
//! mask, or for colours an alpha mask the flags do not call valid, reads as opaque. Every other layout (palettes, formats
//! that carry none of these flags, other bit counts) is refused with [`DdsError::UnsupportedPixelLayout`].

use crate::dds::le32;
use crate::error::{DdsError, Result};

const FLAG_ALPHA_PIXELS: u32 = 0x1;
const FLAG_ALPHA: u32 = 0x2;
const FLAG_RGB: u32 = 0x40;
const FLAG_LUMINANCE: u32 = 0x2_0000;

/// The bit count and the masks of an uncompressed pixel layout. A mask of zero means the channel is absent.
///
/// Grey has the same mask for red, green and blue, and alpha alone has none of these three.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Masks {
    /// Bits per pixel: 8, 16, 24 or 32.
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

impl Masks {
    /// Whether red, green and blue are one and the same number.
    #[must_use]
    pub const fn is_grey(&self) -> bool {
        self.red != 0 && self.red == self.green && self.green == self.blue
    }

    pub(crate) const fn surface_bytes(&self, width: u32, height: u32) -> usize {
        width as usize * height as usize * (self.bits / 8) as usize
    }
}

/// One run of set bits (and at least one).
fn is_run(mask: u32) -> bool {
    let shifted = mask >> mask.trailing_zeros().min(31);
    mask != 0 && shifted & shifted.wrapping_add(1) == 0
}

/// Whether each of these masks is one run of bits within the bit count, and none shares a bit with another.
fn are_apart(bits: u32, masks: &[u32]) -> bool {
    let mut seen = 0_u32;
    masks.iter().all(|&mask| {
        let apart = is_run(mask) && (bits >= 32 || mask >> bits == 0) && seen & mask == 0;
        seen |= mask;
        apart
    })
}

/// The masks of the pixel format in `bytes` (at least 128 long, magic and sizes already checked), or the refusal.
// source: dds-pixel-format, dds-pixel-format-masks
pub(crate) fn parse_masks(bytes: &[u8]) -> Result<Masks> {
    let flags = le32(bytes, 80);
    let bits = le32(bytes, 88);
    let [red, green, blue, alpha] = [92, 96, 100, 104].map(|at| le32(bytes, at));
    let alpha_is_valid = flags & FLAG_ALPHA_PIXELS != 0 && alpha != 0;
    let masks = if flags & FLAG_RGB != 0 {
        let alpha = if alpha_is_valid { alpha } else { 0 };
        let all = [red, green, blue, alpha];
        let used = if alpha == 0 { &all[..3] } else { &all };
        (matches!(bits, 16 | 24 | 32) && are_apart(bits, used)).then_some(all)
    } else if flags & FLAG_LUMINANCE != 0 {
        // The table of the programming guide has grey with alpha under the flag for grey alone. So an alpha mask that
        // fits is used without its flag too. With its flag it has to fit.
        let with_alpha = are_apart(bits, &[red, alpha]);
        let grey = if with_alpha { alpha } else { 0 };
        (matches!(bits, 8 | 16) && are_apart(bits, &[red]) && (with_alpha || !alpha_is_valid))
            .then_some([red, red, red, grey])
    } else if flags & FLAG_ALPHA != 0 {
        (bits == 8 && are_apart(bits, &[alpha])).then_some([0, 0, 0, alpha])
    } else {
        None
    };
    let [red, green, blue, alpha] =
        masks.ok_or(DdsError::UnsupportedPixelLayout { flags, bits })?;
    Ok(Masks {
        bits,
        red,
        green,
        blue,
        alpha,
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
