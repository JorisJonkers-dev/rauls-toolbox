// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Unit tests of `archives`: which archives a plugin loads and which files they hold.

use super::*;
use std::io::Cursor;

fn read(bytes: &[u8]) -> Result<Vec<u64>, ArchiveError> {
    read_with(bytes, &PathIds::default(), &mut MAX_ASSETS_TOTAL.clone())
}

fn read_with(bytes: &[u8], ids: &PathIds, budget: &mut usize) -> Result<Vec<u64>, ArchiveError> {
    let mut keys = Vec::new();
    read_archive_from(
        Cursor::new(bytes),
        bytes.len() as u64,
        ids,
        &mut keys,
        budget,
    )?;
    Ok(keys)
}

#[test]
fn the_files_of_every_supported_version_are_read() {
    for version in [103, 104, 105] {
        let bytes = synthetic_bsa(
            version,
            &[
                ("textures\\armor", &["a.dds", "b.dds"]),
                ("meshes", &["c.nif"]),
                ("empty", &[]),
            ],
        );
        let keys = read(&bytes).expect("reads");
        assert_eq!(keys.len(), 3, "version {version}");
        let mut distinct = keys.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), 3);
    }
}

#[test]
fn the_same_file_has_the_same_key_whatever_the_case_or_slashes_and_another_folder_does_not() {
    let ids = PathIds::default();
    let budget = &mut MAX_ASSETS_TOTAL.clone();
    let one = read_with(
        &synthetic_bsa(104, &[("Textures/Armor", &["Hat.DDS"])]),
        &ids,
        budget,
    )
    .expect("reads");
    let two = read_with(
        &synthetic_bsa(104, &[("\\textures\\armor\\", &["hat.dds"])]),
        &ids,
        budget,
    )
    .expect("reads");
    let elsewhere = read_with(
        &synthetic_bsa(104, &[("textures", &["hat.dds"])]),
        &ids,
        budget,
    )
    .expect("reads");
    assert_eq!(one, two);
    assert_ne!(one, elsewhere);
}

#[test]
fn a_count_that_promises_more_files_than_the_blocks_hold_is_refused() {
    let mut bytes = synthetic_bsa(104, &[("a", &["x.dds"])]);
    // The folder record's file count: 36 + 8.
    bytes[44..48].copy_from_slice(&1_000_000u32.to_le_bytes());
    assert!(matches!(read(&bytes), Err(ArchiveError::Malformed(_))));
}

#[test]
fn the_total_of_the_folder_names_in_the_header_is_not_used_to_find_the_names() {
    // Shipped archives disagree with their own total (one byte too many for a folder stored with a zero length and no
    // terminator), and a damaged header may say anything: the names are found behind the last folder block.
    let good = synthetic_bsa(104, &[("meshes", &["a.nif", "b.nif"])]);
    for total in [0, 1, 7, 19, u32::MAX] {
        let mut bytes = good.clone();
        bytes[24..28].copy_from_slice(&total.to_le_bytes());
        assert_eq!(read(&bytes).expect("reads"), read(&good).expect("reads"));
    }
}

#[test]
fn archives_that_are_not_supported_or_not_whole_are_errors() {
    let good = synthetic_bsa(104, &[("a", &["x.dds", "y.dds"])]);
    let patch = |at: usize, value: u32| {
        let mut bytes = good.clone();
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        bytes
    };
    assert!(matches!(read(b"BSA\0"), Err(ArchiveError::Malformed(_))));
    assert!(matches!(read(&[0; 36]), Err(ArchiveError::Unsupported(_))));
    assert!(matches!(
        read(&patch(4, 106)),
        Err(ArchiveError::Unsupported(_))
    ));
    assert!(matches!(
        read(&patch(12, 3 | 0x40)),
        Err(ArchiveError::Unsupported(_))
    ));
    assert!(matches!(
        read(&patch(12, 1)),
        Err(ArchiveError::Unsupported(_))
    ));
    assert!(matches!(
        read(&patch(12, 2)),
        Err(ArchiveError::Unsupported(_))
    ));
    assert!(matches!(
        read(&patch(8, 40)),
        Err(ArchiveError::Malformed(_))
    ));
    // More folders or files than the file holds, however large the number.
    assert!(matches!(
        read(&patch(16, u32::MAX)),
        Err(ArchiveError::Malformed(_))
    ));
    assert!(matches!(
        read(&patch(20, u32::MAX)),
        Err(ArchiveError::Malformed(_))
    ));
    assert!(matches!(
        read(&patch(28, u32::MAX)),
        Err(ArchiveError::Malformed(_))
    ));
    assert!(matches!(
        read(&good[..good.len() - 1]),
        Err(ArchiveError::Malformed(_))
    ));
    // A folder name before, past or beyond the file records.
    assert!(matches!(
        read(&patch(48, 0)),
        Err(ArchiveError::Malformed(_))
    ));
    assert!(matches!(
        read(&patch(48, u32::MAX)),
        Err(ArchiveError::Malformed(_))
    ));
    let mut long_name = good.clone();
    // The length byte of the folder name follows the header (36) and the one folder record (16).
    long_name[52] = 200;
    assert!(matches!(read(&long_name), Err(ArchiveError::Malformed(_))));
}

#[test]
fn tables_over_the_limit_are_refused_before_anything_is_allocated_by_them() {
    // A header that announces 4 million folders in a reader that claims to be enormous.
    let mut bytes = synthetic_bsa(104, &[("a", &["x.dds"])]);
    bytes[16..20].copy_from_slice(&4_000_000u32.to_le_bytes());
    bytes[20..24].copy_from_slice(&4_000_000u32.to_le_bytes());
    let mut keys = Vec::new();
    let result = read_archive_from(
        Cursor::new(&bytes),
        u64::MAX / 4,
        &PathIds::default(),
        &mut keys,
        &mut MAX_ASSETS_TOTAL.clone(),
    );
    assert!(matches!(result, Err(ArchiveError::TooMuch)), "{result:?}");
}

#[test]
fn more_files_than_the_budget_leaves_is_an_error_and_adds_nothing() {
    let bytes = synthetic_bsa(104, &[("a", &["1", "2", "3"])]);
    let mut keys = vec![42];
    let result = read_archive_from(
        Cursor::new(&bytes),
        bytes.len() as u64,
        &PathIds::default(),
        &mut keys,
        &mut 3,
    );
    assert!(matches!(result, Err(ArchiveError::TooMuch)));
    assert_eq!(keys, [42]);
    assert_eq!(
        read_with(&bytes, &PathIds::default(), &mut 4)
            .expect("fits")
            .len(),
        3
    );
}

#[test]
fn errors_read_as_sentences() {
    for error in [
        ArchiveError::Io(io::Error::other("denied")),
        ArchiveError::Unsupported("BSA version 7".into()),
        ArchiveError::Malformed("x"),
        ArchiveError::TooMuch,
    ] {
        assert_ne!(error.to_string(), "");
    }
}
