// SPDX-License-Identifier: GPL-3.0-only
//! Reading a texture: the older header and the newer one, blocks and plain pixels, one side and six, with every level.
//!
//! Where the levels and the sides lie is `[documented]` by Microsoft ("DDS File Layout for Textures", "DDS File Layout
//! for Cubic Environment Maps" and "`DDS_HEADER` structure"); the claims are C11, C18 and C19 of
//! `specs/dds/texture-formats.md`.

use crate::blocks::BlockKind;
use crate::dds::{
    EVERY_LEVEL, HEADER_LEN, check_field, check_header, check_length, check_start, le32,
    level_count,
};
use crate::error::{DdsError, Result, Shape};
use crate::image::{Image, check_dimensions};
use crate::masked::{Masks, parse_masks, unpack};
use crate::newer;
use crate::resize::mip_size;

const LARGEST_LEVEL: &str = "largest level";
const ONE_SIDE: &str = "side with all its levels";
/// The mark of the older header for a texture with depth.
const VOLUME: u32 = 0x20_0000;

/// How the pixels of a texture are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layout {
    /// Block-compressed.
    Block(BlockKind),
    /// Uncompressed, packed pixels described by masks.
    Masked(Masks),
}

impl Layout {
    /// Bytes of one level.
    pub(crate) fn surface_bytes(&self, width: u32, height: u32) -> usize {
        match self {
            Self::Block(kind) => kind.surface_bytes(width, height),
            Self::Masked(masks) => masks.surface_bytes(width, height),
        }
    }

    /// One level as RGBA. `data` has all of it and may go on.
    fn decode(&self, data: &[u8], width: u32, height: u32) -> Result<Image> {
        match self {
            Self::Block(kind) => {
                kind.decode(&data[..kind.surface_bytes(width, height)], width, height)
            }
            Self::Masked(masks) => {
                let count = width as usize * height as usize;
                Image::new(width, height, unpack(data, count, masks))
            }
        }
    }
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
    /// The sizes of the levels, the largest first.
    pub(crate) fn levels(&self) -> impl Iterator<Item = (u32, u32)> + use<> {
        let (width, height) = (self.width, self.height);
        (0..self.mip_count).map(move |level| mip_size(width, height, level))
    }

    /// Bytes of all levels of one side.
    #[must_use]
    pub fn data_bytes(&self) -> usize {
        self.levels()
            .map(|(width, height)| self.layout.surface_bytes(width, height))
            .sum()
    }

    /// Whether both sides of the largest level are a multiple of four. A graphics card takes blocks only so.
    #[must_use]
    pub const fn has_whole_blocks(&self) -> bool {
        self.width.is_multiple_of(4) && self.height.is_multiple_of(4)
    }
}

/// How many sides a texture has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sides {
    /// It is flat.
    One,
    /// The six sides of a cube, in the order positive and negative X, Y and Z.
    Six,
    /// It says that it is a cube and has only so many of the six sides.
    Missing(u32),
}

impl Sides {
    /// The mark of the older header for a cube, and those for each of its sides.
    const CUBE: u32 = 0x200;
    const EACH: u32 = 0xfc00;

    /// What the second word of capabilities in the older header says.
    pub(crate) const fn of(capabilities: u32) -> Self {
        if capabilities & Self::CUBE == 0 {
            return Self::One;
        }
        match (capabilities & Self::EACH).count_ones() {
            6 => Self::Six,
            fewer => Self::Missing(fewer),
        }
    }

    /// The sides that can be asked for. A file always has a first one.
    pub(crate) const fn count(self) -> usize {
        match self {
            Self::One | Self::Missing(0) => 1,
            Self::Six => 6,
            Self::Missing(some) => some as usize,
        }
    }
}

/// A texture whose headers are in order and whose first side has all its levels.
#[derive(Debug, Clone, Copy)]
pub struct Texture<'a> {
    header: TextureHeader,
    sides: Sides,
    file: &'a [u8],
    /// Where the pixels begin.
    data_at: usize,
}

/// What the headers say of the pixels, without the count of the levels or the length of the file looked at.
struct Start {
    width: u32,
    height: u32,
    layout: Layout,
    /// Where the pixels begin.
    data_at: usize,
}

impl Start {
    // source: dds-header-layout, dds-pixel-format, dds-fourcc-formats, dds-reader-validation, dds-dx10-header
    fn read(bytes: &[u8]) -> Result<Self> {
        check_start(bytes)?;
        let newer = newer::follows(bytes);
        if !newer {
            check_field(bytes, "pixel format size", 76, 32)?;
        }
        let (height, width) = (le32(bytes, 12), le32(bytes, 16));
        check_dimensions(width, height)?;
        let layout = if newer {
            newer::layout(bytes)?
        } else if le32(bytes, 80) & 0x4 == 0 {
            Layout::Masked(parse_masks(bytes)?)
        } else {
            let code = [bytes[84], bytes[85], bytes[86], bytes[87]];
            let kind = BlockKind::from_four_cc(code);
            Layout::Block(kind.ok_or(DdsError::UnsupportedFormat(code))?)
        };
        Ok(Self {
            width,
            height,
            layout,
            data_at: if newer { newer::DATA_AT } else { HEADER_LEN },
        })
    }
}

