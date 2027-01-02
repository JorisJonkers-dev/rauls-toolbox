// SPDX-License-Identifier: GPL-3.0-only
//! The newer header, which follows the older one when that has the code `DX10`: twenty bytes with a number for the kind of
//! pixels, the shape of the texture, a mark for six sides, how many textures there are, and what the alpha is for.
//!
//! `[documented]` by Microsoft: "`DDS_HEADER_DXT10` structure" for the fields, "`DXGI_FORMAT` enumeration" for the numbers
//! and "Legacy Formats" for which older kind a number stands for. The claims are C14, C18 and C19 of
//! `specs/dds/texture-formats.md`.

use crate::blocks::BlockKind;
use crate::dds::{HEADER_LEN, check_length, le32};
use crate::error::{DdsError, Result, Shape};
use crate::masked::Masks;
use crate::texture::Layout;

// source: dds-dx10-header
/// Bytes of the newer header.
pub(crate) const LEN: usize = 20;
/// Where the pixels begin in a file that has it.
pub(crate) const DATA_AT: usize = HEADER_LEN + LEN;

/// The mark for a texture with six sides.
const CUBE: u32 = 0x4;

/// Whether the older header says that the newer one follows. The file has a whole older header.
pub(crate) fn follows(bytes: &[u8]) -> bool {
    le32(bytes, 80) & 0x4 != 0 && bytes[84..88] == *b"DX10"
}

/// The layout that the newer header names. The file has a whole older header.
pub(crate) fn layout(bytes: &[u8]) -> Result<Layout> {
    check_length(bytes, "DX10 header", HEADER_LEN, LEN)?;
    let number = le32(bytes, HEADER_LEN);
    layout_of(number).ok_or(DdsError::UnsupportedDxgiFormat(number))
}

/// Whether the newer header marks the texture as one with six sides, or the reason why it is no picture that is read.
/// The file has a whole newer header.
pub(crate) fn is_cube(bytes: &[u8]) -> Result<bool> {
    let field = |number: usize| le32(bytes, HEADER_LEN + 4 * number);
    match field(1) {
        // A writer that says nothing leaves a zero.
        0 | 3 => {}
        2 => return Err(DdsError::UnsupportedShape(Shape::Row)),
        4 => return Err(DdsError::UnsupportedShape(Shape::Depth)),
        other => return Err(DdsError::UnsupportedShape(Shape::Unknown(other))),
    }
    match field(3) {
        0 | 1 => Ok(field(2) & CUBE != 0),
        many => Err(DdsError::UnsupportedShape(Shape::List(many))),
    }
}

/// What a number of the kind of pixels stands for, when it is one that is read. Whether its colours are sRGB is left to
/// who uses the texture, because the older header has no word for it.
const fn layout_of(number: u32) -> Option<Layout> {
    const fn plain(bits: u32, [red, green, blue, alpha]: [u32; 4]) -> Layout {
        Layout::Masked(Masks {
            bits,
            red,
            green,
            blue,
            alpha,
        })
    }
    Some(match number {
        24 => plain(32, [0x3ff, 0xf_fc00, 0x3ff0_0000, 0xc000_0000]),
        28 | 29 => plain(32, [0xff, 0xff00, 0xff_0000, 0xff00_0000]),
        49 => plain(16, [0xff, 0xff00, 0, 0]),
        56 => plain(16, [0xffff, 0xffff, 0xffff, 0]),
        61 => plain(8, [0xff, 0xff, 0xff, 0]),
        65 => plain(8, [0, 0, 0, 0xff]),
        71 | 72 => Layout::Block(BlockKind::Bc1),
        74 | 75 => Layout::Block(BlockKind::Bc2),
        77 | 78 => Layout::Block(BlockKind::Bc3),
        80 => Layout::Block(BlockKind::Bc4),
        81 => Layout::Block(BlockKind::Bc4Signed),
        83 => Layout::Block(BlockKind::Bc5),
        84 => Layout::Block(BlockKind::Bc5Signed),
        85 => plain(16, [0xf800, 0x7e0, 0x1f, 0]),
        86 => plain(16, [0x7c00, 0x3e0, 0x1f, 0x8000]),
        87 | 91 => plain(32, [0xff_0000, 0xff00, 0xff, 0xff00_0000]),
        88 | 93 => plain(32, [0xff_0000, 0xff00, 0xff, 0]),
        98 | 99 => Layout::Block(BlockKind::Bc7),
        115 => plain(16, [0xf00, 0xf0, 0xf, 0xf000]),
        _ => return None,
    })
}

/// The name of a kind of pixels that is not read, for a message.
pub(crate) const fn name(number: u32) -> Option<&'static str> {
    Some(match number {
        2 => "R32G32B32A32_FLOAT",
        6 => "R32G32B32_FLOAT",
        10 => "R16G16B16A16_FLOAT",
        11 => "R16G16B16A16_UNORM",
        13 => "R16G16B16A16_SNORM",
        16 => "R32G32_FLOAT",
        26 => "R11G11B10_FLOAT",
        27 => "R8G8B8A8_TYPELESS",
        31 => "R8G8B8A8_SNORM",
        34 => "R16G16_FLOAT",
        35 => "R16G16_UNORM",
        37 => "R16G16_SNORM",
        41 => "R32_FLOAT",
        51 => "R8G8_SNORM",
        54 => "R16_FLOAT",
        58 => "R16_SNORM",
        63 => "R8_SNORM",
        67 => "R9G9B9E5_SHAREDEXP",
        68 => "R8G8_B8G8_UNORM",
        69 => "G8R8_G8B8_UNORM",
        70 => "BC1_TYPELESS",
        73 => "BC2_TYPELESS",
        76 => "BC3_TYPELESS",
        79 => "BC4_TYPELESS",
        82 => "BC5_TYPELESS",
        90 => "B8G8R8A8_TYPELESS",
        94 => "BC6H_TYPELESS",
        95 => "BC6H_UF16",
        96 => "BC6H_SF16",
        97 => "BC7_TYPELESS",
        107 => "YUY2",
        113 => "P8",
        191 => "A4B4G4R4_UNORM",
        _ => return None,
    })
}
