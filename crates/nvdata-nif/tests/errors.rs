// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-nif
//! Hostile and malformed input: typed errors, never a panic.

mod common;

use common::build;
use nvdata_nif::{Block, Body, MAX_BLOCKS, NifError, NifFile, names};
use nvdata_testkit::nif::shape_set;
use nvdata_testkit::rng::Rng;
use nvdata_testkit::{covers, ids};

fn sample() -> (NifFile, Vec<u8>) {
    let mut rng = Rng::new(21);
    let file = loop {
        let specs = shape_set(&mut rng, 3);
        if specs.len() >= 2 {
            break build(&specs);
        }
    };
    let bytes = file.write().unwrap();
    (file, bytes)
}

#[test]
fn every_truncation_of_a_valid_file_is_an_error_and_never_a_panic() {
    covers(&[ids::formats::meshes_and_images::NIF_HOSTILE_INPUT]);
    let (_, bytes) = sample();
    for len in 0..bytes.len() {
        assert!(
            NifFile::read(&bytes[..len]).is_err(),
            "prefix of {len} bytes was accepted"
        );
    }
}

#[test]
fn a_file_with_bytes_after_the_footer_is_refused() {
    let (_, mut bytes) = sample();
    bytes.push(0);
    assert_eq!(NifFile::read(&bytes), Err(NifError::TrailingBytes(1)));
}

#[test]
fn a_reader_that_ignores_the_tail_reads_a_file_with_bytes_after_the_footer_as_the_file_without_them()
 {
    let (file, mut bytes) = sample();
    bytes.extend_from_slice(&[7; 2696]);
    assert_eq!(NifFile::read_ignoring_trailing_bytes(&bytes), Ok(file));
    // truncation is still an error
    assert!(NifFile::read_ignoring_trailing_bytes(&bytes[..40]).is_err());
}

#[test]
fn another_header_string_is_refused() {
    let (_, mut bytes) = sample();
    bytes[0] = b'g';
    assert_eq!(NifFile::read(&bytes), Err(NifError::BadMagic));
    assert_eq!(NifFile::read(b""), Err(NifError::BadMagic));
    assert_eq!(NifFile::read(&[b'x'; 200]), Err(NifError::BadMagic));
}

#[test]
fn another_version_is_refused_with_its_number() {
    covers(&[ids::formats::meshes_and_images::NIF_HOSTILE_INPUT]);
    let (_, mut bytes) = sample();
    bytes[39..43].copy_from_slice(&0x1401_0003_u32.to_le_bytes());
    assert_eq!(
        NifFile::read(&bytes),
        Err(NifError::UnsupportedVersion(0x1401_0003))
    );
}

#[test]
fn a_big_endian_marker_is_refused() {
    let (_, mut bytes) = sample();
    bytes[43] = 0;
    assert_eq!(NifFile::read(&bytes), Err(NifError::UnsupportedEndian(0)));
}

#[test]
fn a_block_count_larger_than_the_file_is_a_bad_count() {
    let (_, mut bytes) = sample();
    bytes[48..52].copy_from_slice(&60_000_u32.to_le_bytes());
    assert_eq!(
        NifFile::read(&bytes),
        Err(NifError::BadCount {
            what: "blocks",
            count: 60_000,
            at: 52,
            room: (bytes.len() - 52) / 6,
        })
    );
}

#[test]
fn too_many_blocks_are_refused_before_anything_is_reserved() {
    covers(&[ids::formats::meshes_and_images::NIF_HOSTILE_INPUT]);
    // Blocks of a type without a content: 6 bytes each in the file.
    let mut file = build(&[]);
    file.header.block_types.push(b"NiMadeUp".to_vec());
    let empty = Block {
        type_index: u16::try_from(file.header.block_types.len() - 1).unwrap(),
        body: Body::Opaque(Vec::new()),
    };
    file.blocks.resize(MAX_BLOCKS, empty.clone());
    let read = NifFile::read(&file.write().unwrap()).expect("as many as the limit");
    assert_eq!(read.blocks.len(), MAX_BLOCKS);
    file.blocks.push(empty);
    let count = u32::try_from(MAX_BLOCKS + 1).unwrap();
    let refused = NifError::TooManyBlocks {
        count,
        limit: MAX_BLOCKS,
    };
    assert_eq!(NifFile::read(&file.write().unwrap()), Err(refused.clone()));
    // The number alone is enough: nothing after it is looked at.
    let (_, mut bytes) = sample();
    bytes[48..52].copy_from_slice(&count.to_le_bytes());
    assert_eq!(NifFile::read(&bytes[..52]), Err(refused.clone()));
    assert_eq!(
        refused.to_string(),
        "the header gives 65537 blocks (at offset 48), more than the limit of 65536"
    );
}