/// The header of the texture, its sides and where the pixels begin, from a whole older header (and the newer one
/// when it follows). The length of the file is not looked at, so a file cut off behind the header still gives its
/// shape; [`Texture::read`] and `partial` check the length themselves. Shared with `partial`, which reads a file
/// in parts.
pub(crate) fn read_shape(bytes: &[u8]) -> Result<(TextureHeader, Sides, usize)> {
    check_header(bytes)?;
    let start = Start::read(bytes)?;
    let capabilities = le32(bytes, 112);
    let sides = if newer::follows(bytes) && newer::is_cube(bytes)? {
        Sides::Six
    } else {
        Sides::of(capabilities)
    };
    if capabilities & VOLUME != 0 && le32(bytes, 24) > 1 {
        return Err(DdsError::UnsupportedShape(Shape::Depth));
    }
    let header = TextureHeader {
        width: start.width,
        height: start.height,
        mip_count: level_count(bytes, start.width, start.height)?,
        layout: start.layout,
    };
    Ok((header, sides, start.data_at))
}

impl<'a> Texture<'a> {
    /// Reads the headers of a file, the older one alone or with the newer one, and checks that every level of its first
    /// side is there. Bytes behind that are no fault.
    ///
    /// # Errors
    /// [`DdsError::Truncated`], [`DdsError::BadHeader`], [`DdsError::BadDimensions`], [`DdsError::BadMipCount`], and
    /// for a kind that is not read [`DdsError::UnsupportedFormat`], [`DdsError::UnsupportedDxgiFormat`],
    /// [`DdsError::UnsupportedPixelLayout`] or [`DdsError::UnsupportedShape`].
    // source: dds-header-layout, dds-mip-chain
    pub fn read(file: &'a [u8]) -> Result<Self> {
        let (header, sides, data_at) = read_shape(file)?;
        check_length(file, EVERY_LEVEL, data_at, header.data_bytes())?;
        Ok(Self {
            header,
            sides,
            file,
            data_at,
        })
    }

    /// The size, the count of the levels and the layout.
    #[must_use]
    pub const fn header(&self) -> &TextureHeader {
        &self.header
    }

    /// How many sides it says that it has. Only the first one is known to be there.
    #[must_use]
    pub const fn sides(&self) -> Sides {
        self.sides
    }

    /// The bytes of a side as they are stored, all its levels one after the other. The first side is number 0.
    ///
    /// # Errors
    /// [`DdsError::NoSide`] when it has no side of this number, and [`DdsError::Truncated`] when the file ends before
    /// the end of it.
    pub fn stored(&self, side: usize) -> Result<&'a [u8]> {
        if side >= self.sides.count() {
            return Err(DdsError::NoSide(side));
        }
        let length = self.header.data_bytes();
        let from = length.saturating_mul(side).saturating_add(self.data_at);
        let rest = self.file.get(from..).unwrap_or_default();
        rest.get(..length).ok_or(DdsError::Truncated {
            part: ONE_SIDE,
            at: from,
            needed: length,
            found: rest.len(),
        })
    }

    /// Every level of a side as RGBA, the largest first.
    ///
    /// # Errors
    /// As [`Texture::stored`].
    pub fn decode(&self, side: usize) -> Result<Vec<Image>> {
        let mut stored = self.stored(side)?;
        let layout = self.header.layout;
        let levels = self.header.levels().map(|(width, height)| {
            let (level, rest) = stored.split_at(layout.surface_bytes(width, height));
            stored = rest;
            layout.decode(level, width, height)
        });
        levels.collect()
    }
}

/// Read and validate the header of a file that has the older header alone, blocks or plain pixels. The data must be long
/// enough for every level. [`Texture::read`] reads both headers.
///
/// # Errors
/// [`DdsError::Dx10Header`] for a file with the newer header, else as [`Texture::read`].
pub fn read_texture_header(bytes: &[u8]) -> Result<TextureHeader> {
    older(bytes).map(|texture| texture.header)
}

/// Decode every mip level of a file that has the older header alone to RGBA, largest first. Of a cube it is the first
/// side.
///
/// # Errors
/// Anything [`read_texture_header`] refuses.
pub fn decode_texture(bytes: &[u8]) -> Result<Vec<Image>> {
    older(bytes)?.decode(0)
}

fn older(bytes: &[u8]) -> Result<Texture<'_>> {
    check_header(bytes)?;
    if newer::follows(bytes) {
        check_dimensions(le32(bytes, 16), le32(bytes, 12))?;
        return Err(DdsError::Dx10Header);
    }
    Texture::read(bytes)
}

/// Decode the largest level of a DDS to RGBA, whichever header and layout it has.
///
/// Nothing else is looked at: a file whose smaller levels are cut off, or whose level count is wrong, still gives its
/// largest level. [`Texture::read`], [`decode`](crate::decode) and [`decode_texture`] refuse such a file.
///
/// # Errors
/// [`DdsError::Truncated`], [`DdsError::BadHeader`], [`DdsError::BadDimensions`], [`DdsError::UnsupportedFormat`],
/// [`DdsError::UnsupportedPixelLayout`] or [`DdsError::UnsupportedDxgiFormat`].
pub fn decode_image(bytes: &[u8]) -> Result<Image> {
    let Start {
        width,
        height,
        layout,
        data_at,
    } = Start::read(bytes)?;
    let size = layout.surface_bytes(width, height);
    check_length(bytes, LARGEST_LEVEL, data_at, size)?;
    layout.decode(&bytes[data_at..data_at + size], width, height)
}
