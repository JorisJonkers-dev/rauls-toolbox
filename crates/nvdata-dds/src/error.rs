// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-dds
//! Typed errors of the DDS crate.

use std::fmt;

use crate::blocks::BlockKind;
use crate::image::MAX_DIMENSION;
use crate::newer;

/// What can go wrong building, writing or reading a DDS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DdsError {
    /// A width or height of zero or above the cap.
    BadDimensions {
        /// Width asked for.
        width: u32,
        /// Height asked for.
        height: u32,
    },
    /// The pixel buffer length is not `width * height * 4`.
    BadPixelBuffer,
    /// The file ends before the end of a part of it: a header, or the pixels a header describes.
    Truncated {
        /// The part that is cut off.
        part: &'static str,
        /// Offset where the part begins.
        at: usize,
        /// Bytes the part takes.
        needed: usize,
        /// Bytes from `at` to the end of the file.
        found: usize,
    },
    /// The file does not begin with the DDS mark, or one of the two structure sizes in the header is wrong.
    BadHeader {
        /// The field.
        field: &'static str,
        /// Offset of the field.
        at: usize,
        /// The one value it may have (a little-endian number).
        expected: u32,
        /// The value it has.
        found: u32,
    },
    /// The file has a DX10 extension header where only a legacy header is accepted.
    Dx10Header,
    /// A DX10 extension header names a format that is not read (the `DXGI_FORMAT` value is given).
    UnsupportedDxgiFormat(u32),
    /// A code for the pixel format that is not read; all zero when the header gives none and one is needed.
    UnsupportedFormat([u8; 4]),
    /// The file is no flat texture and no cube.
    UnsupportedShape(Shape),
    /// The texture has no side of this number, counted from 0.
    NoSide(usize),
    /// The texture has no size of this level, counted from 0 (the largest size).
    NoLevel(u32),
    /// Reading from the reader failed before the bytes were complete.
    Io {
        /// The part that was being read.
        part: &'static str,
        /// The kind of the failure.
        kind: std::io::ErrorKind,
    },
    /// An uncompressed pixel layout this reader does not cover: another bit count, neither colours, grey nor alpha,
    /// or masks that are not separate runs of bits.
    UnsupportedPixelLayout {
        /// The flags field of the pixel format.
        flags: u32,
        /// The RGB bit count field.
        bits: u32,
    },
    /// More mip levels than a texture of this size can have.
    BadMipCount {
        /// The count.
        count: u32,
        /// The most the size allows.
        most: u32,
    },
    /// The container library refused the write.
    Container(String),
}

/// What a file holds in place of a flat texture or the six sides of a cube.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Pictures that lie behind each other.
    Depth,
    /// One row of pixels.
    Row,
    /// So many textures, or cubes, in one file.
    List(u32),
    /// A number for the shape that no page names.
    Unknown(u32),
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Depth => f.write_str("a texture with depth"),
            Self::Row => f.write_str("a single row of pixels"),
            Self::List(count) => write!(f, "a list of {count} textures"),
            Self::Unknown(number) => write!(f, "of a shape with the number {number}"),
        }
    }
}

/// The name of a pixel format code that is not read but known, so that a message can say what a file has without
/// repeating bytes of it [documented: Microsoft, "Programming Guide for DDS"]. Some of the codes are numbers.
fn known_name(code: [u8; 4]) -> Option<&'static str> {
    const NAMES: [&str; 11] = [
        "DXT2", "DXT4", "ATI1", "BC4U", "BC4S", "BC5U", "BC5S", "RGBG", "GRGB", "UYVY", "YUY2",
    ];
    const NUMBERS: [(u32, &str); 9] = [
        (36, "A16B16G16R16"),
        (110, "Q16W16V16U16"),
        (111, "R16F"),
        (112, "G16R16F"),
        (113, "A16B16G16R16F"),
        (114, "R32F"),
        (115, "G32R32F"),
        (116, "A32B32G32R32F"),
        (117, "CxV8U8"),
    ];
    let number = u32::from_le_bytes(code);
    let named = NAMES.into_iter().find(|name| name.as_bytes() == code);
    named.or_else(|| {
        let known = NUMBERS.into_iter().find(|(known, _)| *known == number);
        known.map(|(_, name)| name)
    })
}

impl fmt::Display for DdsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadDimensions { width, height } => write!(
                f,
                "the size is {width} by {height} pixels, expected 1 to {MAX_DIMENSION} each way"
            ),
            Self::BadPixelBuffer => write!(f, "pixel buffer length does not match the dimensions"),
            Self::Truncated {
                part,
                at,
                needed,
                found,
            } => write!(
                f,
                "the file is cut off: the {part} takes {needed} bytes from offset {at}, but only {found} follow"
            ),
            Self::BadHeader { at: 0, .. } => {
                f.write_str("this is no DDS file: it does not begin with the letters `DDS`")
            }
            Self::BadHeader {
                field,
                at,
                expected,
                found,
            } => write!(
                f,
                "the {field} at offset {at} is {found}, expected {expected}"
            ),
            Self::Dx10Header => write!(f, "DX10 extension headers are not supported"),
            Self::UnsupportedDxgiFormat(n) => {
                write!(f, "the DX10 header at offset 128 names the pixel format {n}")?;
                if let Some(name) = newer::name(*n) {
                    write!(f, " ({name})")?;
                }
                f.write_str(
                    ", which is not one that is read: expected BC1 to BC5, BC7, or plain colours, grey or alpha",
                )
            }
            Self::UnsupportedShape(shape) => write!(
                f,
                "the file is {shape}, expected a flat texture or the six sides of a cube"
            ),
            Self::NoSide(side) => write!(f, "the texture has no side with the number {side}"),
            Self::NoLevel(level) => write!(f, "the texture has no size with the level {level}"),
            Self::Io { part, kind } => write!(f, "reading the {part} failed: {kind}"),
            Self::UnsupportedFormat([0, 0, 0, 0]) => f.write_str(
                "the header gives no code for its pixel format (flags at offset 80, code at offset 84), \
                 expected DXT1, DXT3, DXT5 or ATI2",
            ),
            Self::UnsupportedFormat(code) => {
                let found = known_name(*code).unwrap_or("a code this reader does not know");
                // Only the readers of what this crate writes refuse a kind that the other ones read.
                let more = if BlockKind::from_four_cc(*code).is_some() {
                    "DXT5 or ATI2"
                } else {
                    "DXT5, ATI1, ATI2, BC4U, BC4S, BC5U or BC5S"
                };
                write!(
                    f,
                    "the pixel format at offset 84 is not one that is read: found {found}, expected DXT1, DXT3, {more}"
                )
            }
            Self::UnsupportedPixelLayout { flags, bits } => {
                write!(
                    f,
                    "the pixel layout at offset 80 (flags {flags:#x}, {bits} bits) is not one that is read: \
                     expected RGB of 16, 24 or 32 bits with a mask of its own for each colour, grey of 8 or 16 bits, \
                     or alpha of 8 bits"
                )
            }
            Self::BadMipCount { count, most } => write!(
                f,
                "the level count at offset 28 is {count}, expected {most} at most for this size"
            ),
            Self::Container(m) => write!(f, "container error: {m}"),
        }
    }
}

impl std::error::Error for DdsError {}

/// Result alias for this crate.
pub type Result<T> = std::result::Result<T, DdsError>;
