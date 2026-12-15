// Ported-From: loot-rs/loot-rs
// SPDX-License-Identifier: MIT
//
// Copied from `tools/fnvorder/src/plugin.rs` in JorisJonkers-dev/NV-Linux-Modding
// (fnvorder, licensed MIT OR Apache-2.0; the MIT option is taken here), written from the
// public plugin file-format description with no LOOT code. Copyright (c) the fnvorder authors.
// This file stays a separate module under the MIT terms (see NOTICE.md); the rest of this
// crate is GPL-3.0-only. Do not edit it here without noting the change in NOTICE.md.
//
//! Bytes of a minimal plugin (header record only) for tests: not a general plugin writer. The tests of the header
//! reader, of the record reader and of the tools that read plugins (`loot-api`) use them.

/// Build the bytes of a minimal plugin (header record only). Used by the unit and
/// integration tests; not a general plugin writer.
///
/// # Panics
/// Panics if the content does not fit the 16-bit subrecord sizes (tests only).
#[must_use]
pub fn synthetic_plugin(flags: u32, masters: &[&str], description: Option<&str>) -> Vec<u8> {
    synthetic_plugin_bytes(flags, masters, description.map(str::as_bytes))
}

/// [`synthetic_plugin`] with the description given as the bytes to store (for example Windows-1252).
///
/// # Panics
/// If a field is longer than a subrecord can hold (tests only).
#[must_use]
pub fn synthetic_plugin_bytes(flags: u32, masters: &[&str], description: Option<&[u8]>) -> Vec<u8> {
    synthetic_plugin_version(flags, masters, description, 1.34)
}

/// [`synthetic_plugin_bytes`] with a chosen header version (`HEDR`), for the check against the game's minimum.
///
/// # Panics
/// If a field is longer than a subrecord can hold (tests only).
#[must_use]
pub fn synthetic_plugin_version(
    flags: u32,
    masters: &[&str],
    description: Option<&[u8]>,
    version: f32,
) -> Vec<u8> {
    fn subrecord(out: &mut Vec<u8>, kind: [u8; 4], payload: &[u8]) {
        out.extend_from_slice(&kind);
        let length = u16::try_from(payload.len()).expect("test subrecord fits in u16");
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(payload);
    }
    let mut data = Vec::new();
    let mut hedr = Vec::new();
    hedr.extend_from_slice(&version.to_le_bytes());
    hedr.extend_from_slice(&0u32.to_le_bytes());
    hedr.extend_from_slice(&0x800u32.to_le_bytes());
    subrecord(&mut data, *b"HEDR", &hedr);
    subrecord(&mut data, *b"CNAM", b"tester\0");
    if let Some(text) = description {
        let mut payload = text.to_vec();
        payload.push(0);
        subrecord(&mut data, *b"SNAM", &payload);
    }
    for master in masters {
        let mut payload = master.as_bytes().to_vec();
        payload.push(0);
        subrecord(&mut data, *b"MAST", &payload);
        subrecord(&mut data, *b"DATA", &0u64.to_le_bytes());
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"TES4");
    let size = u32::try_from(data.len()).expect("test header fits in u32");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&15u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&data);
    out
}
