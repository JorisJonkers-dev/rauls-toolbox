// Ported-From: nvforever/nvforever-inflate
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).
//
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-inflate/src/lib.rs: zlib_store

//! A minimal encoder that stores data without compressing it.

use crate::adler::adler32;

/// The most bytes one stored deflate block holds.
const BLOCK: usize = 65_535;

/// Encodes `data` as a zlib stream of stored (uncompressed) deflate blocks.
///
/// Every inflater accepts the result. It exists so that a changed compressed record can be written back; data that
/// did not change is written from its original compressed bytes, to stay byte for byte as it was.
#[must_use]
pub fn zlib_store(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + data.len() / BLOCK * 5 + 11);
    // 0x7801: a valid header (the pair is a multiple of 31) with the fastest-level hint.
    out.extend_from_slice(&[0x78, 0x01]);
    if data.is_empty() {
        out.extend_from_slice(&[1, 0, 0, 0xFF, 0xFF]);
    } else {
        let mut chunks = data.chunks(BLOCK).peekable();
        while let Some(chunk) = chunks.next() {
            out.push(u8::from(chunks.peek().is_none()));
            // A chunk is at most 65 535 bytes, so its length fits the 16 bits of the block header.
            let length = u16::try_from(chunk.len()).unwrap_or(u16::MAX);
            out.extend_from_slice(&length.to_le_bytes());
            out.extend_from_slice(&(!length).to_le_bytes());
            out.extend_from_slice(chunk);
        }
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}
