// Ported-From: nvforever/nvforever-inflate
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! zlib (RFC 1950) decoding with trailer diagnostics, a reader of the first bytes of a stream, and an encoder that
//! stores without compressing. The streams in the game's plugins, archives and saves are zlib streams.
//!
//! The deflate body is inflated by `flate2` with the `zlib-rs` backend, because it refuses a back-reference that
//! reaches before the start of the output. The header and the Adler-32 trailer are read here: data in the wild has
//! streams whose trailer is missing or wrong, and a reader has to say so instead of refusing the stream (see
//! [`Trailer`]).
//!
//! Every input is untrusted. The output of a stream is limited by the size the caller declares, or by
//! [`MAX_UNSIZED_OUTPUT`], and a declared size reserves no memory beyond what the input could plausibly give.
//! No input makes a function here panic. The facts about the stream layout are in `specs/inflate/zlib-streams.md`.
//!
//! Ported from `NVForever` (GPL-3.0-or-later) with a ledger entry, `ports/ledger/nvforever/nvforever-inflate.toml`; the
//! errors are this repository's own enum, and the checksum is computed here instead of by a dependency.

#![forbid(unsafe_code)]

mod adler;
mod error;
mod prefix;
mod store;
mod stream;

pub use adler::adler32;
pub use error::InflateError;
pub use prefix::zlib_prefix;
pub use store::zlib_store;
pub use stream::{MAX_UNSIZED_OUTPUT, Trailer, inflate_raw, zlib_decompress, zlib_decompress_ex};

#[cfg(test)]
mod tests;