/// Where the content of each block starts in the written file.
fn block_starts(file: &NifFile, bytes: &[u8]) -> Vec<usize> {
    let sizes: Vec<usize> = file
        .blocks
        .iter()
        .map(|b| b.body.write(file.header.profile()).unwrap().len())
        .collect();
    let first = bytes.len() - 4 - 4 * file.roots.len() - sizes.iter().sum::<usize>();
    sizes
        .iter()
        .scan(first, |at, size| {
            let start = *at;
            *at += size;
            Some(start)
        })
        .collect()
}

#[test]
fn an_error_in_a_block_names_its_place_in_the_file() {
    covers(&[ids::formats::meshes_and_images::NIF_HOSTILE_INPUT]);
    let (file, bytes) = sample();
    let starts = block_starts(&file, &bytes);
    let block = file
        .blocks
        .iter()
        .rposition(|b| matches!(b.body, Body::TriShapeData(_)))
        .unwrap();
    let start = starts[block];
    // The data of a shape: a group number, the number of vertices, two bytes of flags and a mark that vertices follow.
    let mut damaged = bytes.clone();
    damaged[start + 4..start + 6].copy_from_slice(&u16::MAX.to_le_bytes());
    let size = file.blocks[block]
        .body
        .write(file.header.profile())
        .unwrap()
        .len();
    let error = NifFile::read(&damaged).unwrap_err();
    assert_eq!(
        error,
        NifError::InBlock {
            block,
            start,
            error: Box::new(NifError::BadCount {
                what: "vertices",
                count: 65_535,
                at: 9,
                room: (size - 9) / 12,
            }),
        }
    );
    assert_eq!(
        error.to_string(),
        format!(
            "block {block} at offset {start}: 65535 vertices should follow at offset 9 of the block (offset {} of \
             the file), but there is room for {} at most",
            start + 9,
            (size - 9) / 12
        )
    );
}

#[test]
fn an_error_says_what_was_expected() {
    let within = |error| NifError::InBlock {
        block: 3,
        start: 800,
        error: Box::new(error),
    };
    let cut = NifError::Truncated { at: 20, needed: 4 };
    for (error, text) in [
        (
            cut.clone(),
            "4 more bytes should follow at offset 20, but the data ends before that",
        ),
        (
            within(cut),
            "block 3 at offset 800: 4 more bytes should follow at offset 20 of the block (offset 820 of the file), \
             but the block ends before that",
        ),
        (
            NifError::BadMagic,
            "the first line is not that of a Gamebryo file of version 20.2.0.7, the only one read",
        ),
        (
            NifError::UnsupportedVersion(0x1401_0003),
            "the version at offset 39 is 0x14010003, expected 0x14020007 (20.2.0.7)",
        ),
        (
            NifError::UnsupportedEndian(0),
            "the byte order marker at offset 43 is 0, expected 1 (little endian)",
        ),
        (
            NifError::BadBlockType {
                block: 0,
                index: 200,
                at: 130,
                types: 5,
            },
            "block 0 has type number 200 (at offset 130), but the file names 5 types",
        ),
        (
            NifError::BlockSizeMismatch {
                block: 1,
                at: 300,
                declared: 40,
                used: 36,
            },
            "block 1 at offset 300 has 40 bytes by the header, but its fields take 36",
        ),
        (
            NifError::BlocksOverrun {
                block: 1,
                at: 300,
                declared: 40,
                left: 12,
            },
            "block 1 at offset 300 has 40 bytes by the header, but the file ends 12 bytes after its start",
        ),
        (
            NifError::NamedTwice {
                what: "a shape",
                block: 1,
            },
            "block 1 is named twice as a shape, expected once",
        ),
        (
            NifError::TrailingBytes(7),
            "7 bytes after the footer, where the file should end",
        ),
    ] {
        assert_eq!(error.to_string(), text);
    }
}

#[test]
fn a_block_type_index_past_the_table_is_refused() {
    let (file, mut bytes) = sample();
    // type indices follow the block type table; find the first one by writing the table length back out.
    let table: usize = file.header.block_types.iter().map(|t| 4 + t.len()).sum();
    let author = file.header.bethesda.as_ref().unwrap().1.author.len();
    let at = 52 + 4 + 1 + author + 4 + 2 + table;
    bytes[at..at + 2].copy_from_slice(&200_u16.to_le_bytes());
    assert_eq!(
        NifFile::read(&bytes),
        Err(NifError::BadBlockType {
            block: 0,
            index: 200,
            at,
            types: file.header.block_types.len(),
        })
    );
}

