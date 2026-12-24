// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-nif
//! Typed errors of the NIF reader and writer.

use std::fmt;

/// What can go wrong reading or writing a NIF.
///
/// An offset counts from the start of the bytes that were read: of the file, or of the block for an error inside an
/// [`NifError::InBlock`] and for one of [`Body::parse`](crate::Body::parse). The text of an error gives both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NifError {
    /// The input ended while `needed` more bytes were wanted at offset `at`.
    Truncated {
        /// Offset where the read started.
        at: usize,
        /// Bytes wanted.
        needed: usize,
    },
    /// The first line is not the Gamebryo header string for a supported version.
    BadMagic,
    /// A version other than 20.2.0.7 (carried as its `u32`).
    UnsupportedVersion(u32),
    /// The file is big endian, which this reader does not handle.
    UnsupportedEndian(u8),
    /// A count that cannot fit in the bytes that remain.
    BadCount {
        /// What is counted.
        what: &'static str,
        /// Its value.
        count: u32,
        /// Offset where the counted things should begin.
        at: usize,
        /// The most of them that the bytes from there can hold.
        room: usize,
    },
    /// The header gives more blocks than this reader takes ([`MAX_BLOCKS`](crate::MAX_BLOCKS)).
    TooManyBlocks {
        /// The number of blocks in the header.
        count: u32,
        /// The limit.
        limit: usize,
    },
    /// A block names a type index that is not in the block type table.
    BadBlockType {
        /// Block index.
        block: usize,
        /// The offending index.
        index: u16,
        /// Offset of the index.
        at: usize,
        /// How many types the table has.
        types: usize,
    },
    /// A typed block did not use exactly the bytes the header gives it.
    BlockSizeMismatch {
        /// Block index.
        block: usize,
        /// Offset of the block.
        at: usize,
        /// Size from the header.
        declared: u32,
        /// Bytes the typed layout consumed.
        used: usize,
    },
    /// The size of a block runs past the end of the file.
    BlocksOverrun {
        /// Block index.
        block: usize,
        /// Offset of the block.
        at: usize,
        /// Size from the header.
        declared: u32,
        /// Bytes from the start of the block to the end of the file.
        left: usize,
    },
    /// The content of a block does not fit the layout of its type.
    InBlock {
        /// Block index.
        block: usize,
        /// Offset of the block.
        start: usize,
        /// What is wrong, with offsets that count from the start of the block.
        error: Box<NifError>,
    },
    /// Bytes remain after the footer.
    TrailingBytes(usize),
    /// Two places name a block that only one may name.
    NamedTwice {
        /// What the block is for them.
        what: &'static str,
        /// Block index.
        block: usize,
    },
    /// A value to be written is inconsistent with the rest (a count that disagrees with its array, a type
    /// name that does not match the block, a number that does not fit its field), or a file that reads is not laid
    /// out like the kind of file that was asked for.
    Inconsistent(&'static str),
}

/// A place in the file, given as an offset inside a block when there is one.
struct Place {
    at: usize,
    block_start: Option<usize>,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { at, block_start } = self;
        match block_start {
            Some(start) => write!(
                f,
                "offset {at} of the block (offset {} of the file)",
                start.saturating_add(*at)
            ),
            None => write!(f, "offset {at}"),
        }
    }
}

impl NifError {
    /// Writes the error; `block_start` is the offset of the block it is about, if its own offsets count from there.
    fn describe(&self, f: &mut fmt::Formatter<'_>, block_start: Option<usize>) -> fmt::Result {
        let place = |at: usize| Place { at, block_start };
        match self {
            Self::Truncated { at, needed } => {
                let whole = block_start.map_or("data", |_| "block");
                write!(
                    f,
                    "{needed} more bytes should follow at {}, but the {whole} ends before that",
                    place(*at)
                )
            }
            Self::BadMagic => f.write_str(
                "the first line is not that of a Gamebryo file of version 20.2.0.7, the only one read",
            ),
            Self::UnsupportedVersion(v) => {
                write!(
                    f,
                    "the version at offset 39 is {v:#010x}, expected 0x14020007 (20.2.0.7)"
                )
            }
            Self::UnsupportedEndian(e) => {
                write!(
                    f,
                    "the byte order marker at offset 43 is {e}, expected 1 (little endian)"
                )
            }
            Self::BadCount {
                what,
                count,
                at,
                room,
            } => write!(
                f,
                "{count} {what} should follow at {}, but there is room for {room} at most",
                place(*at)
            ),
            Self::TooManyBlocks { count, limit } => {
                write!(
                    f,
                    "the header gives {count} blocks (at offset 48), more than the limit of {limit}"
                )
            }
            Self::BadBlockType {
                block,
                index,
                at,
                types,
            } => write!(
                f,
                "block {block} has type number {index} (at {}), but the file names {types} types",
                place(*at)
            ),
            Self::BlockSizeMismatch {
                block,
                at,
                declared,
                used,
            } => write!(
                f,
                "block {block} at {} has {declared} bytes by the header, but its fields take {used}",
                place(*at)
            ),
            Self::BlocksOverrun {
                block,
                at,
                declared,
                left,
            } => write!(
                f,
                "block {block} at {} has {declared} bytes by the header, but the file ends {left} bytes after its start",
                place(*at)
            ),
            Self::InBlock {
                block,
                start,
                error,
            } => {
                write!(f, "block {block} at offset {start}: ")?;
                error.describe(f, Some(*start))
            }
            Self::TrailingBytes(n) => write!(f, "{n} bytes after the footer, where the file should end"),
            Self::NamedTwice { what, block } => {
                write!(f, "block {block} is named twice as {what}, expected once")
            }
            Self::Inconsistent(what) => write!(f, "inconsistent value: {what}"),
        }
    }
}

impl fmt::Display for NifError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.describe(f, None)
    }
}

impl std::error::Error for NifError {}

/// Result alias for this crate.
pub type Result<T> = std::result::Result<T, NifError>;
