// SPDX-License-Identifier: GPL-3.0-only
//! The counting of the observation tests (`game_data_observed_*.rs`), on bytes and nothing else: no root and no
//! environment. It is its own module so that the unit tests on synthetic bytes (`observed_counting_synthetic.rs`) run
//! the same code the lane runs on the player's files.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::io::{Read, Seek};

pub fn le16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

pub fn le32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// Add one to the count of `key`.
pub fn bump(map: &mut BTreeMap<String, u64>, key: impl Into<String>) {
    *map.entry(key.into()).or_insert(0) += 1;
}

pub fn le64(bytes: &[u8], at: usize) -> u64 {
    let mut raw = [0_u8; 8];
    raw.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(raw)
}

/// The header of an archive, as the page lays it out.
pub struct Header {
    pub version: u32,
    pub folders_at: u32,
    pub flags: u32,
    pub folders: u32,
    pub files: u32,
    pub folder_names_len: u32,
    pub file_names_len: u32,
    pub file_flags: u16,
    pub padding: u16,
}

pub struct FolderRecord {
    pub hash: u64,
    pub count: u32,
    pub offset: u32,
}

pub struct FileRecord {
    pub hash: u64,
    pub size_field: u32,
    pub offset: u32,
}

pub struct Folder {
    pub name: String,
    pub records: Vec<FileRecord>,
    /// Whether the block of this folder starts where its record says (offset minus the file name length).
    pub block_where_record_says: bool,
}

/// The directory of an archive read by counting.
pub struct Directory {
    pub header: Header,
    pub length: u64,
    pub folder_records: Vec<FolderRecord>,
    pub folders: Vec<Folder>,
    pub names: Vec<String>,
    /// The folder name lengths (length byte values) added up.
    pub folder_name_bytes: u64,
    pub names_block_ends_where_data_starts: bool,
    pub first_data: Option<u64>,
    pub names_end: u64,
    pub names_block_ends_with_zero: bool,
    /// Zero bytes in the file name block that belong to no name.
    pub padding_zero_bytes: u64,
}

pub fn read_exact<R: Read>(file: &mut R, len: usize) -> Option<Vec<u8>> {
    let mut buffer = vec![0_u8; len];
    file.read_exact(&mut buffer).ok()?;
    Some(buffer)
}

pub fn read_directory<R: Read + Seek>(file: &mut R, length: u64) -> Option<Directory> {
    if length < 36 {
        return None;
    }
    let raw = read_exact(file, 36)?;
    if &raw[0..4] != b"BSA\0" {
        return None;
    }
    let header = Header {
        version: le32(&raw, 4),
        folders_at: le32(&raw, 8),
        flags: le32(&raw, 12),
        folders: le32(&raw, 16),
        files: le32(&raw, 20),
        folder_names_len: le32(&raw, 24),
        file_names_len: le32(&raw, 28),
        file_flags: u16::from_le_bytes([raw[32], raw[33]]),
        padding: u16::from_le_bytes([raw[34], raw[35]]),
    };
    let folders_len = u64::from(header.folders) * 16;
    if 36 + folders_len > length || u64::from(header.files) * 16 > length {
        return None;
    }
    let records_raw = read_exact(file, usize::try_from(folders_len).ok()?)?;
    let folder_records: Vec<FolderRecord> = (0..header.folders as usize)
        .map(|i| FolderRecord {
            hash: le64(&records_raw, i * 16),
            count: le32(&records_raw, i * 16 + 8),
            offset: le32(&records_raw, i * 16 + 12),
        })
        .collect();
    let mut position = 36 + folders_len;
    let mut folders = Vec::new();
    let mut folder_name_bytes = 0_u64;
    for record in &folder_records {
        let where_it_says = u64::from(record.offset).checked_sub(u64::from(header.file_names_len));
        let name_len = read_exact(file, 1)?[0];
        let name = read_exact(file, usize::from(name_len))?;
        let blocks_len = u64::from(record.count) * 16;
        if position + 1 + u64::from(name_len) + blocks_len > length {
            return None;
        }
        let block = read_exact(file, usize::try_from(blocks_len).ok()?)?;
        folder_name_bytes += u64::from(name_len);
        let end = name.iter().position(|b| *b == 0).unwrap_or(name.len());
        let text = String::from_utf8_lossy(&name[..end])
            .to_lowercase()
            .replace('/', "\\");
        folders.push(Folder {
            name: text,
            records: (0..record.count as usize)
                .map(|i| FileRecord {
                    hash: le64(&block, i * 16),
                    size_field: le32(&block, i * 16 + 8),
                    offset: le32(&block, i * 16 + 12),
                })
                .collect(),
            block_where_record_says: where_it_says == Some(position),
        });
        position += 1 + u64::from(name_len) + blocks_len;
    }
    let names_raw = read_exact(file, header.file_names_len as usize)?;
    let names_end = position + u64::from(header.file_names_len);
    let mut names: Vec<String> = names_raw
        .split(|b| *b == 0)
        .map(|n| String::from_utf8_lossy(n).to_lowercase().replace('/', "\\"))
        .collect();
    // The last piece after the final zero is empty; empty pieces before it are zero bytes of padding.
    if names.last().is_some_and(String::is_empty) {
        names.pop();
    }
    let padding_zero_bytes = names.iter().filter(|n| n.is_empty()).count() as u64;
    names.retain(|n| !n.is_empty());
    let first_data = folders
        .iter()
        .flat_map(|f| f.records.iter().map(|r| u64::from(r.offset)))
        .min();
    Some(Directory {
        names_block_ends_where_data_starts: first_data == Some(names_end),
        first_data,
        names_end,
        names_block_ends_with_zero: names_raw.last() == Some(&0),
        padding_zero_bytes,
        header,
        length,
        folder_records,
        folders,
        names,
        folder_name_bytes,
    })
}

