// SPDX-License-Identifier: GPL-3.0-only

//! Facts read from the bytes of a texture or a mesh, as data: the size and format of a texture and
//! the texture paths a mesh names. Pure functions over bytes; the edge file `read.rs` hands them
//! the bytes.

use nvdata_dds::{Format, read_header};
use nvdata_nif::{Body, NifFile};

use crate::preview::TextureFacts;

/// The type name of the block that lists the texture paths of a shader.
// source: nif-texture-set
const TEXTURE_SET: &[u8] = b"BSShaderTextureSet";

/// The longest texture path taken from a mesh, in bytes; a longer one is not a path.
const MAX_PATH: usize = 1024;

/// The name a format goes by in the facts of a group.
#[must_use]
pub fn format_name(format: Format) -> &'static str {
    match format {
        Format::Bc1 => "BC1",
        Format::Bc2 => "BC2",
        Format::Bc3 => "BC3",
        Format::Bc5 => "BC5",
    }
}

/// The dimensions and format of a texture file, or `None` when the bytes are not a texture the
/// reader accepts.
#[must_use]
pub fn texture_facts(bytes: &[u8]) -> Option<TextureFacts> {
    let header = read_header(bytes).ok()?;
    Some(TextureFacts {
        width: header.width,
        height: header.height,
        format: format_name(header.format).to_owned(),
    })
}

/// The texture paths a mesh names, in the order of its texture sets, empty slots left out. Paths
/// are as the mesh spells them, with `\` turned into `/`. A file that is not a mesh the reader
/// accepts names none.
#[must_use]
pub fn mesh_texture_paths(bytes: &[u8]) -> Vec<String> {
    let Ok(file) = NifFile::read_ignoring_trailing_bytes(bytes) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    for block in &file.blocks {
        let named = file
            .header
            .block_types
            .get(usize::from(block.type_index))
            .is_some_and(|name| name.as_slice() == TEXTURE_SET);
        if let (true, Body::Opaque(raw)) = (named, &block.body) {
            paths.extend(texture_set_paths(raw));
        }
    }
    paths
}

/// The paths of one texture set block: a count, then that many length-prefixed texts.
// source: nif-texture-set
fn texture_set_paths(raw: &[u8]) -> Vec<String> {
    let mut at = 0_usize;
    let next_len = |at: &mut usize| -> Option<usize> {
        let word = raw.get(*at..*at + 4)?;
        *at += 4;
        usize::try_from(u32::from_le_bytes([word[0], word[1], word[2], word[3]])).ok()
    };
    let Some(count) = next_len(&mut at) else {
        return Vec::new();
    };
    // A count that cannot fit is a block this reader does not understand: no paths.
    if count.saturating_mul(4) > raw.len().saturating_sub(at) {
        return Vec::new();
    }
    let mut paths = Vec::new();
    for _ in 0..count {
        let Some(len) = next_len(&mut at) else {
            break;
        };
        let Some(text) = raw.get(at..at.saturating_add(len)) else {
            break;
        };
        at += len;
        if len == 0 || len > MAX_PATH {
            continue;
        }
        if let Ok(text) = std::str::from_utf8(text) {
            paths.push(text.replace('\\', "/"));
        }
    }
    paths
}

/// Small texture and mesh files made in memory, for the tests of this crate.
#[cfg(test)]
pub(crate) mod testbytes {
    use nvdata_dds::{EncodeOptions, Filter, Image, Quality, encode};
    use nvdata_nif::{Block, Body, ExportInfo, Header, NifFile};

    /// A square BC1 texture `side` pixels wide, with mip levels.
    pub(crate) fn dds(side: u32) -> Vec<u8> {
        let pixels = vec![200_u8; (side * side * 4) as usize];
        encode(
            &Image::new(side, side, pixels).unwrap(),
            &EncodeOptions {
                format: nvdata_dds::Format::Bc1,
                mips: true,
                filter: Filter::Box,
                quality: Quality::Fast,
            },
        )
        .unwrap()
    }

