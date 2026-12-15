// Ported-From: nvforever/nvforever-inflate
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).
//
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-inflate/src/lib.rs: inflate_raw
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-inflate/src/lib.rs: Trailer
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-inflate/src/lib.rs: zlib_decompress
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-inflate/src/lib.rs: zlib_decompress_ex
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-inflate/src/lib.rs: check_zlib_header

//! Inflating a whole zlib stream, and what is said about its trailer.
//!
//! The deflate body is inflated by `flate2` in raw mode with the `zlib-rs` backend; the zlib header and the Adler-32
//! trailer are read here, because a stream in game data can lack the trailer or carry a wrong one, and a reader has to
//! be told which instead of refusing the stream.

use flate2::{Decompress, FlushDecompress, Status};

use crate::adler::adler32;
use crate::error::InflateError;

/// The most bytes an output may have when the caller does not say how long it must be. A stream whose size is
/// declared is limited to that size, so this applies to streams that declare none.
pub const MAX_UNSIZED_OUTPUT: usize = 256 * 1024 * 1024;

/// The ratio up to which the output buffer is reserved ahead from the input length. Deflate's best ratio is about
/// 1032 to 1; the buffer grows past this guess when the data needs it, so a lying size cannot reserve memory.
const RESERVE_RATIO: usize = 64;

/// The smallest step by which the output buffer grows.
const MIN_GROWTH: usize = 4096;

pub(crate) fn corrupt(error: &flate2::DecompressError) -> InflateError {
    // zlib-rs names the specific fault only when it is hit at the start of a call; mid-call it reports its
    // internal state, which says nothing to a reader.
    let why = match error.message() {
        Some(message) if !message.contains("bad state") => message.to_owned(),
        _ => "corrupt deflate stream".to_owned(),
    };
    InflateError::Corrupt(why)
}

fn total(count: u64) -> usize {
    // The decoder never reads or writes more than a slice holds, so the totals fit in a usize.
    usize::try_from(count).unwrap_or(usize::MAX)
}

/// Inflates a raw deflate stream. Returns the output and the number of input bytes consumed; bytes after the final
/// block (a zlib trailer, for one) are not consumed.
///
/// `size_hint` only sizes the first reservation. `limit` is the most output allowed: more is
/// [`InflateError::OutputLimit`], exactly `limit` is accepted.
///
/// # Errors
/// [`InflateError::Corrupt`] for invalid data, [`InflateError::Truncated`] when the input ends first and
/// [`InflateError::OutputLimit`] when the output passes `limit`.
pub fn inflate_raw(
    input: &[u8],
    size_hint: usize,
    limit: usize,
) -> Result<(Vec<u8>, usize), InflateError> {
    let reserve = size_hint
        .min(limit)
        .min(input.len().saturating_mul(RESERVE_RATIO).max(MIN_GROWTH));
    // One byte of room past `limit` tells "exactly limit" from "more".
    let hard = limit.saturating_add(1);
    let mut out: Vec<u8> = Vec::with_capacity(reserve.min(hard));
    let mut decoder = Decompress::new(false);
    loop {
        if out.len() == out.capacity() {
            let grow = out
                .capacity()
                .max(MIN_GROWTH)
                .min(hard.saturating_sub(out.len()));
            out.reserve_exact(grow);
        }
        let (in_before, out_before) = (decoder.total_in(), decoder.total_out());
        let rest = input.get(total(in_before)..).unwrap_or_default();
        let status = decoder
            .decompress_vec(rest, &mut out, FlushDecompress::None)
            .map_err(|error| corrupt(&error))?;
        if out.len() > limit {
            return Err(InflateError::OutputLimit);
        }
        match status {
            Status::StreamEnd => break,
            Status::Ok | Status::BufError => {
                let stalled = decoder.total_in() == in_before && decoder.total_out() == out_before;
                if stalled && out.len() < out.capacity() {
                    return Err(InflateError::Truncated);
                }
            }
        }
    }
    Ok((out, total(decoder.total_in())))
}

/// What was found after the deflate data of a zlib stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Trailer {
    /// The Adler-32 is present and correct.
    Verified,
    /// The stream ends right after the final deflate block, with no Adler-32.
    Missing,
    /// The Adler-32 is present and wrong, while the deflate stream ended cleanly and produced exactly the expected
    /// size.
    Mismatch {
        /// The checksum the stream states.
        stored: u32,
        /// The checksum of the output.
        computed: u32,
    },
    /// The Adler-32 is correct and `bytes` more bytes follow that belong to no part of the stream.
    Extra {
        /// How many.
        bytes: usize,
    },
}

