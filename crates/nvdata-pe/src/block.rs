// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! The strict read of the version resource of a PE image: the raw `VS_VERSIONINFO` block, validated.
//!
//! [`inspect`](crate::inspect) is lenient: a broken version resource adds a line to `PeReport::issues` and the rest
//! of the report stays valid. A caller that hands the block on to another parser needs the opposite: every size
//! checked against fixed limits and against the file, and any image that does not pass refused. That is this read
//! (`loot-api` hands the block it returns to `loot-condition-interpreter`, whose own PE reader trusts the file: it
//! sizes buffers from `u32` fields, adds 32-bit offsets unchecked, and loops forever on a string whose length field
//! is 0). The resource walk and the address mapping are the ones `inspect` uses; the header checks and the
//! validation of the block are stricter, and a refusal carries the reason as a sentence.
//!
//! Which string a caller wants out of the block is [`product_version_string`]; `PeReport::product_version_string`
//! holds the same value, read leniently.

use crate::source::ReadAt;
use crate::{
    BROKEN_RESOURCE_DIRECTORY, MAX_DATA_DIRECTORIES, MAX_RESOURCE_DIRECTORY, MAX_SECTIONS,
    MAX_VERSION_BLOCK, Section, find_version_entry, locate, u16_at, u32_at,
};
use std::cell::RefCell;
use std::fmt;

/// Why the version resource of an image is refused: a sentence with no path in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionBlockError(pub &'static str);

impl fmt::Display for VersionBlockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for VersionBlockError {}

/// What the headers say about where the resource directory is.
struct Located {
    sections: usize,
    optional_end: u64,
    dir_va: u32,
    dir_size: u32,
}

/// The headers up to the resource data directory, checked against the limits: `Ok(None)` when the image declares
/// no resource directory.
fn resource_directory<R: ReadAt>(source: &mut R) -> Result<Option<Located>, VersionBlockError> {
    let short = || VersionBlockError("truncated PE header");
    let not_pe = VersionBlockError("not a PE image");
    let head = source.read_at(0, 0x40).ok_or_else(short)?;
    if &head[..2] != b"MZ" {
        return Err(not_pe);
    }
    let pe = u64::from(u32_at(&head, 0x3C).ok_or_else(short)?);
    let coff = source.read_at(pe, 24).ok_or_else(short)?;
    if &coff[..4] != b"PE\0\0" {
        return Err(not_pe);
    }
    let sections = usize::from(u16_at(&coff, 6).ok_or_else(short)?);
    let optional_size = u64::from(u16_at(&coff, 20).ok_or_else(short)?);
    if sections > usize::from(MAX_SECTIONS) {
        return Err(VersionBlockError("too many sections"));
    }
    let optional = pe + 24;
    let magic = u16_at(&source.read_at(optional, 2).ok_or_else(short)?, 0).ok_or_else(short)?;
    let (count_at, dirs_at) = match magic {
        0x10B => (92, 96),
        0x20B => (108, 112),
        _ => return Err(VersionBlockError("unknown optional header magic")),
    };
    if optional_size < count_at + 4 {
        return Err(VersionBlockError("optional header is too small"));
    }
    let count = u32_at(
        &source.read_at(optional + count_at, 4).ok_or_else(short)?,
        0,
    )
    .ok_or_else(short)?;
    if count > MAX_DATA_DIRECTORIES {
        return Err(VersionBlockError("too many data directories"));
    }
    if count < 3 {
        return Ok(None);
    }
    if optional_size < dirs_at + 24 {
        return Err(VersionBlockError(
            "optional header is too small for its data directories",
        ));
    }
    let dir = source
        .read_at(optional + dirs_at + 16, 8)
        .ok_or_else(short)?;
    let (dir_va, dir_size) = (
        u32_at(&dir, 0).ok_or_else(short)?,
        u32_at(&dir, 4).ok_or_else(short)?,
    );
    if dir_size == 0 {
        return Ok(None);
    }
    if dir_size > MAX_RESOURCE_DIRECTORY {
        return Err(VersionBlockError(
            "resource directory is larger than the limit",
        ));
    }
    Ok(Some(Located {
        sections,
        optional_end: optional + optional_size,
        dir_va,
        dir_size,
    }))
}
/// The validated version block of the PE image behind `source`: `Ok(None)` when the image has no resource
/// directory or no version resource.
///
/// # Errors
/// [`VersionBlockError`] when the file is not a PE image or any size in it is out of bounds, or the block is not
/// well formed (see [`validate_block`]).
pub fn version_block<R: ReadAt>(source: &mut R) -> Result<Option<Vec<u8>>, VersionBlockError> {
    let short = || VersionBlockError("truncated PE header");
    let length = source.len();
    let Some(found) = resource_directory(source)? else {
        return Ok(None);
    };
    let (dir_va, dir_size, sections) = (found.dir_va, found.dir_size, found.sections);
    let table = source
        .read_at(found.optional_end, 40 * sections)
        .ok_or_else(short)?;
    let mut mapped: Vec<Section> = Vec::with_capacity(sections);
    for entry in table.as_chunks::<40>().0 {
        let field = |at| u32_at(entry, at).ok_or_else(short);
        let (virtual_size, va, raw_size, raw_at) = (field(8)?, field(12)?, field(16)?, field(20)?);
        // Here a section that declares no virtual size holds nothing; `inspect` reads its raw size instead.
        mapped.push(Section {
            virtual_address: va,
            size: raw_size.min(virtual_size),
            raw_offset: raw_at,
        });
    }
    let map = |rva, size| locate(&mapped, rva, size, length).map_err(VersionBlockError);
    let Some(base) = map(dir_va, dir_size)? else {
        return Ok(None);
    };
    let source = RefCell::new(source);
    let mut read = |at: u64, len: usize| {
        source
            .borrow_mut()
            .read_at(base + at, len)
            .ok_or(BROKEN_RESOURCE_DIRECTORY)
    };
    let Some((rva, size)) = find_version_entry(&mut read, dir_size).map_err(VersionBlockError)?
    else {
        return Ok(None);
    };
    if size > MAX_VERSION_BLOCK {
        return Err(VersionBlockError(
            "version resource is larger than a version block can be",
        ));
    }
    let Some(at) = map(rva, size)? else {
        return Err(VersionBlockError(
            "version resource is outside every section",
        ));
    };
    let block = source
        .borrow_mut()
        .read_at(at, size as usize)
        .ok_or_else(short)?;
    validate_block(&block).map_err(VersionBlockError)?;
    Ok(Some(block))
}