/// What walking the file with one candidate pair of header sizes saw.
#[derive(Default)]
pub struct Walk {
    pub records: u64,
    pub groups: u64,
}

/// Walk `bytes[pos..end]` as records and groups with the given header sizes. `true` when every item lands on a
/// plausible signature and the items tile the range exactly.
pub fn raw_walk(
    bytes: &[u8],
    mut pos: usize,
    end: usize,
    record_header: usize,
    group_header: usize,
    depth: usize,
    seen: &mut Walk,
) -> bool {
    if depth > 16 {
        return false;
    }
    while pos < end {
        if pos + 8 > end {
            return false;
        }
        let sig = &bytes[pos..pos + 4];
        if sig == b"GRUP" {
            if pos + group_header > end {
                return false;
            }
            let size = le32(bytes, pos + 4) as usize;
            if size < group_header || pos + size > end {
                return false;
            }
            seen.groups += 1;
            if !raw_walk(
                bytes,
                pos + group_header,
                pos + size,
                record_header,
                group_header,
                depth + 1,
                seen,
            ) {
                return false;
            }
            pos += size;
        } else {
            if !sig
                .iter()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
            {
                return false;
            }
            if pos + record_header > end {
                return false;
            }
            let size = le32(bytes, pos + 4) as usize;
            let next = pos + record_header + size;
            if next > end {
                return false;
            }
            seen.records += 1;
            pos = next;
        }
    }
    pos == end
}

/// Walk a run of subrecords: `(subrecords, extended, marker_ok, tiles)`. A marker is a subrecord of type XXXX with
/// four bytes of data that give the real size of the next subrecord, whose own 16-bit size is 0.
pub fn frame(payload: &[u8]) -> (u64, u64, u64, bool) {
    let (mut pos, mut subs, mut extended, mut marker_ok) = (0_usize, 0_u64, 0_u64, 0_u64);
    while pos + 6 <= payload.len() {
        let sig = &payload[pos..pos + 4];
        let size = usize::from(le16(payload, pos + 4));
        if sig == b"XXXX" && size == 4 && pos + 10 <= payload.len() {
            let real = le32(payload, pos + 6) as usize;
            // The next subrecord has its own header; its size field must be 0.
            if pos + 16 <= payload.len() && le16(payload, pos + 14) == 0 {
                marker_ok += 1;
            }
            extended += 1;
            subs += 1;
            pos += 10 + 6 + real;
            continue;
        }
        subs += 1;
        pos += 6 + size;
    }
    (subs, extended, marker_ok, pos == payload.len())
}

pub fn four_letters(bytes: &[u8]) -> String {
    if bytes.iter().all(u8::is_ascii_graphic) {
        bytes.iter().map(|b| char::from(*b)).collect()
    } else {
        format!("code_{:#010x}", le32(bytes, 0))
    }
}

/// The number of mip levels of a full chain: down to one pixel on the longer side.
pub fn full_chain(width: u32, height: u32) -> u32 {
    32 - width.max(height).max(1).leading_zeros()
}

/// The bytes of one surface of a block-compressed texture of `width` by `height`.
pub fn block_surface(width: u32, height: u32, block_bytes: u64) -> u64 {
    u64::from(width.div_ceil(4).max(1)) * u64::from(height.div_ceil(4).max(1)) * block_bytes
}

