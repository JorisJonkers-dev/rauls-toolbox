// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-dds
//! Typed errors of the DDS crate.

use std::fmt;

use crate::image::MAX_DIMENSION;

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
    /// A DX10 extension header names a format other than BC7 (the `DXGI_FORMAT` value is given).
    UnsupportedDxgiFormat(u32),
    /// A pixel format other than DXT1, DXT3, DXT5 or ATI2 (BC1, BC2, BC3, BC5); all zero when the header gives none.
    UnsupportedFormat([u8; 4]),
    /// An uncompressed pixel layout this reader does not cover: a bit count other than 16, 24 or 32, no RGB flag,
    /// or colour masks that are not separate runs of bits.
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

/// The name of a pixel format code that this reader does not read but knows, so that a message can say what a file
/// has without repeating bytes of it [documented: Microsoft, "Programming Guide for DDS"].
fn known_name(code: [u8; 4]) -> Option<&'static str> {
    const NAMES: [&str; 9] = [
        "DXT2", "DXT4", "BC4U", "BC4S", "BC5S", "RGBG", "GRGB", "UYVY", "YUY2",
    ];
    NAMES.into_iter().find(|name| name.as_bytes() == code)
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
                write!(f, "DX10 format {n} is not supported (only BC7 is read)")
            }
            Self::UnsupportedFormat([0, 0, 0, 0]) => f.write_str(
                "the header gives no code for its pixel format (flags at offset 80, code at offset 84), \
                 expected DXT1, DXT3, DXT5 or ATI2",
            ),
            Self::UnsupportedFormat(code) => {
                let found = known_name(*code).unwrap_or("a code this reader does not know");
                write!(
                    f,
                    "the pixel format at offset 84 is not one that is read: found {found}, expected DXT1, DXT3, DXT5 or ATI2"
                )
            }
            Self::UnsupportedPixelLayout { flags, bits } => {
                write!(
                    f,
                    "the pixel layout at offset 80 (flags {flags:#x}, {bits} bits) is not one that is read: \
                     expected RGB of 16, 24 or 32 bits with a mask of its own for each colour"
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
