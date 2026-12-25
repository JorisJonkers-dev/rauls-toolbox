// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-assets
//! Every damage the testkit can generate, against every view of the one parse: a damaged archive is refused whole by
//! all of them (the rule in the crate docs), and an archive that only looks odd is accepted by all of them, with the
//! same files.

use crate::lod_reader::Archive;
use crate::sorter_index::{PathIds, read_archive_from};
use crate::{BsaError, read_bytes};
use nvdata_testkit::lod_bsa::{BsaBuilder, archive_with_an_unterminated_empty_folder_name};
use std::io::Cursor;

const HEADER: usize = 36;

fn good() -> Vec<u8> {
    BsaBuilder::new()
        .file("meshes/a.nif", &[1, 2, 3])
        .file("textures/b.dds", &[4, 5])
        .build()
}

fn get(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

fn put(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// Where the folder block of folder `i` is, from its record.
fn block_at(bytes: &[u8], i: usize) -> usize {
    (get(bytes, HEADER + 16 * i + 12) - get(bytes, 28)) as usize
}

/// Where the file record `k` of folder `i` is (the folder name of `good` takes its length byte, its text and a zero).
fn record_at(bytes: &[u8], i: usize, k: usize) -> usize {
    block_at(bytes, i) + 1 + usize::from(bytes[block_at(bytes, i)]) + 16 * k
}

/// What each view makes of the bytes: the files it lists, or that it refuses.
fn views(bytes: &[u8]) -> [Option<usize>; 3] {
    let directory = read_bytes(bytes).ok().map(|d| d.files.len());
    let archive = Archive::open(&mut Cursor::new(bytes))
        .ok()
        .map(|a| a.entries().len());
    let mut keys = Vec::new();
    let sorter = read_archive_from(
        Cursor::new(bytes),
        bytes.len() as u64,
        &PathIds::default(),
        &mut keys,
        &mut 1_000_000,
    )
    .ok()
    .map(|()| keys.len());
    [directory, archive, sorter]
}

fn refused(bytes: &[u8], what: &str) {
    assert_eq!(views(bytes), [None, None, None], "{what}");
}

fn accepted(bytes: &[u8], files: usize, what: &str) {
    assert_eq!(views(bytes), [Some(files); 3], "{what}");
}

#[test]
fn the_good_archive_is_read_by_every_view() {
    accepted(&good(), 2, "the archive the others damage");
}

#[test]
fn a_header_cut_short_is_refused() {
    for cut in [0, 3, 4, 10, 35] {
        refused(&good()[..cut], &format!("cut at {cut}"));
    }
}

#[test]
fn counts_that_do_not_fit_are_said_in_the_words_the_callers_show() {
    // `raul mods conflicts` prints this sentence (its golden file holds it).
    let bytes = BsaBuilder::new().file("a/b.txt", &[1, 2, 3, 4]).build();
    assert_eq!(
        read_bytes(&bytes[..40]),
        Err(BsaError::Corrupt(
            "the counts need at least 75 bytes, the file has 40".to_owned()
        ))
    );
}

#[test]
fn the_size_that_the_counts_need_is_the_smallest_that_passes_the_check_of_the_counts() {
    // Two folders and three files. The message for a file that is one byte too short names its next size, and a file
    // of that size fails for what it holds and no longer for its counts.
    let bytes = BsaBuilder::new()
        .file("a/b.txt", &[1])
        .file("a/c.txt", &[2])
        .file("d/e.txt", &[3])
        .build();
    let said = |length: usize| match read_bytes(&bytes[..length]) {
        Err(BsaError::Corrupt(why)) => why,
        other => panic!("{length}: {other:?}"),
    };
    let needs = (HEADER..bytes.len())
        .find(|length| !said(*length).starts_with("the counts need"))
        .unwrap();
    assert_eq!(
        said(needs - 1),
        format!(
            "the counts need at least {needs} bytes, the file has {}",
            needs - 1
        )
    );
}

#[test]
fn a_cut_anywhere_before_the_end_of_the_data_is_refused() {
    let bytes = good();
    for cut in 0..bytes.len() {
        refused(&bytes[..cut], &format!("cut at {cut}"));
    }
}

#[test]
fn counts_that_run_past_the_end_of_the_file_are_refused() {
    for (at, what) in [(16, "folders"), (20, "files"), (28, "bytes of file names")] {
        for value in [1000, u32::MAX] {
            let mut bytes = good();
            put(&mut bytes, at, value);
            refused(&bytes, &format!("{value} {what}"));
        }
    }
}

#[test]
fn a_file_count_in_the_header_that_the_folders_do_not_add_up_to_is_refused() {
    for files in [0, 1, 3] {
        let mut bytes = good();
        put(&mut bytes, 20, files);
        refused(
            &bytes,
            &format!("{files} files in the header, 2 in the folders"),
        );
    }
}

#[test]
fn a_folder_record_that_counts_more_files_than_the_header_is_refused() {
    let mut bytes = good();
    put(&mut bytes, HEADER + 8, 2);
    refused(&bytes, "folder counts that do not add up");
}

#[test]
fn a_file_record_past_the_end_is_refused() {
    let mut bytes = good();
    let at = record_at(&bytes, 1, 0);
    let end = bytes.len();
    // A folder that claims one more file record than its block holds makes the last block run into the names.
    put(&mut bytes, HEADER + 16 + 8, 1_000_000);
    put(&mut bytes, 20, 1_000_001);
    refused(&bytes, "a block of file records past the end");
    let mut bytes = good();
    put(&mut bytes, at + 12, u32::try_from(end).unwrap());
    refused(&bytes, "data that starts at the end and is not empty");
}

#[test]
fn file_data_outside_the_archive_is_refused_and_data_that_ends_at_its_end_is_not() {
    let mut bytes = good();
    let at = record_at(&bytes, 1, 0);
    let (size, offset) = (get(&bytes, at + 8), get(&bytes, at + 12));
    assert_eq!(offset + size, u32::try_from(bytes.len()).unwrap());
    accepted(&bytes, 2, "data that ends exactly at the end");
    put(&mut bytes, at + 8, size + 1);
    refused(&bytes, "one byte more than the archive holds");
    put(&mut bytes, at + 8, 0x3FFF_FFFF);
    refused(&bytes, "the largest size");
    put(&mut bytes, at + 8, size);
    put(&mut bytes, at + 12, u32::MAX);
    refused(&bytes, "an offset that does not fit");
}

#[test]
fn folder_records_that_point_at_the_same_block_or_elsewhere_are_refused() {
    let base = good();
    let (first, second) = (get(&base, HEADER + 12), get(&base, HEADER + 16 + 12));
    for (a, b, what) in [
        (first, first, "both at the first block"),
        (second, second, "both at the second block"),
        (second, first, "the blocks swapped"),
        (first + 1, second, "one byte into the first block"),
        (first, second + 1, "one byte into the second block"),
        (first - 1, second, "into the folder records"),
        (first, 0, "before the header ends"),
        (first, u32::MAX, "past the end"),
    ] {
        let mut bytes = base.clone();
        put(&mut bytes, HEADER + 12, a);
        put(&mut bytes, HEADER + 16 + 12, b);
        refused(&bytes, what);
    }
}

#[test]
fn a_folder_that_claims_the_files_of_the_next_overlaps_it_and_is_refused() {
    let mut bytes = good();
    put(&mut bytes, HEADER + 8, 2);
    put(&mut bytes, HEADER + 16 + 8, 0);
    // The counts still add up to two files; the first block now takes the second's name and record.
    refused(&bytes, "the first block reaching into the second");
}

#[test]
fn the_compression_bits_of_a_size_change_the_flag_and_not_the_size() {
    for archive in [BsaBuilder::new(), BsaBuilder::new().compressed()] {
        let default = archive
            .file("meshes/a.nif", &[1, 2, 3])
            .file("textures/b.dds", &[4, 5])
            .build();
        let compressed_by_default = default[12] & 4 != 0;
        let at = record_at(&default, 0, 0);
        let size = get(&default, at + 8);
        for (bits, inverts) in [
            (0, false),
            (0x4000_0000, true),
            (0x8000_0000, false),
            (0xC000_0000, true),
        ] {
            let mut bytes = default.clone();
            put(&mut bytes, at + 8, size | bits);
            accepted(&bytes, 2, &format!("size bits {bits:#x}"));
            let first = &read_bytes(&bytes).unwrap().files[0];
            assert_eq!(first.size, size, "{bits:#x}");
            assert_eq!(first.compressed, compressed_by_default != inverts);
            let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
            assert_eq!(archive.entries()[0].stored_size(), size);
            assert_eq!(archive.entries()[0].is_compressed(), first.compressed);
        }
    }
}

#[test]
fn the_flags_decide_what_is_refused() {
    let base = good();
    let flags = |value: u32| {
        let mut bytes = base.clone();
        put(&mut bytes, 12, value);
        bytes
    };
    // Hints to the game, the default of compression and the embedded paths are no damage to the directory.
    for value in [0x3, 0x7, 0x3 | 0x8 | 0x10 | 0x20 | 0x80, 0x3 | 0x100] {
        accepted(&flags(value), 2, &format!("flags {value:#x}"));
    }
    // Big endian, `XMem` (version 104), and names that are not stored while files are.
    for value in [0x43, 0x203, 0x1, 0x2, 0x0, 0x40] {
        refused(&flags(value), &format!("flags {value:#x}"));
    }
}

#[test]
fn an_empty_archive_that_stores_no_names_is_accepted() {
    // The shape of the dummy archive that MO2 writes: a header and nothing else.
    let mut header = [0_u8; HEADER];
    header[..4].copy_from_slice(b"BSA\0");
    header[4] = 104;
    header[8] = 36;
    for flags in [0, 1, 3] {
        header[12] = flags;
        accepted(&header, 0, "an empty archive");
    }
}

#[test]
fn a_file_with_no_name_is_refused_and_a_folder_with_none_is_not() {
    let mut bytes = good();
    let names = bytes.len() - 2 - 3 - get(&bytes, 28) as usize;
    assert_eq!(&bytes[names..names + 5], b"a.nif");
    bytes[names] = 0;
    refused(&bytes, "the first name of no characters");
    // A folder stored with a length byte of zero and no terminator holds its file in the root.
    let root = archive_with_an_unterminated_empty_folder_name("e.bin");
    accepted(&root, 1, "an empty folder name");
    assert_eq!(read_bytes(&root).unwrap().files[0].path, "e.bin");
}

#[test]
fn a_name_table_shorter_than_counted_is_refused() {
    let base = good();
    let names_len = get(&base, 28) as usize;
    let names = base.len() - 5 - names_len;
    // Fewer names than files: the zero that ends the first name is gone, so two names are one.
    let mut merged = base.clone();
    let zero = names + base[names..].iter().position(|b| *b == 0).unwrap();
    merged[zero] = b'x';
    refused(&merged, "two names run together");
    // A table that ends inside the last name, and one that is shorter than the header says.
    refused(&base[..names + names_len - 1], "a name block cut short");
    let mut short = base.clone();
    put(&mut short, 28, u32::try_from(names_len - 2).unwrap());
    refused(&short, "a name length that leaves the records out of place");
    // More files than names, with the folder counts following.
    let mut more = base;
    put(&mut more, 20, 3);
    put(&mut more, HEADER + 16 + 8, 2);
    refused(&more, "three files for two names and a block for one");
}

#[test]
fn a_compressed_entry_with_a_wrong_stated_size_is_refused_when_it_leaves_the_archive_and_found_on_extraction()
 {
    let bytes = BsaBuilder::new()
        .compressed()
        .file("meshes/a.nif", &[7; 50])
        .build();
    let at = record_at(&bytes, 0, 0);
    let (size, offset) = (get(&bytes, at + 8), get(&bytes, at + 12));
    accepted(&bytes, 1, "the right size");
    // Larger than what is left: the archive is damaged.
    let mut longer = bytes.clone();
    put(&mut longer, at + 8, size + 1);
    refused(&longer, "a size that runs past the end");
    // Smaller than the stream: the directory cannot know, it does not read data. The extraction does.
    let mut shorter = bytes.clone();
    put(&mut shorter, at + 8, 6);
    accepted(&shorter, 1, "a size inside the archive");
    let archive = Archive::open(&mut Cursor::new(&shorter)).unwrap();
    let entry = &archive.entries()[0];
    assert!(entry.is_compressed());
    assert_eq!(entry.offset, offset);
    assert_eq!(
        archive.extract(&mut Cursor::new(&shorter), entry, 1 << 20),
        Err(crate::lod_error::Error::Decompress)
    );
}

#[test]
fn the_total_of_the_folder_names_is_no_damage_whatever_it_says() {
    for total in [0, 1, 7, 19, 255, u32::MAX] {
        let mut bytes = good();
        put(&mut bytes, 24, total);
        accepted(&bytes, 2, &format!("a folder name total of {total}"));
    }
}

#[test]
fn versions_other_than_104_are_refused_but_by_the_loot_view_for_103_and_105() {
    for version in [0, 1, 103, 105, 106, u32::MAX] {
        let mut bytes = good();
        put(&mut bytes, 4, version);
        let [directory, archive, sorter] = views(&bytes);
        assert_eq!((directory, archive), (None, None), "{version}");
        // The sorter reads 103 and 105 as 104 and 105: the folder records of 105 are longer, so this archive is
        // damaged for it as 105, and read as 103 like a 104.
        assert_eq!(sorter.is_some(), version == 103, "{version}");
    }
    assert_eq!(
        read_bytes(&{
            let mut bytes = good();
            put(&mut bytes, 4, 105);
            bytes
        }),
        Err(BsaError::UnsupportedVersion(105))
    );
}
