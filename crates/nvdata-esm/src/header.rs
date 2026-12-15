// Ported-From: loot-rs/loot-rs
// SPDX-License-Identifier: MIT
//
// Copied from `tools/fnvorder/src/plugin.rs` in JorisJonkers-dev/NV-Linux-Modding
// (fnvorder, licensed MIT OR Apache-2.0; the MIT option is taken here), written from the
// public plugin file-format description with no LOOT code. Copyright (c) the fnvorder authors.
// This file stays a separate module under the MIT terms (see NOTICE.md); the rest of this
// crate is GPL-3.0-only. Do not edit it here without noting the change in NOTICE.md.
//
//! The walk of the `TES4` header record at the start of a Fallout 3 / New Vegas plugin: [`parse`] over bytes held
//! in memory, [`read_header_from`] over a reader that is read only as far as the header goes.
//!
//! Layout (little endian), written from the public file-format description and checked
//! only against synthetic files built in the tests:
//!
//! ```text
//! record header, 24 bytes: "TES4", data size u32, flags u32, form id u32,
//!                          version-control u32, form version u16, unknown u16
//! then subrecords inside the data size: type[4], size u16, payload
//!   HEDR 12 bytes  float version, u32 record count, u32 next object id
//!   CNAM zstring   author        SNAM zstring description
//!   MAST zstring   one per master, each followed by a DATA u64 (ignored)
//! ```
//!
//! A `XXXX` subrecord carries the real size (u32) of the subrecord that follows it; it is
//! handled so an oversized description cannot derail the master list.

use std::io::{self, Read};

use crate::{HeaderError, PluginHeader};

/// Bytes in a record header of this game generation.
pub const RECORD_HEADER_SIZE: usize = 24;

/// Header data larger than this is refused instead of read (real headers are a few KiB).
pub const MAX_HEADER_DATA: usize = 4 * 1024 * 1024;

/// Record flag: the plugin is a master (ESM).
pub const FLAG_ESM: u32 = 0x1;
/// Record flag: localized strings (Skyrim and later; not used by New Vegas).
pub const FLAG_LOCALIZED: u32 = 0x80;
/// Record flag: light master (ESL). New Vegas has no light plugins; it is read for completeness.
pub const FLAG_ESL: u32 = 0x200;

/// What the walk does with the two structural faults a header can have. Each caller of the reader keeps the answer
/// it had before the readers were merged by naming it here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    /// A header with no usable `HEDR` field (none, or one shorter than eight bytes) is an error
    /// ([`HeaderError::MissingHeaderField`]). When false it is read with no version and no record count.
    pub require_hedr: bool,
    /// A subrecord that runs past the header data, or bytes after the last whole subrecord that are too few for
    /// another, make the header an error ([`HeaderError::Truncated`]). When false the walk ends there and keeps
    /// what it has read.
    pub refuse_cut_field: bool,
}

impl Rules {
    /// Both faults are errors: what [`crate::read_header`] does, and what the `esplugin` crate did.
    pub const STRICT: Self = Self {
        require_hedr: true,
        refuse_cut_field: true,
    };
    /// Neither fault is an error: what the load-order sorter (`loot-api`) reads.
    pub const TOLERANT: Self = Self {
        require_hedr: false,
        refuse_cut_field: false,
    };
    /// The header may lack `HEDR`, but a cut subrecord is an error: what `lodwright-api` reads, as `esplugin` did.
    pub const LODWRIGHT: Self = Self {
        require_hedr: false,
        refuse_cut_field: true,
    };
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let bytes = data.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes(bytes.try_into().ok()?))
}

/// The bytes of a zero-terminated string: up to the first zero, or all of them when there is none.
fn until_zero(payload: &[u8]) -> &[u8] {
    let end = payload
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(payload.len());
    &payload[..end]
}

/// The characters of Windows-1252 bytes 0x80 to 0x9F; the five bytes it leaves undefined stay the C1 control of
/// the same number, as the WHATWG encoding (which `esplugin` uses through `encoding_rs`) decodes them.
const WINDOWS_1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

/// Decode Windows-1252 bytes as `esplugin` decodes plugin strings: bytes below 0x80 and from 0xA0 on are the code
/// point of the same number, 0x80 to 0x9F are [`WINDOWS_1252_HIGH`]. Every byte is a character, whether or not the
/// bytes also read as UTF-8 (which is why `nvdata_text::decode`, which tries UTF-8 first, is not used for names).
pub(crate) fn windows_1252(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&byte| match byte {
            0x80..=0x9F => WINDOWS_1252_HIGH[usize::from(byte - 0x80)],
            _ => char::from(byte),
        })
        .collect()
}

