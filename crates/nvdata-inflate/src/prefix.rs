// Ported-From: nvforever/nvforever-inflate
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).
//
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-inflate/src/lib.rs: zlib_prefix

//! Reading only the first bytes of a zlib stream from a reader.

use std::io::{self, BufReader, Read};

use flate2::{Decompress, FlushDecompress, Status};

use crate::error::InflateError;
use crate::stream::{check_zlib_header, corrupt};

/// The size of the reads from the underlying reader.
const CHUNK: usize = 4096;

/// Fills `out` with the first decoded bytes of the zlib stream in `reader`.
///
/// Input is read in chunks of up to 4 KiB, so the reader can advance past the bytes the prefix needs, into the
/// trailer included. The rest of the stream and its checksum are not verified. An empty `out` leaves the reader
/// untouched.
///
/// # Errors
/// [`InflateError::Truncated`] when the stream ends before `out` is full, [`InflateError::SizeMismatch`] when the
/// stream is complete and shorter than `out`, [`InflateError::BadZlibHeader`], [`InflateError::PresetDictionary`],
/// [`InflateError::Corrupt`], and [`InflateError::Io`] for a reader that fails.
pub fn zlib_prefix(reader: &mut impl Read, out: &mut [u8]) -> Result<(), InflateError> {
    if out.is_empty() {
        return Ok(());
    }
    let mut reader = BufReader::with_capacity(CHUNK, reader);
    let mut read = |buffer: &mut [u8]| {
        reader
            .read_exact(buffer)
            .map_err(|error| match error.kind() {
                io::ErrorKind::UnexpectedEof => InflateError::Truncated,
                kind => InflateError::Io(kind),
            })
    };
    let mut header = [0; 2];
    read(&mut header)?;
    check_zlib_header(header)?;

    let mut decoder = Decompress::new(false);
    let mut byte = [0];
    let mut pending = false;
    loop {
        let (before_in, before_out) = (decoder.total_in(), decoder.total_out());
        let produced = usize::try_from(before_out).unwrap_or(usize::MAX);
        let input = if pending { &byte[..] } else { &[] };
        let room = out.get_mut(produced..).unwrap_or_default();
        let status = decoder
            .decompress(input, room, FlushDecompress::None)
            .map_err(|error| corrupt(&error))?;
        let produced = usize::try_from(decoder.total_out()).unwrap_or(usize::MAX);
        if produced == out.len() {
            return Ok(());
        }
        if status == Status::StreamEnd {
            return Err(InflateError::SizeMismatch {
                expected: out.len(),
                actual: produced,
            });
        }
        if decoder.total_in() != before_in {
            pending = false;
        } else if decoder.total_out() == before_out {
            if pending {
                return Err(InflateError::Truncated);
            }
            // Drain pending output before giving the decoder another buffered byte.
            read(&mut byte)?;
            pending = true;
        }
    }
}