/// Decompresses a zlib stream and verifies its Adler-32 trailer. With `expected_len` the output must have exactly
/// that length, and it is also the limit of the output.
///
/// A stream with extra bytes after its checksum is accepted (see [`Trailer::Extra`]); one with no checksum or a
/// wrong one is an error here, and is reported by [`zlib_decompress_ex`] instead.
///
/// # Errors
/// As [`zlib_decompress_ex`], and [`InflateError::Truncated`] for a missing trailer and
/// [`InflateError::ChecksumMismatch`] for a wrong one.
pub fn zlib_decompress(input: &[u8], expected_len: Option<usize>) -> Result<Vec<u8>, InflateError> {
    match zlib_decompress_ex(input, expected_len)? {
        (out, Trailer::Verified | Trailer::Extra { .. }) => Ok(out),
        (_, Trailer::Missing) => Err(InflateError::Truncated),
        (_, Trailer::Mismatch { stored, computed }) => Err(InflateError::ChecksumMismatch {
            expected: stored,
            actual: computed,
        }),
    }
}

/// Like [`zlib_decompress`], but trailer problems come back in the [`Trailer`] instead of failing: an absent
/// Adler-32 ([`Trailer::Missing`]), or a wrong one ([`Trailer::Mismatch`]) when the deflate stream is complete. A
/// wrong checksum is tolerated only when `expected_len` is given and the output has exactly that length, so that a
/// damaged stream is very unlikely to pass unnoticed. A partial trailer and a wrong size are errors.
///
/// Without `expected_len` the output is limited to [`MAX_UNSIZED_OUTPUT`].
///
/// # Errors
/// [`InflateError::Truncated`], [`InflateError::BadZlibHeader`], [`InflateError::PresetDictionary`],
/// [`InflateError::Corrupt`], [`InflateError::SizeMismatch`] and [`InflateError::OutputLimit`]; and
/// [`InflateError::ChecksumMismatch`] for a wrong checksum with no `expected_len`.
pub fn zlib_decompress_ex(
    input: &[u8],
    expected_len: Option<usize>,
) -> Result<(Vec<u8>, Trailer), InflateError> {
    let [cmf, flg, body @ ..] = input else {
        return Err(InflateError::Truncated);
    };
    if body.is_empty() {
        return Err(InflateError::Truncated);
    }
    check_zlib_header([*cmf, *flg])?;
    let limit = expected_len.unwrap_or(MAX_UNSIZED_OUTPUT);
    let hint = expected_len.unwrap_or_else(|| input.len().saturating_mul(4));
    let (out, used) = inflate_raw(body, hint, limit)?;
    if let Some(expected) = expected_len
        && expected != out.len()
    {
        return Err(InflateError::SizeMismatch {
            expected,
            actual: out.len(),
        });
    }
    let Some(trailer) = body.get(used..) else {
        return Err(InflateError::Truncated);
    };
    if trailer.is_empty() {
        return Ok((out, Trailer::Missing));
    }
    let Some(stored) = trailer.first_chunk::<4>() else {
        return Err(InflateError::Truncated);
    };
    let stored = u32::from_be_bytes(*stored);
    let computed = adler32(&out);
    if stored != computed {
        if expected_len.is_some() {
            return Ok((out, Trailer::Mismatch { stored, computed }));
        }
        return Err(InflateError::ChecksumMismatch {
            expected: stored,
            actual: computed,
        });
    }
    match trailer.len() - 4 {
        0 => Ok((out, Trailer::Verified)),
        bytes => Ok((out, Trailer::Extra { bytes })),
    }
}

pub(crate) fn check_zlib_header([cmf, flg]: [u8; 2]) -> Result<(), InflateError> {
    if cmf & 0x0F != 8 || (cmf >> 4) > 7 || !u16::from_be_bytes([cmf, flg]).is_multiple_of(31) {
        return Err(InflateError::BadZlibHeader);
    }
    if flg & 0x20 != 0 {
        return Err(InflateError::PresetDictionary);
    }
    Ok(())
}