#[test]
fn block_sizes_running_past_the_file_are_refused() {
    let (file, mut bytes) = sample();
    let table: usize = file.header.block_types.iter().map(|t| 4 + t.len()).sum();
    let author = file.header.bethesda.as_ref().unwrap().1.author.len();
    let at = 52 + 4 + 1 + author + 4 + 2 + table + 2 * file.blocks.len();
    bytes[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    let start = block_starts(&file, &bytes)[0];
    assert_eq!(
        NifFile::read(&bytes),
        Err(NifError::BlocksOverrun {
            block: 0,
            at: start,
            declared: u32::MAX,
            left: bytes.len() - start,
        })
    );
}

#[test]
fn a_huge_string_count_does_not_allocate_and_is_a_bad_count() {
    covers(&[ids::formats::meshes_and_images::NIF_HOSTILE_INPUT]);
    let (file, mut bytes) = sample();
    let table: usize = file.header.block_types.iter().map(|t| 4 + t.len()).sum();
    let author = file.header.bethesda.as_ref().unwrap().1.author.len();
    let at = 52 + 4 + 1 + author + 4 + 2 + table + 6 * file.blocks.len();
    bytes[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        NifFile::read(&bytes),
        Err(NifError::BadCount {
            what: "strings",
            ..
        })
    ));
}

#[test]
fn random_bytes_never_panic_the_reader() {
    covers(&[ids::formats::meshes_and_images::NIF_HOSTILE_INPUT]);
    let mut rng = Rng::new(99);
    for _ in 0..2000 {
        let n = rng.below(300) as usize;
        let junk: Vec<u8> = (0..n)
            .map(|_| u8::try_from(rng.below(256)).unwrap())
            .collect();
        let _ = NifFile::read(&junk);
    }
}

#[test]
fn one_changed_bit_of_a_valid_file_never_panics_the_reader() {
    covers(&[ids::formats::meshes_and_images::NIF_HOSTILE_INPUT]);
    let (_, bytes) = sample();
    for i in 0..bytes.len() {
        for bit in 0..8 {
            let mut m = bytes.clone();
            m[i] ^= 1 << bit;
            if let Err(error) = NifFile::read(&m) {
                assert_ne!(error.to_string(), "");
            }
        }
    }
}

#[test]
fn a_type_index_outside_the_table_cannot_be_written() {
    let (mut file, _) = sample();
    file.blocks[0].type_index = 99;
    assert!(matches!(file.write(), Err(NifError::Inconsistent(_))));
}

#[test]
fn a_typed_block_under_another_type_name_cannot_be_written() {
    let (mut file, _) = sample();
    file.header.block_types[usize::from(file.blocks[0].type_index)] = b"NiSomethingElse".to_vec();
    assert!(matches!(file.write(), Err(NifError::Inconsistent(_))));
}

#[test]
fn a_vertex_count_that_disagrees_with_the_vertices_cannot_be_written() {
    covers(&[ids::formats::meshes_and_images::NIF_HOSTILE_INPUT]);
    let mut file = build(&shape_set(&mut Rng::new(2), 1));
    for b in &mut file.blocks {
        if let Body::TriShapeData(d) = &mut b.body {
            d.geometry.num_vertices += 1;
        }
    }
    if file.blocks.len() > 1 {
        assert!(matches!(file.write(), Err(NifError::Inconsistent(_))));
    }
}

#[test]
fn a_mismatched_triangle_point_count_survives_as_the_value_given() {
    // The count is carried, not derived: a consumer decides whether three times the triangles is enforced.
    let mut file = build(&shape_set(&mut Rng::new(4), 2));
    for b in &mut file.blocks {
        if let Body::TriShapeData(d) = &mut b.body {
            d.num_triangle_points = 7;
        }
    }
    let bytes = file.write().unwrap();
    assert_eq!(NifFile::read(&bytes).unwrap(), file);
}

#[test]
fn an_empty_block_table_with_no_blocks_round_trips() {
    let mut file = build(&[]);
    file.blocks.clear();
    file.roots.clear();
    file.header.block_types.clear();
    let bytes = file.write().unwrap();
    assert_eq!(NifFile::read(&bytes).unwrap(), file);
}

#[test]
fn a_block_of_a_known_type_with_too_few_bytes_is_truncated() {
    let mut file = build(&[]);
    file.header.block_types.push(names::TRI_SHAPE_DATA.to_vec());
    let type_index = u16::try_from(file.header.block_types.len() - 1).unwrap();
    file.blocks.push(Block {
        type_index,
        body: Body::Opaque(vec![0; 3]),
    });
    // Written under the typed name it is just bytes; reading decodes it by name and finds it short.
    let bytes = file.write().unwrap();
    assert_eq!(
        NifFile::read(&bytes),
        Err(NifError::InBlock {
            block: 1,
            start: block_starts(&file, &bytes)[1],
            error: Box::new(NifError::Truncated { at: 0, needed: 4 }),
        })
    );
}
