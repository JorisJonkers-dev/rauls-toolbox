// SPDX-License-Identifier: GPL-3.0-only

//! Decoding the text files of the game and of mod tools: UTF-8 when valid, else Windows-1252.
#![forbid(unsafe_code)]

mod text;

pub use text::{decode, decode_windows_1252, decode_windows_1252_z, encode_windows_1252, lines};