fn utf16_key(block: &[u8], at: usize, key: &str) -> bool {
    let wide: Vec<u8> = key
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    block.get(at..at + wide.len()) == Some(wide.as_slice())
}

fn aligned(length: usize) -> usize {
    length + (4 - length % 4) % 4
}

/// Check the outer structure of a `VS_VERSIONINFO` block the way the interpreter will read it: `wLength` is the
/// block, the key is `VS_VERSION_INFO`, the value is absent or a `VS_FIXEDFILEINFO` with its signature.
fn validate_block(block: &[u8]) -> Result<(), &'static str> {
    if block.len() < 40 {
        return Err("version block is too short");
    }
    if usize::from(u16_at(block, 0).unwrap_or(0)) != block.len() {
        return Err("version block length does not match its resource");
    }
    if !utf16_key(block, 6, "VS_VERSION_INFO") {
        return Err("version block has the wrong key");
    }
    match usize::from(u16_at(block, 2).unwrap_or(1)) {
        0 => Ok(()),
        52 if block.len() >= 92 && u32_at(block, 40) == Some(0xFEEF_04BD) => Ok(()),
        _ => Err("version block has no valid fixed file info"),
    }
}

/// The `ProductVersion` string of a version block: the one in the first string table of the first `StringFileInfo`,
/// as text up to its first zero. Every length is checked against its parent and must be at least its own header, so
/// each step moves forward and stays inside; this is the walk the interpreter makes to the same string, where it
/// stops. When the first table has none, the interpreter's walk is not safe to follow, so it is not asked and the
/// answer is `None`.
///
/// # Errors
/// A sentence when a length is too small or runs past its parent.
pub fn product_version_string(block: &[u8]) -> Result<Option<String>, &'static str> {
    const MALFORMED: &str = "malformed version block";
    let mut at = 40 + usize::from(u16_at(block, 2).ok_or(MALFORMED)?);
    while at + 6 <= block.len() {
        let length = usize::from(u16_at(block, at).ok_or(MALFORMED)?);
        if length < 6 || at + length > block.len() {
            return Err(MALFORMED);
        }
        if utf16_key(block, at + 6, "StringFileInfo") {
            let end = at + length;
            let table = at + 36;
            if table == end {
                at += aligned(length);
                continue;
            }
            let table_length = usize::from(u16_at(block, table).ok_or(MALFORMED)?);
            if table_length < 24 || table + table_length > end {
                return Err(MALFORMED);
            }
            let end = table + table_length;
            let mut string = table + 24;
            while string + 6 <= end {
                let string_length = usize::from(u16_at(block, string).ok_or(MALFORMED)?);
                if string_length < 6 || string + string_length > end {
                    return Err(MALFORMED);
                }
                if utf16_key(block, string + 6, "ProductVersion") {
                    let value = 2 * usize::from(u16_at(block, string + 2).ok_or(MALFORMED)?);
                    if string + 36 + value > end {
                        return Err(MALFORMED);
                    }
                    let units: Vec<u16> = block[string + 36..string + 36 + value]
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|pair| u16::from_le_bytes(*pair))
                        .collect();
                    // The value is a string that ends at its first zero. Some images count its length in bytes, so
                    // the value then reaches into what stands behind the string.
                    let end = units.iter().position(|&unit| unit == 0);
                    let text = &units[..end.unwrap_or(units.len())];
                    return Ok(Some(String::from_utf16_lossy(text)));
                }
                string += aligned(string_length);
            }
            return Ok(None);
        }
        at += aligned(length);
    }
    Ok(None)
}
