// Ported-From: nvforever/nvforever-esm-container
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

use std::fmt;

use nvdata_inflate::InflateError;
use nvdata_resolve::RawFormId;

use super::signature_text;

/// What is wrong with the bytes of a subrecord area, and where in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubrecordError {
    /// The offset in the record's data of the subrecord that is wrong.
    pub at: usize,
    /// What is wrong.
    pub fault: SubrecordFault,
}

/// The faults of a subrecord area.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SubrecordFault {
    /// Fewer bytes are left than a subrecord header needs.
    HeaderCut,
    /// A size marker (`XXXX`) whose own size is not 4.
    MarkerSize(u16),
    /// The subrecord after a size marker has a size of its own that is not 0.
    SizeAfterMarker(u16),
    /// The area ends with a size marker and no subrecord after it.
    MarkerAtEnd,
    /// The data of a subrecord runs past the end of the area.
    DataCut {
        /// The subrecord's signature.
        signature: [u8; 4],
        /// The size it declares.
        size: usize,
    },
}

impl fmt::Display for SubrecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "subrecord at +{}: ", self.at)?;
        match &self.fault {
            SubrecordFault::HeaderCut => f.write_str("too few bytes for a subrecord header"),
            SubrecordFault::MarkerSize(size) => {
                write!(f, "a size marker with size {size}, expected 4")
            }
            SubrecordFault::SizeAfterMarker(size) => {
                write!(
                    f,
                    "the subrecord after a size marker has a size of {size}, expected 0"
                )
            }
            SubrecordFault::MarkerAtEnd => f.write_str("a size marker at the end of the data"),
            SubrecordFault::DataCut { signature, size } => write!(
                f,
                "{} declares {size} bytes of data and the data ends first",
                signature_text(signature)
            ),
        }
    }
}

impl std::error::Error for SubrecordError {}

/// Why the container of a plugin could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContainerError {
    /// Fewer bytes are left in a group (or the file) than a header needs.
    TrailingBytes {
        /// Where the bytes start.
        offset: u64,
        /// How many there are.
        len: usize,
    },
    /// A record or a group declares more bytes than its container holds.
    SizeOverrun {
        /// The offset of the record or group header.
        offset: u64,
        /// Its signature.
        signature: [u8; 4],
        /// The size it declares.
        size: u32,
    },
    /// A group declares a size below the 24 bytes of its own header.
    GroupTooSmall {
        /// The offset of the group header.
        offset: u64,
        /// The size it declares.
        size: u32,
    },
    /// Groups nest deeper than the limit.
    TooDeep {
        /// The offset of the group that is too deep.
        offset: u64,
        /// The limit.
        limit: usize,
    },
    /// The file holds more records and groups than the limit.
    TooManyNodes {
        /// The limit.
        limit: usize,
    },
    /// The file does not start with a header record.
    NotAPlugin,
    /// A compressed record declares an inflated size above the limit.
    DeclaredSizeOverLimit {
        /// The offset of the record header.
        offset: u64,
        /// The record's form id as the file stores it.
        form_id: RawFormId,
        /// The size it declares.
        declared: usize,
        /// The limit.
        limit: usize,
    },
    /// A compressed record has fewer than the four bytes of its declared size.
    CompressedTooShort {
        /// The offset of the record header.
        offset: u64,
        /// The record's form id as the file stores it.
        form_id: RawFormId,
    },
    /// The compressed data of a record does not inflate to what it declares.
    Decompress {
        /// The offset of the record header.
        offset: u64,
        /// The record's form id as the file stores it.
        form_id: RawFormId,
        /// What the inflater says.
        error: InflateError,
    },
    /// The subrecords of a record are wrong.
    Subrecord {
        /// The offset of the record header.
        record_offset: u64,
        /// The record's signature.
        signature: [u8; 4],
        /// What is wrong.
        error: SubrecordError,
    },
}

impl fmt::Display for ContainerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TrailingBytes { offset, len } => write!(
                f,
                "structure error at 0x{offset:x}: {len} trailing bytes, too short for a header"
            ),
            Self::SizeOverrun {
                offset,
                signature,
                size,
            } => write!(
                f,
                "structure error at 0x{offset:x}: {} declares {size} bytes, more than its container holds",
                signature_text(signature)
            ),
            Self::GroupTooSmall { offset, size } => write!(
                f,
                "structure error at 0x{offset:x}: a group of size {size} is smaller than its own header"
            ),
            Self::TooDeep { offset, limit } => write!(
                f,
                "structure error at 0x{offset:x}: groups nested deeper than {limit} levels"
            ),
            Self::TooManyNodes { limit } => {
                write!(f, "more than {limit} records and groups in one file")
            }
            Self::NotAPlugin => f.write_str("the file does not start with a header record"),
            Self::DeclaredSizeOverLimit {
                offset,
                form_id,
                declared,
                limit,
            } => write!(
                f,
                "cannot decompress record {form_id} at 0x{offset:x}: declared size {declared} is over the {limit}-byte limit"
            ),
            Self::CompressedTooShort { offset, form_id } => write!(
                f,
                "cannot decompress record {form_id} at 0x{offset:x}: compressed data shorter than 4 bytes"
            ),
            Self::Decompress {
                offset,
                form_id,
                error,
            } => write!(
                f,
                "cannot decompress record {form_id} at 0x{offset:x}: {error}"
            ),
            Self::Subrecord {
                record_offset,
                signature,
                error,
            } => write!(
                f,
                "record {} at 0x{record_offset:x}: {error}",
                signature_text(signature)
            ),
        }
    }
}

impl std::error::Error for ContainerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Decompress { error, .. } => Some(error),
            Self::Subrecord { error, .. } => Some(error),
            _ => None,
        }
    }
}

/// Why a tree of records could not be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteError {
    /// The data of a record is longer than the 32 bits of its size field.
    RecordTooLarge {
        /// The length.
        len: usize,
    },
    /// A group, with its header, is longer than the 32 bits of its size field.
    GroupTooLarge {
        /// The length.
        len: usize,
    },
    /// The data of a subrecord is longer than the 32 bits of the size marker.
    SubrecordTooLarge {
        /// The length.
        len: usize,
    },
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RecordTooLarge { len } => {
                write!(f, "a record of {len} bytes does not fit its size field")
            }
            Self::GroupTooLarge { len } => {
                write!(f, "a group of {len} bytes does not fit its size field")
            }
            Self::SubrecordTooLarge { len } => {
                write!(f, "a subrecord of {len} bytes does not fit its size marker")
            }
        }
    }
}

impl std::error::Error for WriteError {}