/// Number of header-data bytes announced by the first 24 bytes of a plugin.
///
/// # Errors
/// [`HeaderError::NotAPlugin`] when the bytes are fewer than a record header, or are not a `TES4` record header,
/// [`HeaderError::Truncated`] when the size is more than [`MAX_HEADER_DATA`] or fewer than 24 bytes start with
/// `TES4`.
pub fn header_data_size(record_header: &[u8]) -> Result<usize, HeaderError> {
    let Some(header) = record_header.get(..RECORD_HEADER_SIZE) else {
        return Err(if record_header.starts_with(b"TES4") {
            HeaderError::Truncated
        } else {
            HeaderError::NotAPlugin
        });
    };
    if &header[..4] != b"TES4" {
        return Err(HeaderError::NotAPlugin);
    }
    let size = u32_at(header, 4).ok_or(HeaderError::Truncated)?;
    let size = usize::try_from(size).map_err(|_| HeaderError::Truncated)?;
    if size > MAX_HEADER_DATA {
        return Err(HeaderError::Truncated);
    }
    Ok(size)
}

/// Parse the header from the start of a plugin file's bytes.
///
/// # Errors
/// [`HeaderError`] when the bytes do not start with a complete `TES4` record, and as `rules` say.
pub fn parse(bytes: &[u8], rules: Rules) -> Result<PluginHeader, HeaderError> {
    let size = header_data_size(bytes)?;
    let data = bytes
        .get(RECORD_HEADER_SIZE..RECORD_HEADER_SIZE + size)
        .ok_or(HeaderError::Truncated)?;
    let mut header = PluginHeader {
        flags: u32_at(bytes, 8).ok_or(HeaderError::Truncated)?,
        form_version: u16_at(bytes, 20).ok_or(HeaderError::Truncated)?,
        version: None,
        record_count: None,
        author: None,
        description: None,
        masters: Vec::new(),
    };
    let cut = |rules: Rules| {
        if rules.refuse_cut_field {
            Err(HeaderError::Truncated)
        } else {
            Ok(())
        }
    };

    let mut at = 0usize;
    let mut pending_size: Option<usize> = None;
    while at < data.len() {
        let (Some(kind), Some(declared)) = (data.get(at..at + 4), u16_at(data, at + 4)) else {
            cut(rules)?;
            break;
        };
        let length = pending_size.take().unwrap_or_else(|| usize::from(declared));
        let start = at + 6;
        let Some(payload) = start
            .checked_add(length)
            .and_then(|end| data.get(start..end))
        else {
            cut(rules)?;
            break;
        };
        match kind {
            b"XXXX" => {
                pending_size = u32_at(payload, 0).and_then(|value| usize::try_from(value).ok());
            }
            b"HEDR" => {
                if rules.require_hedr && payload.len() < 8 {
                    return Err(HeaderError::MissingHeaderField);
                }
                header.version = u32_at(payload, 0).map(f32::from_bits);
                header.record_count = u32_at(payload, 4);
            }
            b"CNAM" => header.author = Some(until_zero(payload).to_vec()),
            b"SNAM" => header.description = Some(until_zero(payload).to_vec()),
            b"MAST" => header.masters.push(until_zero(payload).to_vec()),
            _ => {}
        }
        at = start + length;
    }
    if rules.require_hedr && header.record_count.is_none() {
        return Err(HeaderError::MissingHeaderField);
    }
    Ok(header)
}

fn fill<R: Read>(file: &mut R, buffer: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        let read = file.read(&mut buffer[filled..])?;
        if read == 0 {
            break;
        }
        filled += read;
    }
    Ok(filled)
}

/// Read and parse the header of a plugin from `reader`, which holds `length` bytes, reading only as many bytes as
/// needed.
///
/// # Errors
/// Returns an I/O error for a reader that fails; malformed headers become [`io::ErrorKind::InvalidData`] wrapping a
/// [`HeaderError`].
pub fn read_header_from<R: Read>(
    mut reader: R,
    length: u64,
    rules: Rules,
) -> io::Result<PluginHeader> {
    let invalid = |error: HeaderError| io::Error::new(io::ErrorKind::InvalidData, error);
    let mut buffer = vec![0u8; RECORD_HEADER_SIZE];
    let filled = fill(&mut reader, &mut buffer)?;
    buffer.truncate(filled);
    let size = header_data_size(&buffer).map_err(invalid)?;
    // The size comes from the file itself: check it against the real length before allocating by it.
    if u64::try_from(RECORD_HEADER_SIZE + size).map_or(true, |needed| needed > length) {
        return Err(invalid(HeaderError::Truncated));
    }
    buffer.resize(RECORD_HEADER_SIZE + size, 0);
    let filled = fill(&mut reader, &mut buffer[RECORD_HEADER_SIZE..])?;
    if filled < size {
        return Err(invalid(HeaderError::Truncated));
    }
    parse(&buffer, rules).map_err(invalid)
}

#[cfg(test)]
#[path = "header_tests.rs"]
mod tests;
