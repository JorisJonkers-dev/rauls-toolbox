// Ported-From: nvforever/nvforever-inflate
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

use std::fmt;
use std::io;

/// Why a zlib stream could not be decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum InflateError {
    /// The stream ends before its last deflate block, or its trailer is cut.
    Truncated,
    /// The reader failed; only the kind of the error is kept.
    Io(io::ErrorKind),
    /// The two bytes in front of the deflate data are not a zlib header.
    BadZlibHeader,
    /// The header asks for a preset dictionary, which no plugin stream uses.
    PresetDictionary,
    /// The deflate data is invalid; the text says why, as far as the decoder knows.
    Corrupt(String),
    /// The trailer holds an Adler-32 that is not the checksum of the output.
    ChecksumMismatch {
        /// The checksum the stream states.
        expected: u32,
        /// The checksum of the output.
        actual: u32,
    },
    /// The output is not as long as the caller was told it would be.
    SizeMismatch {
        /// The size the caller expected.
        expected: usize,
        /// The size the stream produced.
        actual: usize,
    },
    /// The output would be longer than the limit.
    OutputLimit,
}

impl fmt::Display for InflateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("compressed stream is truncated"),
            Self::Io(kind) => write!(f, "I/O error reading compressed stream: {kind}"),
            Self::BadZlibHeader => f.write_str("invalid zlib header"),
            Self::PresetDictionary => f.write_str("zlib preset dictionaries are not supported"),
            Self::Corrupt(why) => write!(f, "invalid deflate data: {why}"),
            Self::ChecksumMismatch { expected, actual } => write!(
                f,
                "adler32 mismatch: stored {expected:08x}, computed {actual:08x}"
            ),
            Self::SizeMismatch { expected, actual } => {
                write!(f, "decompressed size {actual} != expected {expected}")
            }
            Self::OutputLimit => f.write_str("decompressed output exceeds limit"),
        }
    }
}

impl std::error::Error for InflateError {}
