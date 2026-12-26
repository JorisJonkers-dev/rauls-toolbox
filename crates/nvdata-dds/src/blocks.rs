// SPDX-License-Identifier: GPL-3.0-only
//! The kinds of 4 by 4 blocks that are read, their codes in the older header, and what a block of each holds.
//!
//! `[documented]` by Microsoft: the codes ("Programming Guide for DDS" and "Texture Block Compression in Direct3D 11"),
//! and the blocks of BC4 and BC5 ("Block Compression (Direct3D 10)"). `[documented]` by Khronos: how a signed number is
//! read (Data Format Specification 1.4, sections 19.1 to 19.4). The claims are C15 to C17 of
//! `specs/dds/texture-formats.md`.

use crate::bc7;
use crate::dds::Format;
use crate::error::Result;
use crate::image::Image;

/// How the 4 by 4 blocks of a texture are stored. [`Format`] has those that this crate writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockKind {
    /// Colour, with alpha that is on or off.
    Bc1,
    /// Colour, with 4 bits of alpha for each pixel.
    Bc2,
    /// Colour, with alpha between two values of 8 bits.
    Bc3,
    /// One channel, from 0 to 1. It is read as grey.
    Bc4,
    /// One channel, from -1 to 1. It is read as grey, with 0 in the middle of what 8 bits hold.
    Bc4Signed,
    /// Two channels, from 0 to 1. They are read as red and green.
    Bc5,
    /// Two channels, from -1 to 1, with 0 in the middle of what 8 bits hold.
    Bc5Signed,
    /// Colour and alpha, in one of eight ways for each block.
    Bc7,
}

impl BlockKind {
    /// The kind with this code in the older header.
    pub(crate) const fn from_four_cc(code: [u8; 4]) -> Option<Self> {
        Some(match &code {
            b"DXT1" => Self::Bc1,
            b"DXT3" => Self::Bc2,
            b"DXT5" => Self::Bc3,
            b"ATI1" | b"BC4U" => Self::Bc4,
            b"BC4S" => Self::Bc4Signed,
            b"ATI2" | b"BC5U" => Self::Bc5,
            b"BC5S" => Self::Bc5Signed,
            _ => return None,
        })
    }

    /// Bytes of a block.
    #[must_use]
    pub const fn block_bytes(self) -> usize {
        match self {
            Self::Bc1 | Self::Bc4 | Self::Bc4Signed => 8,
            Self::Bc2 | Self::Bc3 | Self::Bc5 | Self::Bc5Signed | Self::Bc7 => 16,
        }
    }

    /// Bytes of one level of `width` by `height` pixels. A block that is not full takes the room of a whole one.
    #[must_use]
    pub fn surface_bytes(self, width: u32, height: u32) -> usize {
        let blocks = |side: u32| (side as usize).div_ceil(4).max(1);
        blocks(width) * blocks(height) * self.block_bytes()
    }

    /// Turns the numbers of signed blocks into those of the unsigned kind, 128 higher, and leaves every other kind as
    /// it is. So a texture of either kind reads the same: 0 is in the middle, as in the usual texture of directions.
    ///
    /// A block of one channel begins with two numbers of 8 bits, and every other value lies between them or is the
    /// lowest or the highest one. So only these two change. Which of them is the larger one, which says how the block is
    /// read, stays as it is.
    pub fn make_unsigned(self, blocks: &mut [u8]) {
        if matches!(self, Self::Bc4Signed | Self::Bc5Signed) {
            for channel in blocks.as_chunks_mut::<8>().0 {
                channel[0] ^= 0x80;
                channel[1] ^= 0x80;
            }
        }
    }

    /// One level as RGBA. `data` has every block of it.
    pub(crate) fn decode(self, data: &[u8], width: u32, height: u32) -> Result<Image> {
        let format = match self {
            Self::Bc1 => texpresso::Format::Bc1,
            Self::Bc2 => texpresso::Format::Bc2,
            Self::Bc3 => texpresso::Format::Bc3,
            Self::Bc4 | Self::Bc4Signed => texpresso::Format::Bc4,
            Self::Bc5 | Self::Bc5Signed => texpresso::Format::Bc5,
            Self::Bc7 => {
                let rgba = bc7::decode_surface(data, width as usize, height as usize);
                return Image::new(width, height, rgba);
            }
        };
        let unsigned: Vec<u8>;
        let data = if matches!(self, Self::Bc4Signed | Self::Bc5Signed) {
            let mut blocks = data.to_vec();
            self.make_unsigned(&mut blocks);
            unsigned = blocks;
            &unsigned
        } else {
            data
        };
        let mut rgba = vec![0_u8; width as usize * height as usize * 4];
        format.decompress(data, width as usize, height as usize, &mut rgba);
        Image::new(width, height, rgba)
    }
}

impl From<Format> for BlockKind {
    fn from(format: Format) -> Self {
        match format {
            Format::Bc1 => Self::Bc1,
            Format::Bc2 => Self::Bc2,
            Format::Bc3 => Self::Bc3,
            Format::Bc5 => Self::Bc5,
        }
    }
}