    /// The raw block of a texture set: a count and length-prefixed texts.
    pub(crate) fn texture_set(paths: &[&str]) -> Vec<u8> {
        let mut raw = u32::try_from(paths.len()).unwrap().to_le_bytes().to_vec();
        for path in paths {
            raw.extend_from_slice(&u32::try_from(path.len()).unwrap().to_le_bytes());
            raw.extend_from_slice(path.as_bytes());
        }
        raw
    }

    /// A mesh file of one texture set block that names `paths`.
    pub(crate) fn nif(paths: &[&str]) -> Vec<u8> {
        NifFile {
            header: Header {
                user_version: 11,
                bethesda: Some((
                    34,
                    ExportInfo {
                        author: vec![0],
                        unknown_int: 0,
                        process_script: vec![0],
                        export_script: vec![0],
                        max_filepath: vec![],
                    },
                )),
                block_types: vec![b"BSShaderTextureSet".to_vec()],
                strings: vec![],
                groups: vec![],
            },
            blocks: vec![Block {
                type_index: 0,
                body: Body::Opaque(texture_set(paths)),
            }],
            roots: vec![],
        }
        .write()
        .unwrap()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::assert_is_empty)]
    use super::testbytes::{dds, nif, texture_set};
    use super::*;

    fn set(paths: &[&str]) -> Vec<u8> {
        texture_set(paths)
    }

    #[test]
    fn a_texture_set_lists_its_paths_and_skips_empty_slots() {
        let raw = set(&["textures\\a\\b.dds", "", "textures/c.dds"]);
        assert_eq!(
            texture_set_paths(&raw),
            ["textures/a/b.dds", "textures/c.dds"]
        );
    }

    #[test]
    fn a_texture_set_that_lies_about_its_count_or_is_cut_short_gives_what_it_can() {
        assert!(texture_set_paths(&[]).is_empty());
        assert!(texture_set_paths(&[1, 0]).is_empty());
        // count 1000 in a block of 8 bytes
        let mut raw = 1000_u32.to_le_bytes().to_vec();
        raw.extend_from_slice(&[0; 4]);
        assert!(texture_set_paths(&raw).is_empty());
        // the first text is complete, the second is cut
        let mut raw = set(&["a.dds", "bcd.dds"]);
        raw.truncate(raw.len() - 3);
        assert_eq!(texture_set_paths(&raw), ["a.dds"]);
    }

    #[test]
    fn a_text_that_is_too_long_or_not_utf8_is_not_a_path() {
        let long = "x".repeat(MAX_PATH + 1);
        assert!(texture_set_paths(&set(&[&long])).is_empty());
        let mut raw = 1_u32.to_le_bytes().to_vec();
        raw.extend_from_slice(&2_u32.to_le_bytes());
        raw.extend_from_slice(&[0xff, 0xfe]);
        assert!(texture_set_paths(&raw).is_empty());
    }

    #[test]
    fn bytes_that_are_not_a_mesh_or_a_texture_have_no_facts() {
        assert!(mesh_texture_paths(b"not a mesh").is_empty());
        assert_eq!(texture_facts(b"not a texture"), None);
        assert_eq!(texture_facts(&[]), None);
    }

    #[test]
    fn a_mesh_names_its_textures_through_its_texture_set_block() {
        let bytes = nif(&["textures\\landscape\\rocks\\a.dds", "", "b.dds"]);
        assert_eq!(
            mesh_texture_paths(&bytes),
            ["textures/landscape/rocks/a.dds", "b.dds"]
        );
    }

    #[test]
    fn a_texture_reports_its_dimensions_and_format() {
        let facts = texture_facts(&dds(64)).unwrap();
        assert_eq!((facts.width, facts.height), (64, 64));
        assert_eq!(facts.format, "BC1");
    }

    #[test]
    fn every_format_has_its_own_name() {
        let names = [Format::Bc1, Format::Bc2, Format::Bc3, Format::Bc5].map(format_name);
        assert_eq!(names, ["BC1", "BC2", "BC3", "BC5"]);
    }
}