/// What the header of one texture shows, counted into `table`.
#[allow(clippy::too_many_lines)] // one flat list of the measurements of one question
pub fn header_facts(data: &[u8], interface: bool, table: &mut BTreeMap<String, u64>) {
    if data.len() < 128 || &data[0..4] != b"DDS " {
        bump(table, "not_a_dds_header");
        return;
    }
    bump(table, "textures");
    bump(table, format!("header_size_field.{}", le32(data, 4)));
    bump(table, format!("pixel_format_size_field.{}", le32(data, 76)));
    let flags = le32(data, 8);
    let (height, width) = (le32(data, 12), le32(data, 16));
    let depth = le32(data, 24);
    let mips = le32(data, 28);
    let pixel_flags = le32(data, 80);
    let caps = le32(data, 108);
    let caps2 = le32(data, 112);
    bump(table, format!("header_flags.{flags:#x}"));
    bump(table, format!("caps_field.{caps:#x}"));
    bump(table, format!("caps2_field.{caps2:#x}"));
    let cube = caps2 & 0x200 != 0;
    let volume = caps2 & 0x20_0000 != 0;
    bump(table, format!("cube_map.{cube}"));
    bump(table, format!("volume.{volume}"));
    if cube {
        bump(
            table,
            format!("cube_map.faces_flagged.{:#x}", caps2 & 0xFC00),
        );
    }
    bump(table, format!("depth_field_is_zero_or_one.{}", depth <= 1));
    // Which pixel format.
    let compressed = pixel_flags & 0x4 != 0;
    let format = if compressed {
        let code = four_letters(&data[84..88]);
        format!("fourcc.{code}")
    } else {
        format!(
            "uncompressed.pixel_flags_{pixel_flags:#x}.bits_{}.masks_a{:#x}_r{:#x}_g{:#x}_b{:#x}",
            le32(data, 88),
            le32(data, 104),
            le32(data, 92),
            le32(data, 96),
            le32(data, 100)
        )
    };
    bump(table, format!("pixel_format.{format}"));
    bump(table, format!("pixel_format_flags_value.{pixel_flags:#x}"));
    // Mip counts against the dimensions.
    let has_count = flags & 0x2_0000 != 0;
    let full = full_chain(width, height);
    let class = if !has_count {
        "mip_count_flag_absent"
    } else if mips == full {
        "full_chain"
    } else if mips < full {
        "shorter_than_full_chain"
    } else {
        "longer_than_full_chain"
    };
    bump(table, format!("mips.{class}"));
    bump(table, format!("mips.field_is_zero.{}", mips == 0));
    if !has_count {
        bump(
            table,
            format!("mips.absent.texture_is_under_the_interface_folder.{interface}"),
        );
    }
    if has_count && mips > 0 && mips < full {
        // How many levels short: counted in bins, since the number alone is a format fact but varies.
        bump(
            table,
            format!("mips.levels_short_of_full_chain.{}", full - mips),
        );
    }
    // Sides.
    let pow2 = u32::is_power_of_two;
    bump(
        table,
        format!(
            "sides.{}.both_powers_of_two.{}",
            if compressed {
                "block_compressed"
            } else {
                "uncompressed"
            },
            pow2(width) && pow2(height)
        ),
    );
    bump(
        table,
        format!(
            "sides.{}.both_at_least_4.{}",
            if compressed {
                "block_compressed"
            } else {
                "uncompressed"
            },
            width >= 4 && height >= 4
        ),
    );
    bump(
        table,
        format!(
            "sides.{}.both_multiples_of_4.{}",
            if compressed {
                "block_compressed"
            } else {
                "uncompressed"
            },
            width % 4 == 0 && height % 4 == 0
        ),
    );
    bump(table, format!("sides.equal.{}", width == height));
    // The bytes the header describes against the bytes there are, for the formats whose block size is known.
    let block = match &data[84..88] {
        b"DXT1" if compressed => Some(8_u64),
        b"DXT3" | b"DXT5" | b"ATI2" if compressed => Some(16),
        _ => None,
    };
    let bits = u64::from(le32(data, 88));
    let level_count = if has_count { mips.max(1) } else { 1 };
    let surfaces = if cube { 6 } else { 1 };
    let expected = (0..level_count)
        .map(|level| {
            let (w, h) = ((width >> level).max(1), (height >> level).max(1));
            match block {
                Some(b) => block_surface(w, h, b),
                None if !compressed && bits > 0 => u64::from(w) * u64::from(h) * bits / 8,
                None => 0,
            }
        })
        .sum::<u64>()
        * surfaces;
    if expected > 0 {
        let actual = data.len() as u64 - 128;
        let class = match actual.cmp(&expected) {
            std::cmp::Ordering::Equal => "equal",
            std::cmp::Ordering::Less => "shorter",
            std::cmp::Ordering::Greater => "longer",
        };
        bump(
            table,
            format!("data_length_against_the_surfaces_of_the_header.{class}"),
        );
    }
    if cube {
        bump(table, format!("cube_map.pixel_format.{format}"));
    }
}

/// The class of each four-byte word of a settings file, read both as a whole number and as a float. Only the class
/// is counted, never a value, except the one number that every file shares.
pub fn settings_classes(data: &[u8], table: &mut BTreeMap<String, u64>) {
    for at in (0..data.len().saturating_sub(3)).step_by(4) {
        let whole = i32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
        let float = f32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
        let class = if whole == 0 {
            "zero"
        } else if whole == 4 {
            "equals_4"
        } else if (1..=255).contains(&whole) {
            "whole_number_5_to_255_or_1_to_3"
        } else if float.is_finite() && float != 0.0 && float.fract() != 0.0 && float.abs() < 1.0e7 {
            "float_with_a_fraction"
        } else if (256..=65_535).contains(&whole) {
            "whole_number_256_to_65535"
        } else if whole < 0 && whole > -65_536 {
            "negative_whole_number"
        } else {
            "other"
        };
        bump(table, format!("dlodsettings.word_{}.{class}", at / 4));
    }
}
